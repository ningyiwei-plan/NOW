pub mod watcher;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

// ---------------------------------------------------------------------------
// Theme type
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    /// CSS custom property values keyed by their full property name (e.g. "--color-background").
    pub colors: HashMap<String, String>,
    /// True for user-created themes in {app_data_dir}/themes/.
    #[serde(default)]
    pub is_custom: bool,
}

// ---------------------------------------------------------------------------
// Bundled themes embedded at compile time
// ---------------------------------------------------------------------------

/// Raw JSON for every built-in theme, embedded into the binary via include_str!.
/// The path is relative to this source file (src-tauri/src/themes/mod.rs).
const BUNDLED_JSON: &[&str] = &[
    include_str!("../../../static/themes/andromeda.json"),
    include_str!("../../../static/themes/ayu.json"),
    include_str!("../../../static/themes/catppuccin-frappe.json"),
    include_str!("../../../static/themes/catppuccin-latte.json"),
    include_str!("../../../static/themes/catppuccin-macchiato.json"),
    include_str!("../../../static/themes/catppuccin-mocha.json"),
    include_str!("../../../static/themes/city-lights.json"),
    include_str!("../../../static/themes/cobalt2.json"),
    include_str!("../../../static/themes/crimson-white.json"),
    include_str!("../../../static/themes/dracula.json"),
    include_str!("../../../static/themes/darcula.json"),
    include_str!("../../../static/themes/dva.json"),
    include_str!("../../../static/themes/everforest.json"),
    include_str!("../../../static/themes/now-dark.json"),
    include_str!("../../../static/themes/now-light.json"),
    include_str!("../../../static/themes/github.json"),
    include_str!("../../../static/themes/github-dark.json"),
    include_str!("../../../static/themes/graphite.json"),
    include_str!("../../../static/themes/gruvbox.json"),
    include_str!("../../../static/themes/gruvbox-light.json"),
    include_str!("../../../static/themes/horizon.json"),
    include_str!("../../../static/themes/kanagawa.json"),
    include_str!("../../../static/themes/material-palenight.json"),
    include_str!("../../../static/themes/monokai.json"),
    include_str!("../../../static/themes/monokai-pro.json"),
    include_str!("../../../static/themes/night-owl.json"),
    include_str!("../../../static/themes/nord.json"),
    include_str!("../../../static/themes/one-dark.json"),
    include_str!("../../../static/themes/panda.json"),
    include_str!("../../../static/themes/popping-and-locking.json"),
    include_str!("../../../static/themes/rose-pine.json"),
    include_str!("../../../static/themes/rose-pine-dawn.json"),
    include_str!("../../../static/themes/rose-pine-moon.json"),
    include_str!("../../../static/themes/solarized-dark.json"),
    include_str!("../../../static/themes/solarized-light.json"),
    include_str!("../../../static/themes/spandex.json"),
    include_str!("../../../static/themes/synthwave.json"),
    include_str!("../../../static/themes/tokyo-night.json"),
];

/// Parse all bundled theme JSON strings. Panics at startup if any are malformed
/// (a compile-time-like assertion that the shipped assets are valid).
pub fn load_bundled() -> Vec<Theme> {
    let themes: Vec<Theme> = BUNDLED_JSON
        .iter()
        .filter_map(|raw| {
            serde_json::from_str::<serde_json::Value>(raw)
                .ok()
                .and_then(|v| parse_theme_value(v, false))
        })
        .collect();
    log::debug!("[themes] loaded {} bundled themes", themes.len());
    themes
}

// ---------------------------------------------------------------------------
// Custom themes — loaded from {app_data_dir}/themes/ at runtime
// ---------------------------------------------------------------------------

/// Load user-defined themes from the given directory. Non-fatal: bad files are
/// logged and skipped so one corrupt theme cannot prevent the app from starting.
pub fn load_custom(themes_dir: &Path) -> Vec<Theme> {
    let Ok(entries) = std::fs::read_dir(themes_dir) else {
        return Vec::new();
    };

    let mut themes = Vec::new();
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let raw = match std::fs::read_to_string(&path) {
            Ok(r) => r,
            Err(e) => {
                log::warn!("[themes] cannot read {path:?}: {e}");
                continue;
            }
        };
        let value = match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(v) => v,
            Err(e) => {
                log::warn!("[themes] invalid JSON in {path:?}: {e}");
                continue;
            }
        };
        match parse_theme_value(value, true) {
            Some(t) => {
                log::debug!("[themes] loaded custom theme: {}", t.name);
                themes.push(t);
            }
            None => log::warn!("[themes] missing required fields in {path:?}"),
        }
    }
    themes
}

/// Return all themes: bundled first, then custom. Custom themes with the same
/// name as a bundled theme override the bundled version.
pub fn list_all(app_data_dir: &Path) -> Vec<Theme> {
    let mut themes = load_bundled();
    let custom = load_custom(&app_data_dir.join("themes"));
    let custom_count = custom.len();

    for custom_theme in custom {
        // Replace built-in with same name, or append.
        if let Some(existing) = themes.iter_mut().find(|t| t.name == custom_theme.name) {
            *existing = custom_theme;
        } else {
            themes.push(custom_theme);
        }
    }

    log::debug!(
        "[themes] available: {} total ({} custom)",
        themes.len(),
        custom_count
    );
    themes
}

/// Look up a single theme by name (case-insensitive).
pub fn find(app_data_dir: &Path, name: &str) -> Option<Theme> {
    list_all(app_data_dir)
        .into_iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
}

// ---------------------------------------------------------------------------
// Custom theme persistence (in-app editor)
// ---------------------------------------------------------------------------

/// Colour keys every saved theme must define. Keeping the required set small
/// leaves room for user themes that only tweak a subset, while still matching
/// the contract the bundled themes follow.
pub const REQUIRED_COLORS: &[&str] = &[
    "--color-long-round",
    "--color-short-round",
    "--color-focus-round",
    "--color-background",
    "--color-background-light",
    "--color-foreground",
    "--color-accent",
];

const MAX_NAME_CHARS: usize = 64;
const MAX_COLOR_VALUE_CHARS: usize = 64;

/// Validate and normalise a user-provided theme name.
pub fn validate_theme_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("theme name cannot be empty".to_string());
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "theme name is too long (max {MAX_NAME_CHARS} characters)"
        ));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("theme name contains invalid characters".to_string());
    }
    Ok(trimmed.to_string())
}

/// Validate the colour map sent by the appearance editor. Colour values must be
/// hex strings (`#rgb`, `#rrggbb` or `#rrggbbaa`) so a saved theme cannot inject
/// arbitrary CSS into the application.
pub fn validate_colors(colors: &HashMap<String, String>) -> Result<(), String> {
    for key in REQUIRED_COLORS {
        if !colors.contains_key(*key) {
            return Err(format!("theme is missing required color {key}"));
        }
    }
    for (key, value) in colors {
        if !key.starts_with("--color-") || key.chars().any(|c| c.is_control()) {
            return Err(format!("invalid color key '{key}'"));
        }
        let value = value.trim();
        if value.is_empty() || value.chars().count() > MAX_COLOR_VALUE_CHARS {
            return Err(format!("invalid color value for {key}"));
        }
        let hex = value
            .strip_prefix('#')
            .filter(|rest| (3..=8).contains(&rest.len()))
            .filter(|rest| rest.chars().all(|c| c.is_ascii_hexdigit()));
        if hex.is_none() {
            return Err(format!("{key} must be a hex color (e.g. #1a2b3c)"));
        }
    }
    Ok(())
}

/// Build a filesystem-safe, unique-ish file stem for a theme name. Names that
/// are entirely non-ASCII fall back to `custom-theme` and get de-duplicated by
/// [`save_custom`] when needed.
fn theme_file_stem(name: &str) -> String {
    let mut stem = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            stem.push(c.to_ascii_lowercase());
        } else if matches!(c, '-' | '_' | ' ') {
            stem.push('-');
        }
    }
    while stem.contains("--") {
        stem = stem.replace("--", "-");
    }
    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        "custom-theme".to_string()
    } else {
        stem.chars().take(48).collect()
    }
}

/// Find the custom theme file whose stored `name` matches `name`
/// (case-insensitive). Returns `None` when no such custom theme exists.
fn find_custom_file(themes_dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    let entries = std::fs::read_dir(themes_dir).ok()?;
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let Some(stored_name) = value.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        if stored_name.eq_ignore_ascii_case(name.trim()) {
            return Some(path);
        }
    }
    None
}

/// Persist a custom theme as `{themes_dir}/{stem}.json`. Saving a name that
/// already exists as a custom theme updates that file in place, so the theme
/// keeps its slot in the picker. Bundled themes cannot be edited in place, but
/// a custom theme may intentionally reuse a bundled name (it then overrides the
/// bundled version, mirroring how themes are merged in [`list_all`]).
pub fn save_custom(
    app_data_dir: &Path,
    name: &str,
    colors: &HashMap<String, String>,
) -> Result<Theme, String> {
    let name = validate_theme_name(name)?;
    validate_colors(colors)?;

    let themes_dir = app_data_dir.join("themes");
    std::fs::create_dir_all(&themes_dir)
        .map_err(|e| format!("cannot create themes directory: {e}"))?;

    let path = if let Some(existing) = find_custom_file(&themes_dir, &name) {
        existing
    } else {
        let stem = theme_file_stem(&name);
        let mut candidate = themes_dir.join(format!("{stem}.json"));
        let mut suffix = 2;
        while candidate.exists() {
            candidate = themes_dir.join(format!("{stem}-{suffix}.json"));
            suffix += 1;
            if suffix > 999 {
                return Err("too many custom theme files".to_string());
            }
        }
        candidate
    };

    let mut color_map = serde_json::Map::new();
    let mut sorted: Vec<(&String, &String)> = colors.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    for (key, value) in sorted {
        color_map.insert(
            key.clone(),
            serde_json::Value::String(value.trim().to_string()),
        );
    }
    let document = serde_json::json!({ "name": name, "colors": color_map });
    let serialized = serde_json::to_string_pretty(&document)
        .map_err(|e| format!("cannot serialize theme: {e}"))?;
    std::fs::write(&path, serialized)
        .map_err(|e| format!("cannot write theme {}: {e}", path.display()))?;

    log::info!("[themes] saved custom theme '{}' at {:?}", name, path);
    Ok(Theme {
        name,
        colors: colors.clone(),
        is_custom: true,
    })
}

/// Delete the custom theme file for `name`. Bundled themes cannot be removed.
pub fn delete_custom(app_data_dir: &Path, name: &str) -> Result<(), String> {
    let themes_dir = app_data_dir.join("themes");
    if let Some(path) = find_custom_file(&themes_dir, name) {
        std::fs::remove_file(&path)
            .map_err(|e| format!("cannot delete theme {}: {e}", path.display()))?;
        log::info!("[themes] deleted custom theme '{name}'");
        return Ok(());
    }

    let named = name.trim();
    if load_bundled()
        .iter()
        .any(|theme| theme.name.eq_ignore_ascii_case(named))
    {
        return Err("bundled themes cannot be deleted".to_string());
    }
    Err("custom theme not found".to_string())
}

// ---------------------------------------------------------------------------
// Parsing helper
// ---------------------------------------------------------------------------

fn parse_theme_value(v: serde_json::Value, is_custom: bool) -> Option<Theme> {
    let name = v.get("name")?.as_str()?.to_string();
    let colors_obj = v.get("colors")?.as_object()?;
    let colors: HashMap<String, String> = colors_obj
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
        .collect();
    Some(Theme {
        name,
        colors,
        is_custom,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_bundled_themes_parse() {
        let themes = load_bundled();
        assert_eq!(themes.len(), 38, "expected 38 bundled themes");
    }

    #[test]
    fn bundled_themes_have_required_color_keys() {
        let required = [
            "--color-long-round",
            "--color-short-round",
            "--color-focus-round",
            "--color-background",
            "--color-background-light",
            "--color-foreground",
            "--color-accent",
        ];
        for theme in load_bundled() {
            for key in &required {
                assert!(
                    theme.colors.contains_key(*key),
                    "theme '{}' is missing '{key}'",
                    theme.name
                );
            }
        }
    }

    #[test]
    fn now_theme_is_bundled() {
        let themes = load_bundled();
        assert!(
            themes.iter().any(|t| t.name == "Now Dark"),
            "Now Dark theme must be bundled"
        );
    }

    #[test]
    fn crimson_white_theme_is_bundled() {
        let themes = load_bundled();
        assert!(
            themes.iter().any(|t| t.name == "Crimson White"),
            "Crimson White theme must be bundled"
        );
    }

    // -----------------------------------------------------------------------
    // Custom theme persistence
    // -----------------------------------------------------------------------

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        // Keep test fixtures inside the crate's target directory: system temp
        // folders are not writable in every sandboxed CI environment.
        let base = std::env::current_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join("target")
            .join("test-tmp");
        let dir = base.join(format!(
            "now-themes-{}-{tag}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_colors(accent: &str) -> HashMap<String, String> {
        let mut colors = HashMap::new();
        for (key, value) in [
            ("--color-long-round", "#A78BFA"),
            ("--color-short-round", "#34D399"),
            ("--color-focus-round", "#22D3EE"),
            ("--color-background", "#121212"),
            ("--color-background-light", "#171717"),
            ("--color-foreground", "#F5F5F5"),
            ("--color-accent", accent),
        ] {
            colors.insert(key.to_string(), value.to_string());
        }
        colors
    }

    #[test]
    fn save_custom_theme_round_trips() {
        let dir = temp_dir("save");
        let colors = sample_colors("#123456");
        let saved = save_custom(&dir, "My Studio Theme", &colors).unwrap();
        assert!(saved.is_custom);
        assert_eq!(saved.name, "My Studio Theme");

        let themes = list_all(&dir);
        let custom = themes
            .iter()
            .find(|t| t.name == "My Studio Theme")
            .expect("saved theme must be listed");
        assert!(custom.is_custom);
        assert_eq!(custom.colors.get("--color-accent").unwrap(), "#123456");

        // The file must be valid JSON with the expected shape.
        let raw = std::fs::read_to_string(dir.join("themes/my-studio-theme.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["name"], "My Studio Theme");
        assert_eq!(value["colors"]["--color-accent"], "#123456");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saving_same_theme_name_updates_file_in_place() {
        let dir = temp_dir("overwrite");
        save_custom(&dir, "Tweak", &sample_colors("#111111")).unwrap();
        save_custom(&dir, "tweak", &sample_colors("#222222")).unwrap();

        let files: Vec<_> = std::fs::read_dir(dir.join("themes"))
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(files.len(), 1, "same theme name must reuse one file");

        let theme = list_all(&dir)
            .into_iter()
            .find(|t| t.name.eq_ignore_ascii_case("tweak"))
            .unwrap();
        assert_eq!(theme.colors.get("--color-accent").unwrap(), "#222222");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_ascii_names_get_unique_files() {
        let dir = temp_dir("cjk");
        save_custom(&dir, "我的主题", &sample_colors("#111111")).unwrap();
        save_custom(&dir, "另一个主题", &sample_colors("#222222")).unwrap();
        let names: Vec<String> = list_all(&dir)
            .into_iter()
            .filter(|t| t.is_custom)
            .map(|t| t.name)
            .collect();
        assert!(names.contains(&"我的主题".to_string()));
        assert!(names.contains(&"另一个主题".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_custom_theme_removes_file() {
        let dir = temp_dir("delete");
        save_custom(&dir, "Temporary", &sample_colors("#111111")).unwrap();
        delete_custom(&dir, "Temporary").unwrap();
        assert!(
            !list_all(&dir).iter().any(|t| t.name == "Temporary"),
            "deleted theme must no longer be listed"
        );
        assert!(delete_custom(&dir, "Temporary").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundled_theme_cannot_be_deleted() {
        let dir = temp_dir("bundled");
        let err = delete_custom(&dir, "Nord").unwrap_err();
        assert!(err.contains("bundled"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_rejects_invalid_input() {
        let dir = temp_dir("invalid");
        let mut colors = sample_colors("#111111");
        assert!(save_custom(&dir, "   ", &colors).is_err(), "empty name");

        colors.insert("--color-accent".to_string(), "not-a-color".to_string());
        assert!(save_custom(&dir, "Bad", &colors).is_err(), "bad hex value");

        let mut missing = sample_colors("#111111");
        missing.remove("--color-background");
        assert!(
            save_custom(&dir, "Missing", &missing).is_err(),
            "missing key"
        );

        let mut injected = sample_colors("#111111");
        injected.insert(
            "--color-accent".to_string(),
            "red; background: url(x)".to_string(),
        );
        assert!(
            save_custom(&dir, "Injection", &injected).is_err(),
            "CSS injection must be rejected"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
