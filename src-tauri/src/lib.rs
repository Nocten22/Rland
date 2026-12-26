mod media;
mod shelf;
mod system;

use media::MediaState;
use shelf::ShelfFile;
use system::{SysMonitorState, SystemStats};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    DragDropEvent, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewWindow,
    WindowEvent,
};

#[cfg(target_os = "macos")]
fn apply_macos_fullscreen_overlay(window: &WebviewWindow) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    if let Ok(ns_win_ptr) = window.ns_window() {
        unsafe {
            let ns_win = &*(ns_win_ptr as *const NSWindow);
            // Float above the macOS menu bar and above full-screen apps (NSPopUpMenuWindowLevel = 101)
            ns_win.setLevel(101);
            // Never hide when another app or fullscreen space activates
            ns_win.setHidesOnDeactivate(false);
            // Appear on all Spaces AND on top of native macOS Fullscreen Spaces
            let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle;
            ns_win.setCollectionBehavior(behavior);
        }
    }
}

fn position_window_top_center(
    window: &WebviewWindow,
    logical_w: f64,
    logical_h: f64,
    flush_top: bool,
) {
    let _ = window.set_size(LogicalSize::new(logical_w, logical_h));

    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());

    if let Some(mon) = monitor {
        let scale = mon.scale_factor();
        let mon_size = mon.size();
        let mon_pos = mon.position();

        let phys_w = (logical_w * scale).round() as i32;
        let x = mon_pos.x + ((mon_size.width as i32 - phys_w) / 2);

        let top_offset = if flush_top {
            0
        } else {
            #[cfg(target_os = "macos")]
            {
                (4.0 * scale).round() as i32
            }
            #[cfg(not(target_os = "macos"))]
            {
                (8.0 * scale).round() as i32
            }
        };

        let y = mon_pos.y + top_offset;
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }

    #[cfg(target_os = "macos")]
    apply_macos_fullscreen_overlay(window);
}

#[tauri::command]
fn set_island_frame(window: WebviewWindow, width: f64, height: f64, flush_top: Option<bool>) {
    position_window_top_center(&window, width, height, flush_top.unwrap_or(false));
}

#[tauri::command]
fn get_now_playing() -> MediaState {
    media::get_now_playing()
}

#[tauri::command]
fn control_media(action: String) -> Result<(), String> {
    media::control_media(&action)
}

#[tauri::command]
fn get_system_stats(state: State<SysMonitorState>) -> SystemStats {
    system::collect_stats(&state)
}

#[tauri::command]
fn set_system_volume(percent: u8) -> Result<(), String> {
    system::set_volume(percent)
}

#[tauri::command]
fn open_shelf_file(path: String) -> Result<(), String> {
    shelf::open_file(&path)
}

#[tauri::command]
fn reveal_shelf_file(path: String) -> Result<(), String> {
    shelf::reveal_in_folder(&path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(SysMonitorState::new())
        .invoke_handler(tauri::generate_handler![
            set_island_frame,
            get_now_playing,
            control_media,
            get_system_stats,
            set_system_volume,
            open_shelf_file,
            reveal_shelf_file,
        ])
        .setup(|app| {
            // Hide from macOS Dock so it behaves like a true notch/menu-bar overlay utility
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_visible_on_all_workspaces(true);
                let _ = window.set_always_on_top(true);
                position_window_top_center(&window, 230.0, 54.0, false);

                // Forward native OS drag-and-drop events to the React Dynamic Island
                let win_clone = window.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::DragDrop(dd) = event {
                        match dd {
                            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                                let _ = win_clone.emit("island-drag-state", true);
                            }
                            DragDropEvent::Leave => {
                                let _ = win_clone.emit("island-drag-state", false);
                            }
                            DragDropEvent::Drop { paths, .. } => {
                                let _ = win_clone.emit("island-drag-state", false);
                                let files: Vec<ShelfFile> = paths
                                    .iter()
                                    .filter_map(|p| shelf::inspect_path(&p.to_string_lossy()))
                                    .collect();
                                if !files.is_empty() {
                                    let _ = win_clone.emit("island-files-dropped", files);
                                }
                            }
                            _ => {}
                        }
                    }
                });
            }

            // Build native Menu Bar / System Tray
            let toggle_i =
                MenuItem::with_id(app, "toggle", "Show / Hide Island", true, None::<&str>)?;
            let autohide_i = MenuItem::with_id(
                app,
                "autohide",
                "Toggle Auto-Hide When Idle",
                true,
                None::<&str>,
            )?;
            let center_i =
                MenuItem::with_id(app, "center", "Recenter on Top", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit RustIsland", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_i, &autohide_i, &center_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("RustIsland — Dynamic Island")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => {
                        if let Some(win) = app.get_webview_window("main") {
                            if win.is_visible().unwrap_or(true) {
                                let _ = win.hide();
                            } else {
                                let _ = win.show();
                                #[cfg(target_os = "macos")]
                                apply_macos_fullscreen_overlay(&win);
                            }
                        }
                    }
                    "autohide" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.emit("island-toggle-autohide", ());
                        }
                    }
                    "center" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            position_window_top_center(&win, 230.0, 54.0, false);
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running RustIsland");
}
