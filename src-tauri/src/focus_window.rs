use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};
use tokio::sync::Mutex as AsyncMutex;

use crate::{db::DbState, settings};

pub const LABEL: &str = "focus-overlay";
/// Event emitted whenever the docked / hovered state changes.
pub const MODE_EVENT: &str = "focus-overlay:mode";

/// Transparent padding around the visible pill, in logical pixels. It gives
/// the CSS drop shadow room to breathe without clipping.
const MARGIN: i32 = 10;
const PILL_HEIGHT: i32 = 56;
const COMPACT_PILL_WIDTH: i32 = 134;
const EXPANDED_PILL_WIDTH: i32 = 244;
/// Distance from the pill edge to the monitor work-area edge when docked.
const EDGE_GAP: i32 = 14;
/// How close the window must be to an edge before it snaps.
const SNAP_THRESHOLD: i32 = 60;
/// Quiet time after the last move event before snapping is evaluated.
const SNAP_DELAY_MS: u64 = 260;

static OVERLAY_OPERATION: AsyncMutex<()> = AsyncMutex::const_new(());

/// Tracks the live overlay mode. Guarded by a standard mutex because every
/// access is short and non-async.
static OVERLAY_STATE: Mutex<OverlayState> = Mutex::new(OverlayState {
    dock: Dock::NONE,
    expanded: false,
});

/// Incremented on every user-driven move; the debounced snap task only runs
/// when it still owns the latest generation.
static MOVE_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Position that our own placement code is about to apply. The following
/// `Moved` event is ignored instead of triggering a snap evaluation.
static PROGRAMMATIC_POSITION: Mutex<Option<PhysicalPosition<i32>>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct OverlayState {
    dock: Dock,
    expanded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct Dock {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}

impl Dock {
    const NONE: Dock = Dock {
        left: false,
        right: false,
        top: false,
        bottom: false,
    };

    fn any(self) -> bool {
        self.left || self.right || self.top || self.bottom
    }

    /// Stable string used in the settings table and in the mode event.
    fn label(self) -> Option<String> {
        let mut parts = Vec::new();
        if self.left {
            parts.push("left");
        }
        if self.right {
            parts.push("right");
        }
        if self.top {
            parts.push("top");
        }
        if self.bottom {
            parts.push("bottom");
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join("-"))
        }
    }

    fn parse(value: &str) -> Dock {
        let mut dock = Dock::NONE;
        for part in value.split('-') {
            match part {
                "left" => dock.left = true,
                "right" => dock.right = true,
                "top" => dock.top = true,
                "bottom" => dock.bottom = true,
                _ => {}
            }
        }
        dock
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMode {
    pub docked: bool,
    pub edge: Option<String>,
    pub expanded: bool,
}

impl OverlayMode {
    fn from_state(state: OverlayState) -> Self {
        Self {
            docked: state.dock.any(),
            edge: state.dock.label(),
            expanded: state.expanded,
        }
    }
}

fn current_mode() -> OverlayMode {
    let state = *OVERLAY_STATE.lock().unwrap();
    OverlayMode::from_state(state)
}

fn logical(value: i32, scale: f64) -> i32 {
    (f64::from(value) * scale).round() as i32
}

fn size_for(scale: f64, expanded: bool) -> PhysicalSize<u32> {
    let pill_width = if expanded {
        EXPANDED_PILL_WIDTH
    } else {
        COMPACT_PILL_WIDTH
    };
    PhysicalSize::new(
        (logical(MARGIN * 2 + pill_width, scale)).max(1) as u32,
        (logical(MARGIN * 2 + PILL_HEIGHT, scale)).max(1) as u32,
    )
}

#[derive(Clone, Copy, Debug)]
struct WorkArea {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl WorkArea {
    fn right(self) -> i32 {
        self.x + self.width
    }

    fn bottom(self) -> i32 {
        self.y + self.height
    }
}

fn work_area(window: &WebviewWindow, position: PhysicalPosition<i32>) -> Option<(WorkArea, f64)> {
    let monitor = window
        .monitor_from_point(f64::from(position.x), f64::from(position.y))
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten())?;
    let area = monitor.work_area();
    Some((
        WorkArea {
            x: area.position.x,
            y: area.position.y,
            width: area.size.width as i32,
            height: area.size.height as i32,
        },
        monitor.scale_factor(),
    ))
}

fn clamp_within(
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    work: WorkArea,
) -> PhysicalPosition<i32> {
    let max_x = (work.right() - size.width as i32).max(work.x);
    let max_y = (work.bottom() - size.height as i32).max(work.y);
    PhysicalPosition::new(
        position.x.clamp(work.x, max_x),
        position.y.clamp(work.y, max_y),
    )
}

/// Position the window so the *pill* sits `EDGE_GAP` away from every docked
/// edge, while keeping the un-docked axis centred on the previous window.
fn docked_position(
    scale: f64,
    work: WorkArea,
    dock: Dock,
    expanded: bool,
    previous: PhysicalPosition<i32>,
    previous_size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let size = size_for(scale, expanded);
    let margin = logical(MARGIN, scale);
    let gap = logical(EDGE_GAP, scale);

    let mut x = if dock.right {
        work.right() - gap + margin - size.width as i32
    } else if dock.left {
        work.x + gap - margin
    } else {
        previous.x + (previous_size.width as i32 - size.width as i32) / 2
    };

    let mut y = if dock.bottom {
        work.bottom() - gap + margin - size.height as i32
    } else if dock.top {
        work.y + gap - margin
    } else {
        previous.y + (previous_size.height as i32 - size.height as i32) / 2
    };

    // Clamp explicitly so the maths above stays readable.
    x = x.clamp(work.x, (work.right() - size.width as i32).max(work.x));
    y = y.clamp(work.y, (work.bottom() - size.height as i32).max(work.y));
    PhysicalPosition::new(x, y)
}

fn default_position(work: WorkArea, size: PhysicalSize<u32>, scale: f64) -> PhysicalPosition<i32> {
    let gap = logical(EDGE_GAP, scale);
    let margin = logical(MARGIN, scale);
    PhysicalPosition::new(
        work.right() - gap + margin - size.width as i32,
        work.y + gap - margin,
    )
}

fn apply_geometry(
    window: &WebviewWindow,
    size: PhysicalSize<u32>,
    position: PhysicalPosition<i32>,
) {
    // Suppress the snap evaluation for the Moved event this triggers.
    *PROGRAMMATIC_POSITION.lock().unwrap() = Some(position);
    MOVE_GENERATION.fetch_add(1, Ordering::SeqCst);
    // Keep the anchored edge stationary during a hover transition.
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        #[link(name = "user32")]
        extern "system" {
            fn SetWindowPos(
                hwnd: *mut std::ffi::c_void,
                after: *mut std::ffi::c_void,
                x: i32,
                y: i32,
                width: i32,
                height: i32,
                flags: u32,
            ) -> i32;
        }
        // SAFETY: hwnd belongs to this live window. NOZORDER | NOACTIVATE
        // ignores the insert-after handle and preserves keyboard focus.
        if unsafe {
            SetWindowPos(
                hwnd.0,
                std::ptr::null_mut(),
                position.x,
                position.y,
                size.width as i32,
                size.height as i32,
                0x0004 | 0x0010,
            )
        } != 0
        {
            return;
        }
    }
    let _ = window.set_size(size);
    let _ = window.set_position(position);
}

/// Returns true when the event was caused by our own `set_position` call.
fn is_programmatic_move(position: PhysicalPosition<i32>) -> bool {
    let mut guard = PROGRAMMATIC_POSITION.lock().unwrap();
    match *guard {
        Some(target)
            if (target.x - position.x).abs() <= 2 && (target.y - position.y).abs() <= 2 =>
        {
            *guard = None;
            true
        }
        Some(_) => {
            // A different position arrived while placement was in flight;
            // treat it as a user move and stop suppressing.
            *guard = None;
            false
        }
        None => false,
    }
}

fn save_mode(db: &DbState, position: PhysicalPosition<i32>, dock: Dock) {
    let Ok(conn) = db.lock() else {
        return;
    };
    let value = format!("[{},{}]", position.x, position.y);
    if let Err(error) = settings::save_setting(&conn, "focus_overlay_position", &value) {
        log::warn!("[focus-overlay] {error}");
    }
    let dock_value = serde_json::to_string(&dock.label()).unwrap_or_else(|_| "null".to_string());
    if let Err(error) = settings::save_setting(&conn, "focus_overlay_dock", &dock_value) {
        log::warn!("[focus-overlay] {error}");
    }
}

fn stored_position(db: &DbState) -> Option<PhysicalPosition<i32>> {
    let value = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT value FROM settings WHERE key = 'focus_overlay_position'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .ok()
        .flatten()?;
    let (x, y) = serde_json::from_str::<(i32, i32)>(&value).ok()?;
    Some(PhysicalPosition::new(x, y))
}

fn stored_dock(db: &DbState) -> Dock {
    let value = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT value FROM settings WHERE key = 'focus_overlay_dock'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .ok()
        .flatten();
    value
        .and_then(|raw| serde_json::from_str::<Option<String>>(&raw).ok())
        .flatten()
        .map(|label| Dock::parse(&label))
        .unwrap_or(Dock::NONE)
}

/// Decide whether the window is close enough to any work-area edge to dock.
fn detect_dock(
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    work: WorkArea,
    scale: f64,
) -> Dock {
    let threshold = logical(SNAP_THRESHOLD, scale);
    let mut dock = Dock::NONE;
    if position.x - work.x <= threshold {
        dock.left = true;
    }
    if work.right() - (position.x + size.width as i32) <= threshold {
        dock.right = true;
    }
    if position.y - work.y <= threshold {
        dock.top = true;
    }
    if work.bottom() - (position.y + size.height as i32) <= threshold {
        dock.bottom = true;
    }
    // Do not dock both opposite edges (tiny work areas or odd monitor setups).
    if dock.left && dock.right {
        dock.left = false;
        dock.right = false;
    }
    if dock.top && dock.bottom {
        dock.top = false;
        dock.bottom = false;
    }
    dock
}

/// Evaluate the current window position and snap or un-snap accordingly.
fn snap(window: &WebviewWindow, db: &DbState) {
    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let Some((work, scale)) = work_area(window, position) else {
        return;
    };
    let dock = detect_dock(position, size, work, scale);

    let current = *OVERLAY_STATE.lock().unwrap();

    let (next_dock, next_expanded, target_size) = if dock.any() {
        // Docked windows collapse to the time-only pill, unless the user is
        // currently hovering the already-docked overlay (then stay expanded).
        let keep_expanded = current.dock == dock && current.expanded;
        let expanded = keep_expanded;
        (dock, expanded, size_for(scale, expanded))
    } else {
        // Free-floating windows always show their controls.
        (Dock::NONE, true, size_for(scale, true))
    };

    let target_position = if next_dock.any() {
        docked_position(scale, work, next_dock, next_expanded, position, size)
    } else {
        let centered = PhysicalPosition::new(
            position.x + (size.width as i32 - target_size.width as i32) / 2,
            position.y + (size.height as i32 - target_size.height as i32) / 2,
        );
        clamp_within(centered, target_size, work)
    };

    let mode = {
        let mut state = OVERLAY_STATE.lock().unwrap();
        let previous = *state;
        state.dock = next_dock;
        state.expanded = next_expanded;
        let changed = *state != previous;
        (OverlayMode::from_state(*state), changed)
    };

    let geometry_changed = size != target_size || position != target_position;

    if geometry_changed {
        apply_geometry(window, target_size, target_position);
    }
    // Persist even when only the mode changed so restart restores the same edge.
    save_mode(db, target_position, next_dock);
    if mode.1 {
        log::debug!(
            "[focus-overlay] dock={:?} expanded={}",
            mode.0.edge,
            mode.0.expanded
        );
        let _ = window.app_handle().emit(MODE_EVENT, &mode.0);
    }
}

async fn debounce_and_snap(app: AppHandle, window: WebviewWindow, db: DbState, generation: u64) {
    tokio::time::sleep(Duration::from_millis(SNAP_DELAY_MS)).await;
    if MOVE_GENERATION.load(Ordering::SeqCst) != generation {
        return;
    }
    if app.get_webview_window(LABEL).is_none() {
        return;
    }
    snap(&window, &db);
}

pub async fn toggle(app: &AppHandle) -> Result<(), String> {
    let _operation = OVERLAY_OPERATION.lock().await;
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.close();
        *OVERLAY_STATE.lock().unwrap() = OverlayState {
            dock: Dock::NONE,
            expanded: false,
        };
        return Ok(());
    }

    let db = app.state::<DbState>().inner().clone();
    let saved_position = stored_position(&db);
    let saved_dock = stored_dock(&db);

    let pill_width = if saved_dock.any() {
        COMPACT_PILL_WIDTH
    } else {
        EXPANDED_PILL_WIDTH
    };

    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("/focus-overlay".into()))
        .title("Now")
        .inner_size(
            f64::from(MARGIN * 2 + pill_width),
            f64::from(MARGIN * 2 + PILL_HEIGHT),
        )
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .transparent(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

    {
        let mut state = OVERLAY_STATE.lock().unwrap();
        state.dock = saved_dock;
        state.expanded = !saved_dock.any();
    }

    if let Err(error) = place_initial(&window, saved_position, saved_dock) {
        log::warn!("[focus-overlay] {error}");
    }

    let db_for_move = db.clone();
    let app_for_move = app.clone();
    let window_for_move = window.clone();
    window.on_window_event(move |event| {
        let WindowEvent::Moved(position) = event else {
            return;
        };
        // Ignore the programmatic moves our own placement code performs.
        if is_programmatic_move(*position) {
            return;
        }
        let generation = MOVE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        let app = app_for_move.clone();
        let window = window_for_move.clone();
        let db = db_for_move.clone();
        tauri::async_runtime::spawn(async move {
            debounce_and_snap(app, window, db, generation).await;
        });
    });

    window.show().map_err(|e| e.to_string())
}

/// Compute and apply the initial position from persisted state.
fn place_initial(
    window: &WebviewWindow,
    saved: Option<PhysicalPosition<i32>>,
    dock: Dock,
) -> tauri::Result<()> {
    let scale = window.scale_factor()?;
    let size = window.outer_size()?;
    let probe = match saved {
        Some(position) => position,
        None => {
            let Some(monitor) = window.primary_monitor()?.or(window.current_monitor()?) else {
                return Ok(());
            };
            let area = monitor.work_area();
            let work = WorkArea {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width as i32,
                height: area.size.height as i32,
            };
            let target_size = size_for(scale, !dock.any());
            if size != target_size {
                let _ = window.set_size(target_size);
            }
            return window.set_position(default_position(work, target_size, scale));
        }
    };
    let Some((work, scale)) = work_area(window, probe) else {
        return Ok(());
    };
    let target_size = size_for(scale, !dock.any());
    if size != target_size {
        // The builder's requested inner size can be adjusted by the OS/Wry on
        // creation; enforce the exact pill geometry before anchoring.
        let _ = window.set_size(target_size);
    }
    let position = if dock.any() {
        docked_position(scale, work, dock, false, probe, target_size)
    } else {
        clamp_within(probe, target_size, work)
    };

    window.set_position(position)
}

#[tauri::command]
pub async fn focus_overlay_toggle(app: AppHandle) -> Result<(), String> {
    toggle(&app).await
}

#[tauri::command]
pub fn focus_overlay_return(app: AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    window
        .show()
        .and_then(|_| window.unminimize())
        .and_then(|_| window.set_focus())
        .map_err(|e| e.to_string())
}

/// Current docked / expanded mode, read once when the overlay page mounts.
#[tauri::command]
pub fn focus_overlay_state() -> OverlayMode {
    current_mode()
}

/// Expand (hover) or collapse (pointer left) the docked overlay. Floating
/// overlays always stay expanded; this is a no-op for them.
#[tauri::command]
pub fn focus_overlay_hover(app: AppHandle, expanded: bool) -> Result<OverlayMode, String> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(current_mode());
    };
    let dock = OVERLAY_STATE.lock().unwrap().dock;
    if !dock.any() {
        let mut state = OVERLAY_STATE.lock().unwrap();
        state.expanded = true;
        return Ok(OverlayMode::from_state(*state));
    }

    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return Ok(current_mode());
    };
    let Some((work, scale)) = work_area(&window, position) else {
        return Ok(current_mode());
    };

    // The window may have been dragged away from the docked edge since the
    // previous hover. In that case the pointer leaving must not yank it back:
    // undock, grow to the full pill and keep it floating.
    let detected = detect_dock(position, size, work, scale);
    if !detected.any() {
        let target_size = size_for(scale, true);
        let centered = PhysicalPosition::new(
            position.x + (size.width as i32 - target_size.width as i32) / 2,
            position.y + (size.height as i32 - target_size.height as i32) / 2,
        );
        let target_position = clamp_within(centered, target_size, work);
        let mode = {
            let mut state = OVERLAY_STATE.lock().unwrap();
            state.dock = Dock::NONE;
            state.expanded = true;
            OverlayMode::from_state(*state)
        };
        apply_geometry(&window, target_size, target_position);
        let db = app.state::<DbState>().inner().clone();
        save_mode(&db, target_position, Dock::NONE);
        let _ = app.emit(MODE_EVENT, &mode);
        return Ok(mode);
    }

    let target_size = size_for(scale, expanded);
    let target_position = docked_position(scale, work, detected, expanded, position, size);
    log::debug!(
        "[focus-overlay] hover: expanded={} scale={} current={:?} size={}x{} -> size={}x{} pos={:?}",
        expanded,
        scale,
        position,
        size.width,
        size.height,
        target_size.width,
        target_size.height,
        target_position
    );
    let mode = {
        let mut state = OVERLAY_STATE.lock().unwrap();
        state.dock = detected;
        state.expanded = expanded;
        OverlayMode::from_state(*state)
    };
    apply_geometry(&window, target_size, target_position);
    let db = app.state::<DbState>().inner().clone();
    save_mode(&db, target_position, detected);
    // Keep the mode event in sync for anything else listening.
    let _ = app.emit(MODE_EVENT, &mode);
    Ok(mode)
}

pub fn resize_main(window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()?.or(window.primary_monitor()?) else {
        return window.set_size(tauri::LogicalSize::new(1000, 680));
    };
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    // Recommended size scales with the monitor: a 1000×680 window is cramped on
    // a large display and unnecessary on a small one. Keep the same aspect feel.
    let area_w = area.size.width as f64 / scale;
    let area_h = area.size.height as f64 / scale;
    let width = (area_w * 0.72).clamp(1000.0, 1280.0);
    let height = (area_h * 0.8).clamp(680.0, 900.0);
    let margin = tauri::LogicalSize::new(24, 48).to_physical::<u32>(scale);
    let target = tauri::LogicalSize::new(width, height).to_physical::<u32>(scale);
    window.set_size(PhysicalSize::new(
        target
            .width
            .min(area.size.width.saturating_sub(margin.width)),
        target
            .height
            .min(area.size.height.saturating_sub(margin.height)),
    ))
}

#[tauri::command]
pub fn focus_workspace_resize(window: WebviewWindow) -> Result<(), String> {
    window
        .unmaximize()
        .and_then(|_| resize_main(&window))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work() -> WorkArea {
        WorkArea {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        }
    }

    #[test]
    fn dock_labels_round_trip() {
        for dock in [
            Dock::NONE,
            Dock {
                left: true,
                ..Dock::NONE
            },
            Dock {
                right: true,
                bottom: true,
                ..Dock::NONE
            },
            Dock {
                left: true,
                top: true,
                ..Dock::NONE
            },
        ] {
            let label = dock.label();
            let parsed = label.as_deref().map(Dock::parse).unwrap_or(Dock::NONE);
            assert_eq!(parsed, dock, "label {label:?}");
        }
    }

    #[test]
    fn detects_right_and_top_edge() {
        let position = PhysicalPosition::new(1920 - 180 - 20, 20);
        let size = PhysicalSize::new(180, 56);
        let dock = detect_dock(position, size, work(), 1.0);
        assert!(dock.right);
        assert!(dock.top);
        assert!(!dock.left);
    }

    #[test]
    fn center_of_screen_stays_floating() {
        let position = PhysicalPosition::new(700, 500);
        let size = PhysicalSize::new(180, 56);
        let dock = detect_dock(position, size, work(), 1.0);
        assert!(!dock.any());
    }

    #[test]
    fn docked_right_keeps_pill_gap() {
        let size = size_for(1.0, false);
        let position = docked_position(
            1.0,
            work(),
            Dock {
                right: true,
                ..Dock::NONE
            },
            false,
            PhysicalPosition::new(1700, 400),
            size,
        );
        // window right edge = right - gap + margin
        let window_right = position.x + size.width as i32;
        assert_eq!(window_right, 1920 - EDGE_GAP + MARGIN);
        // pill right edge = window right - margin
        assert_eq!(window_right - MARGIN, 1920 - EDGE_GAP);
    }

    #[test]
    fn expanding_docked_window_grows_inward() {
        let compact = size_for(1.0, false);
        let expanded = size_for(1.0, true);
        let anchor = PhysicalPosition::new(1800, 300);
        let compact_pos = docked_position(
            1.0,
            work(),
            Dock {
                right: true,
                ..Dock::NONE
            },
            false,
            anchor,
            compact,
        );
        let expanded_pos = docked_position(
            1.0,
            work(),
            Dock {
                right: true,
                ..Dock::NONE
            },
            true,
            compact_pos,
            compact,
        );
        assert!(expanded_pos.x < compact_pos.x);
        assert_eq!(
            expanded_pos.x + expanded.width as i32,
            compact_pos.x + compact.width as i32
        );
    }

    #[test]
    fn clamp_keeps_window_on_screen() {
        let size = size_for(1.0, true);
        let position = clamp_within(PhysicalPosition::new(-500, 5000), size, work());
        assert_eq!(position.x, 0);
        assert_eq!(position.y, 1040 - size.height as i32);
    }
}
