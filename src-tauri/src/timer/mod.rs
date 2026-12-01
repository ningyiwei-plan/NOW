pub mod engine;
pub mod sequence;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::audio::{AudioCue, AudioManager};
use crate::db::{focus, queries, DbState};
use crate::settings::Settings;
use crate::tray::{self, TrayState};

use engine::{EngineHandle, TimerCommand, TimerEvent};
use sequence::{RoundType, SequenceState};

// ---------------------------------------------------------------------------
// Snapshot — serialized to JSON for the frontend
// ---------------------------------------------------------------------------

/// Full timer state snapshot. Sent as the payload of Tauri events and
/// returned by the `timer_get_state` IPC command.
#[derive(Debug, Clone, Serialize)]
pub struct TimerSnapshot {
    pub focus_item_id: Option<i64>,
    /// "work" | "short-break" | "long-break"
    pub round_type: String,
    /// Round type that was active before this one. Empty string on the first round of a session.
    pub previous_round_type: String,
    pub elapsed_secs: u32,
    pub total_secs: u32,
    /// True when the current work round counts up instead of down.
    pub count_up: bool,
    pub is_running: bool,
    /// True if the timer has been started and then paused (elapsed > 0, not running).
    pub is_paused: bool,
    pub work_round_number: u32,
    pub work_rounds_total: u32,
    /// Monotonically-increasing focus round count since last reset. Used as a
    /// session counter when long breaks are disabled.
    pub session_work_count: u32,
    /// Auto-cycle progress (completed work/break rounds since the cycle began).
    pub cycle_work_done: u32,
    pub cycle_break_done: u32,
    pub cycle_work_total: u32,
    pub cycle_break_total: u32,
    /// True when the configured auto-cycle finished and the timer stopped.
    pub cycle_paused: bool,
}

// ---------------------------------------------------------------------------
// Shared mutable state between the controller and the event-listener thread
// ---------------------------------------------------------------------------

struct TimerShared {
    elapsed_secs: u32,
    total_secs: Option<u32>,
    /// Mode of the round that is running/paused (stable even if settings change).
    count_up: bool,
    is_running: bool,
    focus_item_id: Option<i64>,
    session_id: Option<i64>,
    pending: bool,
    reset_sequence: bool,
    cycle_work_done: u32,
    cycle_break_done: u32,
    cycle_paused: bool,
}

// ---------------------------------------------------------------------------
// TimerController — public API registered as Tauri state
// ---------------------------------------------------------------------------

pub struct TimerController {
    engine: EngineHandle,
    sequence: Arc<Mutex<SequenceState>>,
    settings: Arc<Mutex<Settings>>,
    shared: Arc<Mutex<TimerShared>>,
    app: AppHandle,
    db: DbState,
    /// Kept alive so TrayState is not dropped if lib.rs forgets its copy.
    #[allow(dead_code)]
    tray: Arc<TrayState>,
}

impl TimerController {
    /// Construct and start the background threads.
    /// Call once from `lib.rs` during Tauri `setup`.
    pub fn new(app: AppHandle, settings: Settings, tray: Arc<TrayState>, db: DbState) -> Self {
        let seq = SequenceState::new(settings.long_break_interval);
        let duration = seq.current_duration_secs(&settings);

        let (engine, event_rx) = engine::spawn(duration, Duration::from_secs(1));

        let sequence = Arc::new(Mutex::new(seq));
        let settings_arc = Arc::new(Mutex::new(settings));
        let initial_count_up = {
            let seq = sequence.lock().unwrap();
            let settings = settings_arc.lock().unwrap();
            is_count_up(&seq, &settings)
        };
        let shared = Arc::new(Mutex::new(TimerShared {
            elapsed_secs: 0,
            total_secs: None,
            count_up: initial_count_up,
            is_running: false,
            focus_item_id: None,
            session_id: None,
            pending: false,
            reset_sequence: false,
            cycle_work_done: 0,
            cycle_break_done: 0,
            cycle_paused: false,
        }));

        // Clone handles for the event-listener thread.
        let seq_thread = Arc::clone(&sequence);
        let settings_thread = Arc::clone(&settings_arc);
        let shared_thread = Arc::clone(&shared);
        let engine_thread = engine.clone();
        let tray_thread = Arc::clone(&tray);
        let app_thread = app.clone();
        let db_thread = db.clone();

        std::thread::Builder::new()
            .name("timer-events".to_string())
            .spawn(move || {
                listen_events(
                    app_thread,
                    event_rx,
                    ListenContext {
                        sequence: seq_thread,
                        settings: settings_thread,
                        shared: shared_thread,
                        engine: engine_thread,
                        tray: tray_thread,
                        db: db_thread,
                    },
                );
            })
            .expect("failed to spawn timer event listener");

        Self {
            engine,
            sequence,
            settings: settings_arc,
            shared,
            app,
            db,
            tray,
        }
    }

    // --- Commands ---

    /// Toggle: start a fresh timer if idle, resume if paused, pause if running.
    pub fn toggle(&self) {
        if let Err(error) = self.toggle_focus(None) {
            report_save_error(&self.app, &error);
        }
    }

    pub fn toggle_focus(&self, item_id: Option<i64>) -> Result<(), String> {
        let seq = self.sequence.lock().unwrap();
        let settings = self.settings.lock().unwrap();
        let mut s = self.shared.lock().unwrap();
        if s.pending {
            return Ok(());
        }
        if item_id.is_some()
            && item_id != s.focus_item_id
            && (s.session_id.is_some() || seq.current_round != RoundType::Work)
        {
            return Err("End the current focus round before switching items.".into());
        }
        if s.is_running {
            if item_id.is_some() {
                return Ok(());
            }
            log::info!("[timer] pause");
            self.engine.send(TimerCommand::Pause);
        } else if s.session_id.is_some() {
            log::info!("[timer] resume");
            self.engine.send(TimerCommand::Resume);
        } else {
            let count_up = is_count_up(&seq, &settings);
            let duration = if count_up {
                0
            } else {
                seq.current_duration_secs(&settings)
            };
            // Starting manually after an auto-cycle finished begins a new cycle.
            if s.cycle_paused {
                s.cycle_work_done = 0;
                s.cycle_break_done = 0;
                s.cycle_paused = false;
            }
            let conn = self.db.lock().unwrap();
            let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
            let mut context = item_id.or(s.focus_item_id);
            if seq.current_round == RoundType::Work && context.is_none() {
                let prefix = if settings.language.starts_with("zh") {
                    "专注"
                } else {
                    "Focus"
                };
                context = Some(focus::quick_item(&tx, prefix)?);
            }
            if let Some(id) = context {
                focus::active_item(&tx, id)?;
            }
            let row = queries::insert_focus_round(
                &tx,
                seq.current_round.as_str(),
                duration.max(1),
                context,
            )
            .map_err(|e| e.to_string())?;
            tx.commit().map_err(|e| e.to_string())?;
            s.total_secs = Some(duration);
            s.count_up = count_up;
            s.focus_item_id = context;
            s.session_id = Some(row);
            self.engine.send(TimerCommand::SetCountUp { count_up });
            self.engine.send(TimerCommand::Prime {
                duration_secs: duration,
            });
            self.engine.send(TimerCommand::Start);
        }
        s.pending = true;
        Ok(())
    }

    pub fn with_focus_context<T>(&self, operation: impl FnOnce(Option<i64>) -> T) -> T {
        let seq = self.sequence.lock().unwrap();
        let mut shared = self.shared.lock().unwrap();
        let locked =
            shared.pending || shared.session_id.is_some() || seq.current_round != RoundType::Work;
        let result = operation(if locked { shared.focus_item_id } else { None });
        if !locked
            && shared
                .focus_item_id
                .is_some_and(|id| focus::active_item(&self.db.lock().unwrap(), id).is_err())
        {
            shared.focus_item_id = None;
        }
        result
    }

    pub fn reset(&self) {
        log::info!("[timer] reset");
        let mut shared = self.shared.lock().unwrap();
        shared.reset_sequence = true;
        shared.pending = true;
        // Send only Reset — the event listener's Reset handler will follow up
        // with Prime once the engine is confirmed Idle. Sending a duration
        // update here first would race the Reset and can leave the UI stale.
        self.engine.send(TimerCommand::Reset);
    }

    /// Restart only the current round's timer without touching the sequence.
    /// Round type, round number, and position in the work/break cycle are all
    /// preserved — only the elapsed time is zeroed.
    pub fn restart_round(&self) {
        log::info!("[timer] restart round");
        self.shared.lock().unwrap().pending = true;
        self.engine.send(TimerCommand::Reset);
    }

    pub fn skip(&self) {
        log::info!("[timer] skip");
        let mut shared = self.shared.lock().unwrap();
        if !shared.pending {
            shared.pending = true;
            self.engine.send(TimerCommand::Skip);
        }
    }

    /// Finish the current round now and count its real elapsed time as a
    /// completed focus segment. Works for both countdown (early finish) and
    /// count-up rounds.
    pub fn finish(&self) {
        log::info!("[timer] finish");
        let mut shared = self.shared.lock().unwrap();
        if shared.pending || shared.session_id.is_none() {
            return;
        }
        shared.pending = true;
        self.engine.send(TimerCommand::Finish);
    }

    pub fn suspend(&self) {
        self.engine.send(TimerCommand::Suspend);
    }

    pub fn wake_resume(&self) {
        self.engine.send(TimerCommand::WakeResume);
    }

    /// Update the duration for the current round when settings change.
    /// Only takes effect after the next Start/Resume (current countdown is not interrupted).
    pub fn reconfigure(&self) {
        let seq = self.sequence.lock().unwrap();
        let settings = self.settings.lock().unwrap();
        let state = self.shared.lock().unwrap();
        if state.session_id.is_none() && !state.pending {
            let count_up = is_count_up(&seq, &settings);
            let duration = if count_up {
                0
            } else {
                seq.current_duration_secs(&settings)
            };
            self.engine.send(TimerCommand::SetCountUp { count_up });
            self.engine.send(TimerCommand::Reconfigure {
                duration_secs: duration,
            });
        }
    }

    // --- Query ---

    pub fn get_snapshot(&self) -> TimerSnapshot {
        build_snapshot(&self.sequence, &self.settings, &self.shared)
    }

    /// Apply new settings values. Updates the in-memory copy and, if the
    /// timer is idle (not running and no elapsed progress), reconfigures the
    /// engine so the next Start uses the new duration.
    ///
    /// When the timer is running or paused, the current countdown is left
    /// untouched; the new duration takes effect at the start of the next
    /// round or after a manual reset.  Sending Reconfigure to a running
    /// engine transitions it to Idle, which would freeze the timer.
    pub fn apply_settings(&self, new: Settings) {
        // Sync work_rounds_total so the round counter and advance() logic both
        // reflect the new long_break_interval immediately.
        self.sequence.lock().unwrap().work_rounds_total = new.long_break_interval;
        *self.settings.lock().unwrap() = new;
        let idle_count_up = {
            let seq = self.sequence.lock().unwrap();
            let settings = self.settings.lock().unwrap();
            is_count_up(&seq, &settings)
        };
        let is_idle = {
            let s = self.shared.lock().unwrap();
            s.session_id.is_none() && !s.pending
        };
        if is_idle {
            // While a round is active this stays pinned to that round's mode so
            // the UI does not flip mid-session; it applies from the next round.
            self.shared.lock().unwrap().count_up = idle_count_up;
            self.reconfigure();
        }
        let _ = self.app.emit("timer:snapshot", self.get_snapshot());
    }
}

// ---------------------------------------------------------------------------
// Background event listener thread
// ---------------------------------------------------------------------------

struct ListenContext {
    sequence: Arc<Mutex<SequenceState>>,
    settings: Arc<Mutex<Settings>>,
    shared: Arc<Mutex<TimerShared>>,
    engine: EngineHandle,
    tray: Arc<TrayState>,
    db: DbState,
}

fn listen_events(
    app: AppHandle,
    event_rx: std::sync::mpsc::Receiver<TimerEvent>,
    ctx: ListenContext,
) {
    let ListenContext {
        sequence,
        settings,
        shared,
        engine,
        tray,
        db,
    } = ctx;
    // Track last tray progress to throttle redraws to ≥ 1% delta.
    let mut last_tray_progress: f32 = -1.0;

    while let Ok(event) = event_rx.recv() {
        match event {
            TimerEvent::Started { total_secs } => {
                log::info!("[timer] started total={total_secs}s");
                {
                    let mut state = shared.lock().unwrap();
                    state.is_running = true;
                    state.pending = false;
                }
                let _ = app.emit(
                    "timer:started",
                    serde_json::json!({ "total_secs": total_secs }),
                );
                tray::update_menu_items(&tray, true, false);
            }

            TimerEvent::Tick {
                elapsed_secs,
                total_secs,
            } => {
                {
                    let mut s = shared.lock().unwrap();
                    s.elapsed_secs = elapsed_secs;
                    s.is_running = true;
                }
                let _ = app.emit(
                    "timer:tick",
                    serde_json::json!({ "elapsed_secs": elapsed_secs, "total_secs": total_secs }),
                );

                // --- Tick sound ---
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                if let Some(audio) = app.try_state::<Arc<AudioManager>>() {
                    if audio.tick_enabled_for(&rt) {
                        audio.play_cue(AudioCue::Tick);
                    }
                }

                // Update tray arc — throttle to 1% visual change.
                let progress = if total_secs > 0 {
                    elapsed_secs as f32 / total_secs as f32
                } else {
                    0.0
                };
                if (progress - last_tray_progress).abs() >= 0.01 {
                    tray::update_icon(&tray, &rt, false, progress);
                    last_tray_progress = progress;
                }
            }

            TimerEvent::Complete {
                skipped: was_skipped,
                elapsed_secs: completed_elapsed,
            } => {
                let completed_round = sequence.lock().unwrap().current_round.as_str().to_string();
                log::info!(
                    "[timer] round complete type={completed_round} skipped={was_skipped} elapsed={completed_elapsed}s"
                );

                // A completed (not skipped) round is the countdown-end moment.
                // The floating timer uses this to flash its edge, independently
                // of the audio cue and the desktop notification.
                let _ = app.emit(
                    "timer:round-complete",
                    serde_json::json!({
                        "skipped": was_skipped,
                        "round_type": &completed_round,
                    }),
                );

                let session_id = {
                    let mut state = shared.lock().unwrap();
                    state.pending = true;
                    state.session_id.take()
                };
                finish_round(
                    &app,
                    &db,
                    session_id,
                    !was_skipped,
                    if was_skipped {
                        None
                    } else {
                        Some(completed_elapsed)
                    },
                );

                // Advance sequence.
                let (next_round, next_duration, auto_start_work, auto_start_break, next_count_up) = {
                    let mut seq = sequence.lock().unwrap();
                    let s = settings.lock().unwrap();
                    let (rt, configured) = seq.advance(&s);
                    let count_up = rt == RoundType::Work && s.timer_mode == "stopwatch";
                    let dur = if count_up { 0 } else { configured };
                    (rt, dur, s.auto_start_work, s.auto_start_break, count_up)
                };

                // Reset shared state for the new round.
                {
                    let mut s = shared.lock().unwrap();
                    s.elapsed_secs = 0;
                    s.total_secs = None;
                    s.is_running = false;
                    s.count_up = next_count_up;
                }

                // Update the auto-cycle plan. When the configured number of
                // work + break rounds is reached we deliberately do not
                // auto-start the next round: the timer waits for the user.
                let cycle_paused = {
                    let (plan_enabled, work_target, break_target) = {
                        let s = settings.lock().unwrap();
                        let no_breaks = !s.short_breaks_enabled && !s.long_breaks_enabled;
                        (
                            s.auto_cycle_enabled,
                            s.auto_cycle_work_rounds.max(1),
                            if no_breaks {
                                0
                            } else {
                                s.auto_cycle_break_rounds
                            },
                        )
                    };
                    let mut state = shared.lock().unwrap();
                    if !plan_enabled {
                        state.cycle_work_done = 0;
                        state.cycle_break_done = 0;
                        state.cycle_paused = false;
                        false
                    } else {
                        if !was_skipped {
                            if completed_round == "work" {
                                state.cycle_work_done = state.cycle_work_done.saturating_add(1);
                            } else {
                                state.cycle_break_done = state.cycle_break_done.saturating_add(1);
                            }
                        }
                        let paused = is_cycle_complete(
                            true,
                            state.cycle_work_done,
                            state.cycle_break_done,
                            work_target,
                            break_target,
                        );
                        state.cycle_paused = paused;
                        paused
                    }
                };

                // Arm the next round's duration without risking a late
                // reconfigure that kicks a freshly-started timer back to Idle.
                engine.send(TimerCommand::SetCountUp {
                    count_up: next_count_up,
                });
                engine.send(TimerCommand::Prime {
                    duration_secs: next_duration,
                });

                // Emit round-change with the new snapshot.
                let snapshot = build_snapshot(&sequence, &settings, &shared);
                let _ = app.emit("timer:round-change", snapshot);

                // Desktop notifications are dispatched by the frontend via the
                // notification_show command after receiving the timer:round-change
                // event, so translated strings can be used.

                // Audio alert for the new round.
                if let Some(audio) = app.try_state::<Arc<AudioManager>>() {
                    let cue = match next_round {
                        RoundType::Work => AudioCue::WorkAlert,
                        RoundType::ShortBreak => AudioCue::ShortBreakAlert,
                        RoundType::LongBreak => AudioCue::LongBreakAlert,
                    };
                    audio.play_cue(cue);
                }

                // Lower-priority-during-breaks: when always_on_top is on and
                // break_always_on_top is enabled, disable always-on-top for
                // breaks and restore it when work resumes.
                let (always_on_top, break_always_on_top) = {
                    let s = settings.lock().unwrap();
                    (s.always_on_top, s.break_always_on_top)
                };
                if always_on_top {
                    if let Some(window) = app.get_webview_window("main") {
                        let is_break = next_round != RoundType::Work;
                        let _ = window.set_always_on_top(!(break_always_on_top && is_break));
                    }
                }

                // Update tray to reflect new round type and reset progress.
                // Use -1.0 (same as initialisation and Reset) so the very
                // first tick of the new round always passes the ≥1% threshold,
                // regardless of how long the round is.  Using 0.0 here caused
                // a ≥15-second blank period before the arc started animating.
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                tray::update_icon(&tray, &rt, false, 0.0);
                last_tray_progress = -1.0;

                // Auto-start if configured and the cycle is not finished.
                let should_auto = !cycle_paused
                    && match next_round {
                        RoundType::Work => auto_start_work,
                        _ => auto_start_break,
                    };
                let reset_queued = {
                    let mut state = shared.lock().unwrap();
                    state.pending = state.reset_sequence;
                    state.reset_sequence
                };
                if should_auto && !reset_queued {
                    app.state::<TimerController>().toggle();
                } else {
                    // Timer is idle waiting for the user to start the new round.
                    // Reset the tray menu to "Start" so it doesn't keep showing
                    // "Pause" from the round that just completed.
                    tray::update_menu_items(&tray, false, false);
                }
            }

            TimerEvent::Paused { elapsed_secs } => {
                log::info!("[timer] paused elapsed={elapsed_secs}s");
                {
                    let mut state = shared.lock().unwrap();
                    state.is_running = false;
                    state.pending = false;
                }
                let _ = app.emit(
                    "timer:paused",
                    serde_json::json!({ "elapsed_secs": elapsed_secs }),
                );

                // Show pause bars in tray.
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                let total = {
                    let seq = sequence.lock().unwrap();
                    let s = settings.lock().unwrap();
                    seq.current_duration_secs(&s)
                };
                let progress = if total > 0 {
                    elapsed_secs as f32 / total as f32
                } else {
                    0.0
                };
                tray::update_icon(&tray, &rt, true, progress);
                tray::update_menu_items(&tray, false, true);
            }

            TimerEvent::Resumed { elapsed_secs } => {
                log::info!("[timer] resumed elapsed={elapsed_secs}s");
                {
                    let mut state = shared.lock().unwrap();
                    state.is_running = true;
                    state.pending = false;
                }
                let _ = app.emit(
                    "timer:resumed",
                    serde_json::json!({ "elapsed_secs": elapsed_secs }),
                );

                // Restore arc in tray.
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                let total = {
                    let seq = sequence.lock().unwrap();
                    let s = settings.lock().unwrap();
                    seq.current_duration_secs(&s)
                };
                let progress = if total > 0 {
                    elapsed_secs as f32 / total as f32
                } else {
                    0.0
                };
                tray::update_icon(&tray, &rt, false, progress);
                last_tray_progress = progress;
                tray::update_menu_items(&tray, true, false);
            }

            TimerEvent::Reset => {
                log::debug!("[timer] idle");
                let session_id = {
                    let mut seq = sequence.lock().unwrap();
                    let mut state = shared.lock().unwrap();
                    if state.reset_sequence {
                        seq.reset();
                        state.focus_item_id = None;
                        state.reset_sequence = false;
                    }
                    state.elapsed_secs = 0;
                    state.total_secs = None;
                    state.is_running = false;
                    state.cycle_work_done = 0;
                    state.cycle_break_done = 0;
                    state.cycle_paused = false;
                    state.session_id.take()
                };
                finish_round(&app, &db, session_id, false, None);
                let snapshot = build_snapshot(&sequence, &settings, &shared);
                let _ = app.emit("timer:reset", snapshot);

                // Prime the engine with the current round's duration so the
                // next Start uses the correct (possibly settings-updated)
                // total. Using the lighter-weight command here avoids a race
                // where a fast user click on Start is immediately clobbered by
                // a late follow-up duration update.
                let (duration, count_up) = {
                    let seq = sequence.lock().unwrap();
                    let s = settings.lock().unwrap();
                    let count_up = is_count_up(&seq, &s);
                    let duration = if count_up {
                        0
                    } else {
                        seq.current_duration_secs(&s)
                    };
                    (duration, count_up)
                };
                engine.send(TimerCommand::SetCountUp { count_up });
                engine.send(TimerCommand::Prime {
                    duration_secs: duration,
                });

                {
                    let mut shared_state = shared.lock().unwrap();
                    shared_state.pending = false;
                    shared_state.count_up = count_up;
                }

                // Reset tray to idle (empty arc).
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                tray::update_icon(&tray, &rt, false, 0.0);
                last_tray_progress = -1.0;
                tray::update_menu_items(&tray, false, false);
            }

            TimerEvent::Suspended { elapsed_secs } => {
                log::info!("[timer] suspended by system elapsed={elapsed_secs}s");
                {
                    let mut state = shared.lock().unwrap();
                    state.is_running = false;
                    state.pending = false;
                }
                let _ = app.emit(
                    "timer:suspended",
                    serde_json::json!({ "elapsed_secs": elapsed_secs }),
                );

                // Show pause bars while suspended.
                let rt = sequence.lock().unwrap().current_round.as_str().to_string();
                let total = {
                    let seq = sequence.lock().unwrap();
                    let s = settings.lock().unwrap();
                    seq.current_duration_secs(&s)
                };
                let progress = if total > 0 {
                    elapsed_secs as f32 / total as f32
                } else {
                    0.0
                };
                tray::update_icon(&tray, &rt, true, progress);
            }
        }
        let snapshot = build_snapshot(&sequence, &settings, &shared);
        let _ = app.emit("timer:snapshot", snapshot);
    }
}

/// Count-up mode applies to work rounds only; breaks always count down.
fn is_count_up(seq: &SequenceState, settings: &Settings) -> bool {
    seq.current_round == RoundType::Work && settings.timer_mode == "stopwatch"
}

/// True once the configured auto-cycle has completed its work and break quota.
fn is_cycle_complete(
    enabled: bool,
    work_done: u32,
    break_done: u32,
    work_target: u32,
    break_target: u32,
) -> bool {
    enabled && work_done >= work_target.max(1) && break_done >= break_target
}

fn finish_round(
    app: &AppHandle,
    db: &DbState,
    id: Option<i64>,
    completed: bool,
    elapsed_secs: Option<u32>,
) {
    let Some(id) = id else { return };
    // A round finished in its very first second has no meaningful duration;
    // treat it as a skipped round rather than storing a zero-length segment.
    let counted = completed && elapsed_secs.is_none_or(|secs| secs > 0);
    let actual = if counted { elapsed_secs } else { None };
    if let Err(error) = queries::complete_session_elapsed(&db.lock().unwrap(), id, counted, actual)
    {
        report_save_error(app, &error.to_string());
    }
}

fn report_save_error(app: &AppHandle, error: &str) {
    log::error!("[timer] {error}");
    let _ = app.emit("timer:save-error", error);
}

fn build_snapshot(
    sequence: &Arc<Mutex<SequenceState>>,
    settings: &Arc<Mutex<Settings>>,
    shared: &Arc<Mutex<TimerShared>>,
) -> TimerSnapshot {
    let seq = sequence.lock().unwrap();
    let s = settings.lock().unwrap();
    let sh = shared.lock().unwrap();
    let count_up = sh.count_up;

    TimerSnapshot {
        focus_item_id: sh.focus_item_id,
        round_type: seq.current_round.as_str().to_string(),
        previous_round_type: seq
            .previous_round
            .map(|r| r.as_str().to_string())
            .unwrap_or_default(),
        elapsed_secs: sh.elapsed_secs,
        total_secs: if count_up {
            0
        } else {
            sh.total_secs
                .unwrap_or_else(|| seq.current_duration_secs(&s))
        },
        count_up,
        is_running: sh.is_running,
        is_paused: !sh.is_running && sh.session_id.is_some() && !sh.pending,
        work_round_number: seq.work_round_number,
        work_rounds_total: seq.work_rounds_total,
        session_work_count: seq.session_work_count,
        cycle_work_done: sh.cycle_work_done,
        cycle_break_done: sh.cycle_break_done,
        cycle_work_total: s.auto_cycle_work_rounds.max(1),
        cycle_break_total: s.auto_cycle_break_rounds,
        cycle_paused: sh.cycle_paused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_cycle_completes_after_work_and_break_quota() {
        assert!(!is_cycle_complete(true, 1, 2, 2, 2));
        assert!(!is_cycle_complete(true, 2, 1, 2, 2));
        assert!(is_cycle_complete(true, 2, 2, 2, 2));
        assert!(is_cycle_complete(true, 3, 2, 2, 2));
    }

    #[test]
    fn auto_cycle_ignores_break_quota_when_zero_or_disabled() {
        assert!(is_cycle_complete(true, 2, 0, 2, 0));
        assert!(!is_cycle_complete(false, 2, 2, 2, 2));
    }
}
