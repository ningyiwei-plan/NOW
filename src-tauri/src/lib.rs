pub mod audio;
pub mod background;
pub mod commands;
pub mod db;
mod focus_window;
pub mod notifications;
pub mod settings;
pub mod shortcuts;
pub mod themes;
pub mod timer;
pub mod tray;

use std::sync::Arc;

use log::LevelFilter;
use tauri::Manager;
use tauri_plugin_log::{Builder as LogBuilder, RotationStrategy, Target, TargetKind};

use commands::{
    accessibility_trusted, app_version, audio_clear_custom, audio_get_custom_info,
    audio_set_custom, background_import, background_path, background_remove, focus_item_delete,
    get_log_dir, notification_show, open_log_dir, overlay_icon_import, overlay_icon_path,
    overlay_icon_remove, sessions_clear, settings_get, settings_reset_defaults, settings_set,
    shortcuts_reload, stats_get_detailed, stats_get_heatmap, stats_get_insights, theme_delete,
    theme_save, themes_list, timer_finish, timer_get_state, timer_reset, timer_restart_round,
    timer_skip, timer_toggle, tray_supported, window_set_visibility,
};

/// Tauri's `LogDir` target resolves to
/// `{FOLDERID_LocalAppData}/{identifier}/logs`, which is not always writable
/// (locked-down profiles, sandboxed runs). Logging must never block app start,
/// so probe the folder first and fall back to stdout when it is unavailable.
fn log_targets() -> Vec<Target> {
    let writable = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .map(|base| {
            let dir = base.join("com.now.focus").join("logs");
            std::fs::create_dir_all(&dir).is_ok()
                && std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("Now.log"))
                    .is_ok()
        })
        .unwrap_or(false);
    if writable {
        vec![Target::new(TargetKind::LogDir { file_name: None })]
    } else {
        log::warn!("[app] log directory unavailable — logging to stdout");
        vec![Target::new(TargetKind::Stdout)]
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance must be registered before every other plugin. When a
        // second launch happens — common once the first window is hidden in the
        // tray — reveal the existing window instead of starting a second app
        // with its own timer and tray icon.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            LogBuilder::new()
                .targets(log_targets())
                // Keep the active log capped at 50 MB. With KeepOne the active
                // file is discarded once it reaches the cap ("new overwrites
                // old"), so users never accumulate unbounded diagnostics.
                .max_file_size(50 * 1024 * 1024)
                .rotation_strategy(RotationStrategy::KeepOne)
                .level(LevelFilter::Debug)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // Capture Rust panics to the log file before the process terminates.
            std::panic::set_hook(Box::new(|info| {
                log::error!("PANIC: {info}");
            }));

            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");

            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data directory");
            let fresh_database = !app_data_dir.join("now.db").exists();

            // --- Database ---
            let db = match db::open(&app_data_dir) {
                Ok(d) => {
                    log::info!(
                        "[app] version={} sha={}",
                        env!("APP_BUILD_VERSION"),
                        env!("APP_BUILD_SHA")
                    );
                    log::info!(
                        "Now v{} — data dir: {}",
                        env!("CARGO_PKG_VERSION"),
                        app_data_dir.display()
                    );
                    log::info!("Database opened successfully");
                    d
                }
                Err(e) => {
                    log::error!("Failed to open database: {e}");
                    panic!("failed to open database: {e}");
                }
            };
            {
                let conn = db.lock().unwrap();
                settings::seed_defaults(&conn).expect("failed to seed default settings");
                if fresh_database {
                    db::seed_example_collections(&conn).expect("failed to seed example collection");
                    log::info!("[app] seeded example collection tree on first launch");
                }
            }
            app.manage(db.clone());

            // --- Tray state (always created; icon populated only when min_to_tray is on) ---
            let tray_state = tray::TrayState::new();
            app.manage(Arc::clone(&tray_state));

            // --- Load settings once (used by Timer, Audio, etc.) ---
            let initial_settings = {
                let conn = db.lock().unwrap();
                settings::load(&conn).expect("failed to load settings")
            };

            // Apply the persisted log level before any further setup.
            if initial_settings.verbose_logging {
                log::set_max_level(LevelFilter::Debug);
                log::info!("Verbose logging enabled — log level set to DEBUG");
            } else {
                log::set_max_level(LevelFilter::Info);
            }

            // Sync tray colours from the active theme.
            let tray_theme_name = match initial_settings.theme_mode.as_str() {
                "dark" => &initial_settings.theme_dark,
                _ => &initial_settings.theme_light,
            };
            if let Some(theme) = themes::find(&app_data_dir, tray_theme_name) {
                *tray_state.colors.lock().unwrap() =
                    tray::TrayColors::from_colors_map(&theme.colors);
            }

            // --- Audio engine (optional — graceful if no audio device) ---
            if let Some(audio) = audio::AudioManager::new(&initial_settings) {
                // Restore any previously saved custom audio files.
                let audio_dir = app_data_dir.join("audio");
                if audio_dir.exists() {
                    let custom = audio::find_custom_files(&audio_dir);
                    *audio.custom_paths.lock().unwrap() = custom;
                }
                app.manage(audio);
            }

            // --- Timer controller (needs settings + AppHandle + TrayState + DB) ---
            let timer = timer::TimerController::new(
                app.handle().clone(),
                initial_settings.clone(),
                Arc::clone(&tray_state),
                db.clone(),
            );
            app.manage(timer);

            // Create the initial tray icon whenever any tray-dependent feature
            // is on: the persistent icon, minimize-to-tray, or close-to-tray.
            //
            // On Linux, TrayIconBuilder::build() can block the main thread
            // indefinitely on KDE Plasma 6 / Wayland while waiting for the
            // StatusNotifierWatcher D-Bus service to respond.  Spawning on a
            // background thread lets setup() return so the event loop starts
            // and the window can appear while the tray registers asynchronously.
            if settings::tray_required(&initial_settings) {
                #[cfg(target_os = "linux")]
                {
                    let app_handle = app.handle().clone();
                    let ts = Arc::clone(&tray_state);
                    std::thread::spawn(move || {
                        tray::create_tray(&app_handle, &ts);
                    });
                }
                #[cfg(not(target_os = "linux"))]
                tray::create_tray(app.handle(), &tray_state);
            }

            // --- Theme hot-reload watcher ---
            // The watcher must stay alive for the duration of the app.
            // Wrap in a Mutex so it satisfies Send + Sync for Tauri manage.
            if let Some(watcher) =
                themes::watcher::spawn_watcher(app_data_dir.clone(), app.handle().clone())
            {
                app.manage(std::sync::Mutex::new(watcher));
            }

            // --- Global shortcuts ---
            shortcuts::register_all(app.handle(), &initial_settings);

            // --- Window event handlers ---
            let main_window = app
                .get_webview_window("main")
                .expect("main window not found");

            // The config sets decorations:true so macOS renders the window correctly
            // (decorations:false prevents event processing on macOS). On every other
            // platform, restore the decorations-free window immediately; the window is
            // still hidden at this point so there is no visible flash.
            #[cfg(not(target_os = "macos"))]
            let _ = main_window.set_decorations(false);

            // Enable macOS window tiling/arrangement.
            //
            // Two things are required for the full native experience:
            //
            // 1. NSWindowCollectionBehaviorManaged on the NSWindow — enables the
            //    tiling popup on the green traffic-light button AND tells macOS
            //    this window participates in Spaces / tiling.
            //
            // 2. NSApplication.setWindowsMenu: — registers the "Window" menu from
            //    the menu bar as the official windows menu. macOS then dynamically
            //    injects the standard window-management items (Fill, Center,
            //    Move & Resize with Halves/Quarters/Arrange, Full Screen Tile,
            //    Bring All to Front, etc.) when the menu is opened. Tauri may or
            //    may not wire this up, so we do it explicitly here.
            #[cfg(target_os = "macos")]
            {
                use objc2::msg_send;
                use objc2::runtime::{AnyClass, AnyObject};
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};

                if let Ok(handle) = main_window.window_handle() {
                    if let RawWindowHandle::AppKit(h) = handle.as_raw() {
                        let ns_view = h.ns_view.as_ptr() as *mut AnyObject;
                        // SAFETY: ns_view is a valid NSView* supplied by Tauri/WRY.
                        let ns_window: *mut AnyObject = unsafe { msg_send![ns_view, window] };

                        // NSWindowCollectionBehaviorManaged        = 1 << 2  (tiling)
                        // NSWindowCollectionBehaviorFullScreenPrimary = 1 << 10 (full-screen)
                        let behavior: u64 = (1 << 2) | (1 << 10);
                        unsafe {
                            let _: () = msg_send![ns_window, setCollectionBehavior: behavior];
                        }

                        // Walk the main menu bar looking for the "Window" menu and
                        // register it with NSApplication. This causes macOS to
                        // auto-populate it with all standard window-management items.
                        unsafe {
                            let ns_app_class = AnyClass::get(
                                std::ffi::CStr::from_bytes_with_nul_unchecked(b"NSApplication\0"),
                            );
                            if let Some(cls) = ns_app_class {
                                let ns_app: *mut AnyObject = msg_send![cls, sharedApplication];
                                let main_menu: *mut AnyObject = msg_send![ns_app, mainMenu];
                                if !main_menu.is_null() {
                                    let count: isize = msg_send![main_menu, numberOfItems];
                                    for i in 0..count {
                                        let item: *mut AnyObject =
                                            msg_send![main_menu, itemAtIndex: i];
                                        let submenu: *mut AnyObject = msg_send![item, submenu];
                                        if submenu.is_null() {
                                            continue;
                                        }
                                        let title: *mut AnyObject = msg_send![item, title];
                                        let utf8: *const std::ffi::c_char =
                                            msg_send![title, UTF8String];
                                        if utf8.is_null() {
                                            continue;
                                        }
                                        let s =
                                            std::ffi::CStr::from_ptr(utf8).to_str().unwrap_or("");
                                        if s == "Window" {
                                            let _: () = msg_send![
                                                ns_app,
                                                setWindowsMenu: submenu
                                            ];
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Apply always-on-top from saved settings on startup.
            if initial_settings.always_on_top {
                let _ = main_window.set_always_on_top(true);
            }

            // Restore saved window position/size if all four values are present and
            // the saved rectangle still intersects at least one connected monitor.
            if let (Some(wx), Some(wy), Some(ww), Some(wh)) = (
                initial_settings.window_x,
                initial_settings.window_y,
                initial_settings.window_width,
                initial_settings.window_height,
            ) {
                let on_screen = app
                    .available_monitors()
                    .unwrap_or_default()
                    .into_iter()
                    .any(|m| {
                        let mp = m.position();
                        let ms = m.size();
                        let mx0 = mp.x as i64;
                        let my0 = mp.y as i64;
                        let mx1 = mx0 + ms.width as i64;
                        let my1 = my0 + ms.height as i64;
                        let wx0 = wx as i64;
                        let wy0 = wy as i64;
                        let wx1 = wx0 + ww as i64;
                        let wy1 = wy0 + wh as i64;
                        wx0 < mx1 && wx1 > mx0 && wy0 < my1 && wy1 > my0
                    });
                if on_screen {
                    let _ = main_window.set_position(tauri::PhysicalPosition::new(wx, wy));
                    let _ = main_window.set_size(tauri::PhysicalSize::new(ww, wh));
                }
            }

            if initial_settings.window_width.is_none() || initial_settings.window_height.is_none() {
                let _ = focus_window::resize_main(&main_window);
            }

            // Persist window position/size on move and resize, and close child windows
            // when the main window is truly closed (not hidden to tray).
            let db_for_close = db.clone();
            let win_for_close = main_window.clone();
            let app_for_close = app.handle().clone();
            let tray_for_close = Arc::clone(&tray_state);
            let db_for_pos = db.clone();
            let win_for_pos = main_window.clone();
            main_window.on_window_event(move |event| {
                match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        let close_to_tray = db_for_close
                            .lock()
                            .ok()
                            .and_then(|conn| settings::load(&conn).ok())
                            .map(|s| s.min_to_tray_on_close)
                            .unwrap_or(false);
                        let tray_available = tray_for_close
                            .icon
                            .lock()
                            .map(|icon| icon.is_some())
                            .unwrap_or(false);
                        if tray::should_hide_on_close(close_to_tray, tray_available) {
                            log::info!("[window] close requested — hiding to tray");
                            api.prevent_close();
                            let _ = win_for_close.hide();
                        } else {
                            // Main window is truly closing — close child windows if open.
                            log::info!("[window] close requested — quitting");
                            for label in ["settings", "stats", focus_window::LABEL] {
                                if let Some(win) = app_for_close.get_webview_window(label) {
                                    let _ = win.close();
                                }
                            }
                        }
                    }
                    tauri::WindowEvent::Moved(pos) => {
                        if let Ok(conn) = db_for_pos.lock() {
                            let _ = settings::save_setting(&conn, "window_x", &pos.x.to_string());
                            let _ = settings::save_setting(&conn, "window_y", &pos.y.to_string());
                        }
                    }
                    tauri::WindowEvent::Resized(size) => {
                        if let Ok(conn) = db_for_pos.lock() {
                            let _ = settings::save_setting(
                                &conn,
                                "window_width",
                                &size.width.to_string(),
                            );
                            let _ = settings::save_setting(
                                &conn,
                                "window_height",
                                &size.height.to_string(),
                            );
                            // Also capture position, since some window managers shift the
                            // window origin when resizing.
                            if let Ok(pos) = win_for_pos.outer_position() {
                                let _ =
                                    settings::save_setting(&conn, "window_x", &pos.x.to_string());
                                let _ =
                                    settings::save_setting(&conn, "window_y", &pos.y.to_string());
                            }
                        }
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .invoke_handler({
            let handler: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
                // Timer
                timer_toggle,
                commands::start_focus,
                commands::collection_list,
                commands::collection_save,
                commands::collection_rename,
                commands::collection_archive,
                commands::collection_archive_count,
                commands::collection_delete,
                commands::focus_item_context,
                commands::focus_item_list,
                commands::focus_item_save,
                commands::focus_item_rename,
                commands::focus_item_archive,
                focus_item_delete,
                commands::focus_item_rounds,
                commands::stats_by_collection,
                focus_window::focus_overlay_toggle,
                focus_window::focus_overlay_return,
                focus_window::focus_overlay_state,
                focus_window::focus_overlay_hover,
                focus_window::focus_workspace_resize,
                timer_reset,
                timer_restart_round,
                timer_skip,
                timer_finish,
                timer_get_state,
                // Settings
                settings_get,
                settings_set,
                settings_reset_defaults,
                // Themes
                themes_list,
                theme_save,
                theme_delete,
                // Background image / floating timer icon
                background_import,
                background_remove,
                background_path,
                overlay_icon_import,
                overlay_icon_remove,
                overlay_icon_path,
                // Sessions
                sessions_clear,
                // Stats
                stats_get_detailed,
                stats_get_heatmap,
                stats_get_insights,
                // Window
                window_set_visibility,
                // Shortcuts
                shortcuts_reload,
                // Audio
                audio_set_custom,
                audio_clear_custom,
                audio_get_custom_info,
                // Notifications
                notification_show,
                // Diagnostics
                open_log_dir,
                get_log_dir,
                accessibility_trusted,
                tray_supported,
                app_version,
            ];
            move |invoke: tauri::ipc::Invoke<tauri::Wry>| {
                if invoke.message.webview().label() == focus_window::LABEL
                    && !matches!(
                        invoke.message.command(),
                        "timer_get_state"
                            | "timer_toggle"
                            | "focus_overlay_return"
                            | "focus_overlay_state"
                            | "focus_overlay_hover"
                            | "settings_get"
                            | "themes_list"
                            | "overlay_icon_path"
                    )
                {
                    invoke
                        .resolver
                        .reject("Command unavailable in the floating timer.");
                    return true;
                }
                handler(invoke)
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
