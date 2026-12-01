pub mod defaults;

use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// All user-configurable settings, fully typed.
///
/// Time fields are in **seconds** (converted from stored minutes).
/// `volume` is in the **0.0–1.0** range (converted from stored 0–100).
///
/// This struct is serialized to JSON and sent to the Svelte frontend via Tauri IPC.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub always_on_top: bool,
    pub break_always_on_top: bool,
    pub auto_start_work: bool,
    pub auto_start_break: bool,
    pub tray_icon_enabled: bool,
    pub min_to_tray: bool,
    pub min_to_tray_on_close: bool,
    pub notifications_enabled: bool,
    /// Number of work rounds before a long break.
    pub long_break_interval: u32,
    pub short_breaks_enabled: bool,
    pub long_breaks_enabled: bool,
    pub theme_mode: String,
    pub theme_light: String,
    pub theme_dark: String,
    /// UI font family key (resolved to a font stack by the frontend).
    pub ui_font: String,
    /// UI font scale in percent (85–125, 100 = default).
    pub ui_font_scale: u32,
    /// Background image file name inside `{app_data_dir}/backgrounds`
    /// (empty string = no custom background).
    pub background_image: String,
    /// How strongly the background image is dimmed, in percent (0–80).
    pub background_dim: u32,
    /// Main timer card size: "standard" or "large".
    pub timer_size: String,
    /// Floating timer leading icon: "meter" | "dot" | "tomato" | "hourglass"
    /// | "moon" | "none" | "custom".
    pub overlay_icon: String,
    /// Custom floating-timer icon file name inside `{app_data_dir}/overlay`
    /// (empty unless `overlay_icon` is "custom").
    pub overlay_icon_image: String,
    /// Floating timer outer border width in logical pixels (0–4).
    pub overlay_border_width: u32,
    /// Floating timer leading icon size in logical pixels (12–28).
    pub overlay_icon_size: u32,
    /// Padding of the coloured chip behind the floating-timer icon (0–14 px).
    pub overlay_icon_padding: u32,
    /// Panel opacity over a wallpaper, in percent (40–100).
    pub glass_opacity: u32,
    pub tick_sounds_during_work: bool,
    pub tick_sounds_during_break: bool,
    /// Work round timing mode: "countdown" (ends at the target) or
    /// "stopwatch" (counts up until the user finishes the round).
    pub timer_mode: String,
    /// When enabled, auto-starting stops after a configurable number of work
    /// and break rounds, leaving the timer paused for the user.
    pub auto_cycle_enabled: bool,
    pub auto_cycle_work_rounds: u32,
    pub auto_cycle_break_rounds: u32,
    /// Work round duration in seconds.
    pub time_work_secs: u32,
    /// Short break duration in seconds.
    pub time_short_break_secs: u32,
    /// Long break duration in seconds.
    pub time_long_break_secs: u32,
    /// Audio volume in the 0.0–1.0 range.
    pub volume: f32,
    pub shortcut_toggle: String,
    pub shortcut_reset: String,
    pub shortcut_skip: String,
    pub shortcut_restart: String,
    pub language: String,
    pub verbose_logging: bool,
    pub check_for_updates: bool,
    pub global_shortcuts_enabled: bool,
    /// Local shortcut key bindings (KeyboardEvent.key strings, frontend-only).
    pub local_shortcut_toggle: String,
    pub local_shortcut_reset: String,
    pub local_shortcut_skip: String,
    pub local_shortcut_volume_down: String,
    pub local_shortcut_volume_up: String,
    pub local_shortcut_mute: String,
    pub local_shortcut_fullscreen: String,
    /// Last known window X coordinate (physical pixels). `None` = use OS default.
    pub window_x: Option<i32>,
    /// Last known window Y coordinate (physical pixels). `None` = use OS default.
    pub window_y: Option<i32>,
    /// Last known window width (physical pixels). `None` = use OS default.
    pub window_width: Option<u32>,
    /// Last known window height (physical pixels). `None` = use OS default.
    pub window_height: Option<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            break_always_on_top: false,
            auto_start_work: false,
            auto_start_break: false,
            tray_icon_enabled: false,
            min_to_tray: false,
            min_to_tray_on_close: false,
            notifications_enabled: false,
            long_break_interval: 2,
            short_breaks_enabled: true,
            long_breaks_enabled: true,
            theme_mode: "dark".to_string(),
            theme_light: "Catppuccin Macchiato".to_string(),
            theme_dark: "Now Dark".to_string(),
            ui_font: "system".to_string(),
            ui_font_scale: 100,
            background_image: String::new(),
            background_dim: 35,
            timer_size: "large".to_string(),
            overlay_icon: "meter".to_string(),
            overlay_icon_image: String::new(),
            overlay_border_width: 1,
            overlay_icon_size: 15,
            overlay_icon_padding: 7,
            glass_opacity: 56,
            tick_sounds_during_work: false,
            tick_sounds_during_break: false,
            timer_mode: "countdown".to_string(),
            auto_cycle_enabled: true,
            auto_cycle_work_rounds: 2,
            auto_cycle_break_rounds: 2,
            time_work_secs: 90 * 60,
            time_short_break_secs: 5 * 60,
            time_long_break_secs: 15 * 60,
            volume: 1.0,
            #[cfg(target_os = "macos")]
            shortcut_toggle: "Super+Shift+1".to_string(),
            #[cfg(not(target_os = "macos"))]
            shortcut_toggle: "Control+F1".to_string(),
            #[cfg(target_os = "macos")]
            shortcut_reset: "Super+Shift+2".to_string(),
            #[cfg(not(target_os = "macos"))]
            shortcut_reset: "Control+F2".to_string(),
            #[cfg(target_os = "macos")]
            shortcut_skip: "Super+Shift+3".to_string(),
            #[cfg(not(target_os = "macos"))]
            shortcut_skip: "Control+F3".to_string(),
            #[cfg(target_os = "macos")]
            shortcut_restart: "Super+Shift+4".to_string(),
            #[cfg(not(target_os = "macos"))]
            shortcut_restart: "Control+F4".to_string(),
            language: "auto".to_string(),
            verbose_logging: false,
            check_for_updates: true,
            global_shortcuts_enabled: false,
            local_shortcut_toggle: " ".to_string(),
            local_shortcut_reset: "ArrowLeft".to_string(),
            local_shortcut_skip: "ArrowRight".to_string(),
            local_shortcut_volume_down: "ArrowDown".to_string(),
            local_shortcut_volume_up: "ArrowUp".to_string(),
            local_shortcut_mute: "m".to_string(),
            local_shortcut_fullscreen: "F11".to_string(),
            window_x: None,
            window_y: None,
            window_width: None,
            window_height: None,
        }
    }
}

/// Seed the `settings` table with default values for any missing keys.
/// Uses `INSERT OR IGNORE` so existing customizations are preserved.
///
/// Shortcut defaults are platform-specific and seeded before the common
/// defaults so that INSERT OR IGNORE lets them win on first launch.
pub fn seed_defaults(conn: &Connection) -> Result<()> {
    // Platform-specific shortcut defaults (seeded first so they win).
    #[cfg(target_os = "macos")]
    let shortcut_defaults: &[(&str, &str)] = &[
        ("shortcut_toggle", "Super+Shift+1"),
        ("shortcut_reset", "Super+Shift+2"),
        ("shortcut_skip", "Super+Shift+3"),
        ("shortcut_restart", "Super+Shift+4"),
    ];
    #[cfg(not(target_os = "macos"))]
    let shortcut_defaults: &[(&str, &str)] = &[
        ("shortcut_toggle", "Control+F1"),
        ("shortcut_reset", "Control+F2"),
        ("shortcut_skip", "Control+F3"),
        ("shortcut_restart", "Control+F4"),
    ];

    for (key, value) in shortcut_defaults {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
    }

    for (key, value) in defaults::DEFAULTS {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
    }
    log::debug!("[settings] defaults seeded");
    Ok(())
}

/// Load all settings from the database. Falls back to `Settings::default()`
/// values for any key that is missing or cannot be parsed.
pub fn load(conn: &Connection) -> Result<Settings> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let map: HashMap<String, String> = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .filter_map(|r| r.ok())
        .collect();

    log::debug!("[settings] loaded {} keys from db", map.len());
    let d = Settings::default();
    Ok(Settings {
        always_on_top: parse_bool(&map, "always_on_top", d.always_on_top),
        break_always_on_top: parse_bool(&map, "break_always_on_top", d.break_always_on_top),
        auto_start_work: parse_bool(&map, "auto_start_work", d.auto_start_work),
        auto_start_break: parse_bool(&map, "auto_start_break", d.auto_start_break),
        tray_icon_enabled: parse_bool(&map, "tray_icon_enabled", d.tray_icon_enabled),
        min_to_tray: parse_bool(&map, "min_to_tray", d.min_to_tray),
        min_to_tray_on_close: parse_bool(&map, "min_to_tray_on_close", d.min_to_tray_on_close),
        notifications_enabled: parse_bool(&map, "notifications", d.notifications_enabled),
        long_break_interval: parse_u32(&map, "work_rounds", d.long_break_interval),
        short_breaks_enabled: parse_bool(&map, "short_breaks_enabled", d.short_breaks_enabled),
        long_breaks_enabled: parse_bool(&map, "long_breaks_enabled", d.long_breaks_enabled),
        theme_mode: map.get("theme_mode").cloned().unwrap_or(d.theme_mode),
        theme_light: map.get("theme_light").cloned().unwrap_or(d.theme_light),
        theme_dark: map.get("theme_dark").cloned().unwrap_or(d.theme_dark),
        ui_font: map.get("ui_font").cloned().unwrap_or(d.ui_font),
        ui_font_scale: parse_u32(&map, "ui_font_scale", d.ui_font_scale).clamp(85, 125),
        background_image: map
            .get("background_image")
            .cloned()
            .unwrap_or(d.background_image),
        background_dim: parse_u32(&map, "background_dim", d.background_dim).clamp(0, 80),
        timer_size: match map.get("timer_size").map(String::as_str) {
            Some("large") => "large".to_string(),
            _ => d.timer_size,
        },
        overlay_icon: match map.get("overlay_icon").map(String::as_str) {
            Some(value @ ("dot" | "tomato" | "hourglass" | "moon" | "none" | "custom")) => {
                value.to_string()
            }
            _ => d.overlay_icon,
        },
        overlay_icon_image: map
            .get("overlay_icon_image")
            .cloned()
            .unwrap_or(d.overlay_icon_image),
        overlay_border_width: parse_u32(&map, "overlay_border_width", d.overlay_border_width)
            .clamp(0, 4),
        overlay_icon_size: parse_u32(&map, "overlay_icon_size", d.overlay_icon_size).clamp(12, 28),
        overlay_icon_padding: parse_u32(&map, "overlay_icon_padding", d.overlay_icon_padding)
            .clamp(0, 14),
        glass_opacity: parse_u32(&map, "glass_opacity", d.glass_opacity).clamp(0, 100),
        tick_sounds_during_work: parse_bool(&map, "tick_sounds_work", d.tick_sounds_during_work),
        tick_sounds_during_break: parse_bool(&map, "tick_sounds_break", d.tick_sounds_during_break),
        timer_mode: match map.get("timer_mode").map(String::as_str) {
            Some("stopwatch") => "stopwatch".to_string(),
            _ => d.timer_mode,
        },
        auto_cycle_enabled: parse_bool(&map, "auto_cycle_enabled", d.auto_cycle_enabled),
        auto_cycle_work_rounds: parse_u32(&map, "auto_cycle_work_rounds", d.auto_cycle_work_rounds)
            .clamp(1, 24),
        auto_cycle_break_rounds: parse_u32(
            &map,
            "auto_cycle_break_rounds",
            d.auto_cycle_break_rounds,
        )
        .clamp(0, 24),
        // DB stores seconds directly (since MIGRATION_2).
        time_work_secs: parse_u32(&map, "time_work_secs", d.time_work_secs),
        time_short_break_secs: parse_u32(&map, "time_short_break_secs", d.time_short_break_secs),
        time_long_break_secs: parse_u32(&map, "time_long_break_secs", d.time_long_break_secs),
        // DB stores 0–100; convert to 0.0–1.0.
        volume: (parse_u32(&map, "volume", (d.volume * 100.0) as u32) as f32 / 100.0)
            .clamp(0.0, 1.0),
        shortcut_toggle: map
            .get("shortcut_toggle")
            .cloned()
            .unwrap_or(d.shortcut_toggle),
        shortcut_reset: map
            .get("shortcut_reset")
            .cloned()
            .unwrap_or(d.shortcut_reset),
        shortcut_skip: map.get("shortcut_skip").cloned().unwrap_or(d.shortcut_skip),
        shortcut_restart: map
            .get("shortcut_restart")
            .cloned()
            .unwrap_or(d.shortcut_restart),
        language: map.get("language").cloned().unwrap_or(d.language),
        verbose_logging: parse_bool(&map, "verbose_logging", d.verbose_logging),
        check_for_updates: parse_bool(&map, "check_for_updates", d.check_for_updates),
        global_shortcuts_enabled: parse_bool(
            &map,
            "global_shortcuts_enabled",
            d.global_shortcuts_enabled,
        ),
        local_shortcut_toggle: map
            .get("local_shortcut_toggle")
            .cloned()
            .unwrap_or(d.local_shortcut_toggle),
        local_shortcut_reset: map
            .get("local_shortcut_reset")
            .cloned()
            .unwrap_or(d.local_shortcut_reset),
        local_shortcut_skip: map
            .get("local_shortcut_skip")
            .cloned()
            .unwrap_or(d.local_shortcut_skip),
        local_shortcut_volume_down: map
            .get("local_shortcut_volume_down")
            .cloned()
            .unwrap_or(d.local_shortcut_volume_down),
        local_shortcut_volume_up: map
            .get("local_shortcut_volume_up")
            .cloned()
            .unwrap_or(d.local_shortcut_volume_up),
        local_shortcut_mute: map
            .get("local_shortcut_mute")
            .cloned()
            .unwrap_or(d.local_shortcut_mute),
        local_shortcut_fullscreen: map
            .get("local_shortcut_fullscreen")
            .cloned()
            .unwrap_or(d.local_shortcut_fullscreen),
        window_x: parse_opt_i32(&map, "window_x"),
        window_y: parse_opt_i32(&map, "window_y"),
        window_width: parse_opt_u32(&map, "window_width"),
        window_height: parse_opt_u32(&map, "window_height"),
    })
}

/// Upsert a single setting by its DB key. The caller is responsible for
/// converting typed values back to their stored string representation.
pub fn save_setting(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Whether the tray icon must exist for the current settings.
///
/// The icon is needed whenever any tray-dependent feature is active: the
/// persistent icon itself, minimizing to the tray, or closing to the tray.
/// Without it there would be no way to restore a hidden window.
pub fn tray_required(settings: &Settings) -> bool {
    settings.tray_icon_enabled || settings.min_to_tray || settings.min_to_tray_on_close
}

/// Keep tray-dependent settings consistent after a single setting write.
///
/// - Turning the tray icon off also turns off the features that would
///   otherwise hide the only window with no icon to restore it from.
/// - Turning close-to-tray on implicitly turns the tray icon on, so the
///   option works on its own without a second trip through the UI.
pub fn normalize_tray_settings(conn: &Connection, key: &str, value: &str) -> Result<()> {
    match (key, value) {
        ("tray_icon_enabled", "false") => {
            save_setting(conn, "min_to_tray", "false")?;
            save_setting(conn, "min_to_tray_on_close", "false")?;
        }
        ("min_to_tray_on_close", "true") => {
            save_setting(conn, "tray_icon_enabled", "true")?;
        }
        _ => {}
    }
    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .ok()
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

fn parse_bool(map: &HashMap<String, String>, key: &str, default: bool) -> bool {
    map.get(key).map(|v| v == "true").unwrap_or(default)
}

fn parse_u32(map: &HashMap<String, String>, key: &str, default: u32) -> u32 {
    map.get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn parse_opt_i32(map: &HashMap<String, String>, key: &str) -> Option<i32> {
    map.get(key)?.parse().ok()
}

fn parse_opt_u32(map: &HashMap<String, String>, key: &str) -> Option<u32> {
    map.get(key)?.parse().ok()
}

// ---------------------------------------------------------------------------
// Tests (DATA-02 acceptance criteria)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        migrations::run(&conn).unwrap();
        conn
    }

    #[test]
    fn defaults_round_trip() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        let s = load(&conn).unwrap();

        assert_eq!(s.time_work_secs, 90 * 60);
        assert_eq!(s.time_short_break_secs, 5 * 60);
        assert_eq!(s.time_long_break_secs, 15 * 60);
        assert_eq!(s.long_break_interval, 2);
        assert!((s.volume - 1.0).abs() < f32::EPSILON);
        #[cfg(target_os = "macos")]
        {
            assert_eq!(s.shortcut_toggle, "Super+Shift+1");
            assert_eq!(s.shortcut_reset, "Super+Shift+2");
            assert_eq!(s.shortcut_skip, "Super+Shift+3");
            assert_eq!(s.shortcut_restart, "Super+Shift+4");
        }
        #[cfg(not(target_os = "macos"))]
        {
            assert_eq!(s.shortcut_toggle, "Control+F1");
            assert_eq!(s.shortcut_reset, "Control+F2");
            assert_eq!(s.shortcut_skip, "Control+F3");
            assert_eq!(s.shortcut_restart, "Control+F4");
        }
        assert!(!s.always_on_top);
        assert_eq!(s.theme_mode, "dark");
        assert_eq!(s.theme_light, "Catppuccin Macchiato");
        assert_eq!(s.theme_dark, "Now Dark");
        assert_eq!(s.ui_font, "system");
        assert_eq!(s.ui_font_scale, 100);
        assert_eq!(s.background_image, "");
        assert_eq!(s.background_dim, 35);
        assert_eq!(s.timer_size, "large");
        assert_eq!(s.overlay_icon, "meter");
        assert_eq!(s.overlay_icon_image, "");
        assert_eq!(s.overlay_border_width, 1);
        assert_eq!(s.overlay_icon_size, 15);
        assert_eq!(s.overlay_icon_padding, 7);
        assert_eq!(s.glass_opacity, 56);
        assert_eq!(s.language, "auto");
        assert!(!s.verbose_logging);
    }

    #[test]
    fn seed_is_idempotent() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        // Second seed must not overwrite existing values.
        save_setting(&conn, "always_on_top", "true").unwrap();
        seed_defaults(&conn).unwrap();
        let s = load(&conn).unwrap();
        assert!(
            s.always_on_top,
            "seed_defaults must not overwrite saved value"
        );
    }

    #[test]
    fn save_and_reload_bool() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "always_on_top", "true").unwrap();
        let s = load(&conn).unwrap();
        assert!(s.always_on_top);
    }

    #[test]
    fn save_and_reload_volume() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "volume", "50").unwrap();
        let s = load(&conn).unwrap();
        assert!((s.volume - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn glass_opacity_allows_zero_and_clamps_to_full_range() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "glass_opacity", "0").unwrap();
        assert_eq!(load(&conn).unwrap().glass_opacity, 0);
        save_setting(&conn, "glass_opacity", "120").unwrap();
        assert_eq!(load(&conn).unwrap().glass_opacity, 100);
    }

    #[test]
    fn save_and_reload_time() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "time_work_secs", "1800").unwrap();
        let s = load(&conn).unwrap();
        assert_eq!(s.time_work_secs, 1800);
    }

    #[test]
    fn save_and_reload_sub_minute_time() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "time_work_secs", "339").unwrap();
        let s = load(&conn).unwrap();
        assert_eq!(s.time_work_secs, 339);
    }

    #[test]
    fn missing_keys_fall_back_to_defaults() {
        let conn = setup();
        // No seed — table is empty.
        let s = load(&conn).unwrap();
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn reset_defaults_restores_all_settings() {
        // Mutate several settings (timer-related and others).
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "time_work_secs", "2700").unwrap();
        save_setting(&conn, "time_short_break_secs", "600").unwrap();
        save_setting(&conn, "work_rounds", "8").unwrap();
        save_setting(&conn, "always_on_top", "true").unwrap();

        // Simulate the reset_defaults command: wipe all rows then re-seed.
        conn.execute("DELETE FROM settings", []).unwrap();
        seed_defaults(&conn).unwrap();

        let s = load(&conn).unwrap();
        // Timer settings must be restored to defaults.
        assert_eq!(
            s.time_work_secs,
            90 * 60,
            "work duration must reset to 90 min"
        );
        assert_eq!(
            s.time_short_break_secs,
            5 * 60,
            "short break must reset to 5 min"
        );
        assert_eq!(s.long_break_interval, 2, "work rounds must reset to 2");
        // Non-timer settings are also wiped and reseeded to their defaults.
        assert!(
            !s.always_on_top,
            "always_on_top must reset to default false"
        );
    }

    #[test]
    fn migration_2_converts_mins_to_secs_and_removes_old_keys() {
        // Simulate a pre-migration DB: schema version 1, `*_mins` keys present.
        let conn = Connection::open_in_memory().unwrap();
        crate::db::migrations::create_v1_fixture(&conn).unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('time_work_mins', '30')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('time_short_break_mins', '7')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('time_long_break_mins', '20')",
            [],
        )
        .unwrap();

        // Upgrade the v1 fixture and verify the converted settings.
        crate::db::migrations::run(&conn).unwrap();

        // New keys must exist with correct second values.
        let work: String = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'time_work_secs'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(work, "1800");
        let short: String = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'time_short_break_secs'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(short, "420");
        let long: String = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'time_long_break_secs'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(long, "1200");

        // Old keys must be gone.
        let old_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM settings WHERE key LIKE '%_mins'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            old_count, 0,
            "old *_mins keys must be absent after MIGRATION_2"
        );
    }

    #[test]
    fn save_and_reload_appearance_settings() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "ui_font", "yahei").unwrap();
        save_setting(&conn, "ui_font_scale", "115").unwrap();
        save_setting(&conn, "background_image", "bg-123.png").unwrap();
        save_setting(&conn, "background_dim", "60").unwrap();
        let s = load(&conn).unwrap();
        assert_eq!(s.ui_font, "yahei");
        assert_eq!(s.ui_font_scale, 115);
        assert_eq!(s.background_image, "bg-123.png");
        assert_eq!(s.background_dim, 60);
    }

    #[test]
    fn appearance_settings_are_clamped() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "ui_font_scale", "999").unwrap();
        save_setting(&conn, "background_dim", "999").unwrap();
        let s = load(&conn).unwrap();
        assert_eq!(s.ui_font_scale, 125, "font scale must clamp to 125");
        assert_eq!(s.background_dim, 80, "background dim must clamp to 80");

        save_setting(&conn, "ui_font_scale", "10").unwrap();
        save_setting(&conn, "background_dim", "0").unwrap();
        let s = load(&conn).unwrap();
        assert_eq!(s.ui_font_scale, 85, "font scale must clamp to 85");
        assert_eq!(s.background_dim, 0);
    }

    #[test]
    fn close_to_tray_enabling_turns_on_the_tray_icon() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        assert!(!load(&conn).unwrap().tray_icon_enabled);

        save_setting(&conn, "min_to_tray_on_close", "true").unwrap();
        normalize_tray_settings(&conn, "min_to_tray_on_close", "true").unwrap();

        let s = load(&conn).unwrap();
        assert!(
            s.tray_icon_enabled,
            "close-to-tray needs a tray icon to restore the window"
        );
        assert!(s.min_to_tray_on_close);
    }

    #[test]
    fn turning_off_the_tray_icon_clears_tray_dependent_features() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "tray_icon_enabled", "true").unwrap();
        save_setting(&conn, "min_to_tray", "true").unwrap();
        save_setting(&conn, "min_to_tray_on_close", "true").unwrap();

        save_setting(&conn, "tray_icon_enabled", "false").unwrap();
        normalize_tray_settings(&conn, "tray_icon_enabled", "false").unwrap();

        let s = load(&conn).unwrap();
        assert!(!s.tray_icon_enabled);
        assert!(
            !s.min_to_tray && !s.min_to_tray_on_close,
            "no tray-dependent feature may outlive the tray icon"
        );
    }

    #[test]
    fn unrelated_setting_does_not_change_tray_settings() {
        let conn = setup();
        seed_defaults(&conn).unwrap();
        save_setting(&conn, "min_to_tray", "true").unwrap();
        normalize_tray_settings(&conn, "tray_icon_enabled", "true").unwrap();
        normalize_tray_settings(&conn, "always_on_top", "true").unwrap();

        let s = load(&conn).unwrap();
        assert!(s.min_to_tray);
        assert!(!s.min_to_tray_on_close);
    }

    #[test]
    fn tray_required_when_any_tray_feature_is_on() {
        let mut s = Settings::default();
        assert!(!tray_required(&s));

        s.tray_icon_enabled = true;
        assert!(tray_required(&s));

        s.tray_icon_enabled = false;
        s.min_to_tray = true;
        assert!(tray_required(&s));

        s.min_to_tray = false;
        s.min_to_tray_on_close = true;
        assert!(tray_required(&s));
    }

    #[test]
    fn boolean_settings_survive_multiple_writes() {
        // Writing the same boolean key repeatedly must not corrupt the value.
        let conn = setup();
        seed_defaults(&conn).unwrap();

        for _ in 0..5 {
            save_setting(&conn, "auto_start_work", "true").unwrap();
        }
        let s = load(&conn).unwrap();
        assert!(
            s.auto_start_work,
            "auto_start_work must remain true after repeated writes"
        );

        for _ in 0..5 {
            save_setting(&conn, "auto_start_work", "false").unwrap();
        }
        let s = load(&conn).unwrap();
        assert!(
            !s.auto_start_work,
            "auto_start_work must be false after repeated false writes"
        );
    }
}
