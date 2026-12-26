mod media;
mod shelf;
mod system;

use media::MediaState;
use shelf::ShelfFile;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;
use system::{SysMonitorState, SystemStats};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, DragDropEvent, Emitter, LogicalSize, Manager, PhysicalPosition, State,
    WebviewWindow, WindowEvent,
};

#[cfg(target_os = "macos")]
use tauri_nspanel::{
    tauri_panel, CollectionBehavior, ManagerExt, StyleMask, TrackingAreaOptions, WebviewWindowExt,
};

#[cfg(target_os = "macos")]
tauri_panel! {
    panel!(IslandPanel {
        config: {
            can_become_key_window: true,
            is_floating_panel: true
        }
        with: {
            tracking_area: {
                options: TrackingAreaOptions::new()
                    .active_always()
                    .mouse_entered_and_exited()
                    .mouse_moved(),
                auto_resize: true
            }
        }
    })
}

#[cfg(target_os = "macos")]
fn init_macos_fullscreen_panel(window: &WebviewWindow) {
    if let Ok(panel) = window.to_panel::<IslandPanel>() {
        // Float above native macOS Fullscreen Spaces AND the sliding menu bar (NSPopUpMenuWindowLevel = 101)
        panel.set_level(101);
        panel.set_floating_panel(true);
        panel.set_hides_on_deactivate(false);
        panel.set_works_when_modal(true);
        panel.set_has_shadow(false);
        panel.set_opaque(false);
        panel.set_transparent(true);
        panel.set_accepts_mouse_moved_events(true);

        // NonactivatingPanel is REQUIRED on macOS so the panel stays above Fullscreen apps
        // without stealing focus or kicking the user out of the Fullscreen Space
        let _ = panel.add_style_mask(StyleMask::empty().nonactivating_panel().into());

        // Join all Spaces + accompany native Fullscreen Spaces + stay stationary across Mission Control
        panel.set_collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .stationary()
                .ignores_cycle()
                .into(),
        );

        panel.order_front_regardless();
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
}

#[tauri::command]
fn set_island_frame(
    app: AppHandle,
    window: WebviewWindow,
    width: f64,
    height: f64,
    flush_top: Option<bool>,
) {
    position_window_top_center(&window, width, height, flush_top.unwrap_or(false));

    #[cfg(target_os = "macos")]
    {
        let app_clone = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Ok(panel) = app_clone.get_webview_panel("main") {
                if panel.is_visible() {
                    panel.set_level(101);
                    panel.order_front_regardless();
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[tauri::command]
async fn get_now_playing() -> MediaState {
    tauri::async_runtime::spawn_blocking(media::get_now_playing)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn control_media(action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || media::control_media(&action))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_system_stats(state: State<'_, SysMonitorState>) -> Result<SystemStats, String> {
    Ok(system::collect_stats(&state))
}

#[tauri::command]
async fn set_system_volume(percent: u8) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || system::set_volume(percent))
        .await
        .map_err(|e| e.to_string())?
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
    let mut builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());

    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_nspanel::init());
    }

    builder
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
            // Keep app in Accessory mode (no Dock icon) so it behaves like a native notch utility
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Track panel visibility safely across threads without touching AppKit off main thread
            let panel_visible = Arc::new(AtomicBool::new(true));

            if let Some(window) = app.get_webview_window("main") {
                position_window_top_center(&window, 230.0, 54.0, false);

                #[cfg(target_os = "macos")]
                {
                    init_macos_fullscreen_panel(&window);
                }

                #[cfg(not(target_os = "macos"))]
                {
                    let _ = window.set_visible_on_all_workspaces(true);
                    let _ = window.set_always_on_top(true);
                    let _ = window.show();
                }

                // Native global cursor hover monitor:
                // On macOS, WKWebView suppresses DOM mouseenter events on inactive NonactivatingPanel windows,
                // so polling NSEvent::mouseLocation via window.cursor_position() enables instant ZERO-CLICK
                // reveal when hovering the top-center edge (including while Auto-Hidden or in Fullscreen).
                // IMPORTANT: All AppKit NSPanel calls MUST run on the main thread via run_on_main_thread!
                let hover_win = window.clone();
                let hover_app = app.handle().clone();
                let hover_visible = Arc::clone(&panel_visible);
                std::thread::spawn(move || {
                    let mut was_hovered = false;
                    loop {
                        std::thread::sleep(Duration::from_millis(60));

                        if !hover_visible.load(Ordering::Relaxed) {
                            if was_hovered {
                                was_hovered = false;
                                let _ = hover_win.emit("island-hover", false);
                            }
                            continue;
                        }

                        if let (Ok(cursor), Ok(pos), Ok(size)) = (
                            hover_win.cursor_position(),
                            hover_win.outer_position(),
                            hover_win.outer_size(),
                        ) {
                            let scale = hover_win.scale_factor().unwrap_or(1.0);
                            let h_logical = size.height as f64 / scale;

                            // Generous zero-click hot-zone when auto-hidden at top edge
                            let (pad_x, top_y, bottom_y) = if h_logical <= 26.0 {
                                (
                                    28.0 * scale,
                                    (pos.y as f64) - 4.0 * scale,
                                    (pos.y as f64) + 28.0 * scale,
                                )
                            } else if was_hovered {
                                (
                                    6.0 * scale,
                                    (pos.y as f64) - 6.0 * scale,
                                    (pos.y as f64) + (size.height as f64) + 6.0 * scale,
                                )
                            } else {
                                (
                                    0.0,
                                    pos.y as f64,
                                    (pos.y as f64) + (size.height as f64),
                                )
                            };

                            let left_x = (pos.x as f64) - pad_x;
                            let right_x = (pos.x as f64) + (size.width as f64) + pad_x;

                            let inside = cursor.x >= left_x
                                && cursor.x <= right_x
                                && cursor.y >= top_y
                                && cursor.y <= bottom_y;

                            if inside != was_hovered {
                                was_hovered = inside;
                                #[cfg(target_os = "macos")]
                                if inside {
                                    let main_app = hover_app.clone();
                                    let _ = hover_app.run_on_main_thread(move || {
                                        if let Ok(panel) = main_app.get_webview_panel("main") {
                                            panel.set_level(101);
                                            panel.order_front_regardless();
                                        }
                                    });
                                }
                                let _ = hover_win.emit("island-hover", inside);
                            }
                        }
                    }
                });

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

            let tray_visible = Arc::clone(&panel_visible);
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("RustIsland — Dynamic Island")
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "toggle" => {
                        #[cfg(target_os = "macos")]
                        {
                            let app_clone = app.clone();
                            let vis = Arc::clone(&tray_visible);
                            let _ = app.run_on_main_thread(move || {
                                if let Ok(panel) = app_clone.get_webview_panel("main") {
                                    if panel.is_visible() {
                                        panel.hide();
                                        vis.store(false, Ordering::Relaxed);
                                    } else {
                                        panel.set_level(101);
                                        panel.order_front_regardless();
                                        vis.store(true, Ordering::Relaxed);
                                    }
                                }
                            });
                        }
                        #[cfg(not(target_os = "macos"))]
                        if let Some(win) = app.get_webview_window("main") {
                            if win.is_visible().unwrap_or(true) {
                                let _ = win.hide();
                                tray_visible.store(false, Ordering::Relaxed);
                            } else {
                                let _ = win.show();
                                tray_visible.store(true, Ordering::Relaxed);
                            }
                        }
                    }
                    "autohide" => {
                        tray_visible.store(true, Ordering::Relaxed);
                        #[cfg(target_os = "macos")]
                        {
                            let app_clone = app.clone();
                            let _ = app.run_on_main_thread(move || {
                                if let Ok(panel) = app_clone.get_webview_panel("main") {
                                    panel.order_front_regardless();
                                }
                            });
                        }
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.emit("island-toggle-autohide", ());
                        }
                    }
                    "center" => {
                        tray_visible.store(true, Ordering::Relaxed);
                        if let Some(win) = app.get_webview_window("main") {
                            position_window_top_center(&win, 230.0, 54.0, false);
                            #[cfg(target_os = "macos")]
                            {
                                let app_clone = app.clone();
                                let _ = app.run_on_main_thread(move || {
                                    if let Ok(panel) = app_clone.get_webview_panel("main") {
                                        panel.set_level(101);
                                        panel.order_front_regardless();
                                    }
                                });
                            }
                            #[cfg(not(target_os = "macos"))]
                            let _ = win.show();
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
