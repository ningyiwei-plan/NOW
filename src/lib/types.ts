// Shared TypeScript types mirroring Rust structs (must stay in sync with Rust serde output).

export type RoundType = 'work' | 'short-break' | 'long-break';

/** Mirrors Rust `TimerSnapshot` — emitted via timer:tick / timer:round-change events
 *  and returned by the `timer_get_state` IPC command. */
export interface TimerState {
  focus_item_id: number | null;
  round_type: RoundType;
  previous_round_type: string; // round type before this one; "" on first round
  elapsed_secs: number;
  total_secs: number;
  /** True when the current work round counts up instead of down. */
  count_up: boolean;
  is_running: boolean;
  is_paused: boolean;
  work_round_number: number; // current work round (1-based)
  work_rounds_total: number; // total work rounds before long break
  session_work_count: number; // monotonic focus round count since last reset
  cycle_work_done: number;
  cycle_break_done: number;
  cycle_work_total: number;
  cycle_break_total: number;
  cycle_paused: boolean;
}

/** Mirrors Rust `Settings` struct returned by `settings_get`. */
export interface Settings {
  time_work_secs: number;
  time_short_break_secs: number;
  time_long_break_secs: number;
  /** 'countdown' (ends at the target) or 'stopwatch' (counts up until finished). */
  timer_mode: string;
  auto_cycle_enabled: boolean;
  auto_cycle_work_rounds: number;
  auto_cycle_break_rounds: number;
  long_break_interval: number;
  short_breaks_enabled: boolean;
  long_breaks_enabled: boolean;
  auto_start_work: boolean;
  auto_start_break: boolean;
  tray_icon_enabled: boolean;
  min_to_tray: boolean;
  min_to_tray_on_close: boolean;
  notifications_enabled: boolean;
  always_on_top: boolean;
  break_always_on_top: boolean;
  volume: number; // 0.0–1.0
  tick_sounds_during_work: boolean;
  tick_sounds_during_break: boolean;
  shortcut_toggle: string;
  shortcut_reset: string;
  shortcut_skip: string;
  shortcut_restart: string;
  theme_mode: string; // 'auto' | 'light' | 'dark'
  theme_light: string;
  theme_dark: string;
  /** UI font family key: 'system' | 'yahei' | 'dengxian' | 'simsun' | 'kaiti' | 'georgia' | 'mono'. */
  ui_font: string;
  /** UI font scale in percent (85–125, 100 = default). */
  ui_font_scale: number;
  /** Stored background image file name; empty means no custom background. */
  background_image: string;
  /** Background image dim overlay percentage (0–80). */
  background_dim: number;
  /** Main timer card size: 'standard' | 'large'. */
  timer_size: string;
  /** Floating timer leading icon: 'meter' | 'dot' | 'tomato' | 'hourglass' | 'moon' | 'none' | 'custom'. */
  overlay_icon: string;
  /** Custom floating-timer icon file name; only used when overlay_icon = 'custom'. */
  overlay_icon_image: string;
  /** Floating timer outer border width in logical pixels (0–4). */
  overlay_border_width: number;
  /** Floating timer leading icon size in logical pixels (12–28). */
  overlay_icon_size: number;
  /** Padding of the coloured chip behind the floating-timer icon (0–14 px). */
  overlay_icon_padding: number;
  /** Panel opacity over a wallpaper, in percent (40–100). */
  glass_opacity: number;
  language: string; // 'auto' | 'en' | 'es' | 'fr' | 'de' | 'ja'
  verbose_logging: boolean;
  check_for_updates: boolean;
  global_shortcuts_enabled: boolean;
  local_shortcut_toggle: string;
  local_shortcut_reset: string;
  local_shortcut_skip: string;
  local_shortcut_volume_down: string;
  local_shortcut_volume_up: string;
  local_shortcut_mute: string;
  local_shortcut_fullscreen: string;
}

/** Mirrors Rust `CustomAudioInfo` — null means the built-in sound is active. */
export interface CustomAudioInfo {
  work_alert: string | null;
  short_break_alert: string | null;
  long_break_alert: string | null;
}

/** Mirrors Rust `Theme` struct. Color keys include the `--` CSS var prefix. */
export interface Theme {
  name: string;
  colors: Record<string, string>; // keys like "--color-background", "--color-focus-round"
  is_custom: boolean;
}

// ---------------------------------------------------------------------------
// Stats types — mirror Rust structs in commands.rs / queries.rs
// ---------------------------------------------------------------------------

/** Statistics metric mode: completed rounds vs. focus duration. */
export type StatsMetric = 'rounds' | 'duration';

export interface DailyStats {
  rounds: number;
  focus_mins: number;
  completion_rate: number | null; // null when no sessions started today
  by_hour: number[]; // 24 entries, index = hour of day
  by_hour_mins: number[]; // 24 entries, focus minutes per hour of day
}

export interface DayStat {
  date: string; // "YYYY-MM-DD"
  rounds: number;
  focus_mins: number; // completed focus minutes on that local day
}

export interface HeatmapEntry {
  date: string; // "YYYY-MM-DD"
  count: number;
}

export interface StreakInfo {
  current: number;
  longest: number;
}

/** Returned by stats_get_detailed — Today + This Week + streak in one call. */
export interface DetailedStats {
  today: DailyStats;
  week: DayStat[];
  streak: StreakInfo;
}

/** Returned by stats_get_heatmap — heatmap entries + lifetime totals. */
export interface HeatmapStats {
  entries: HeatmapEntry[];
  total_rounds: number;
  total_hours: number;
  longest_streak: number;
}

/** One (local day, local hour) bucket of completed work rounds. */
export interface InsightCell {
  date: string; // "YYYY-MM-DD"
  hour: number; // 0–23
  rounds: number;
  focus_secs: number;
}

/** Returned by stats_get_insights — 30-day trend dashboard data. */
export interface InsightStats {
  cells: InsightCell[];
  current_streak: number;
  longest_streak: number;
  active_days: number;
  total_rounds: number;
  total_focus_mins: number;
}
