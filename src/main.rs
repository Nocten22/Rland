#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod media;
mod platform;
mod shelf;
mod spring;
mod system;

use chrono::Local;
use egui::{
    pos2, vec2, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Layout, Rect, Sense,
    Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2,
};
use media::MediaState;
use platform::NativeWindow;
use raw_window_handle::HasWindowHandle;
use shelf::ShelfFile;
use spring::{configure_apple_fonts, load_autohide, save_autohide, Spring};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use system::{SystemMonitor, SystemStats};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Media,
    Timer,
    System,
    Shelf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerMode {
    Countdown,
    Stopwatch,
}

#[derive(Debug, Clone)]
enum HudAlert {
    Charging(u8),
    Volume(u8, bool),
    TimerDone,
    FileAdded(usize),
}

struct SharedWorkerState {
    media: MediaState,
    stats: SystemStats,
    artwork_url: Option<String>,
    artwork_rgba: Option<([usize; 2], Vec<u8>)>,
    artwork_dirty: bool,
}

impl Default for SharedWorkerState {
    fn default() -> Self {
        Self {
            media: MediaState::default(),
            stats: SystemStats::default(),
            artwork_url: None,
            artwork_rgba: None,
            artwork_dirty: false,
        }
    }
}

struct RustIslandApp {
    native_win: Option<NativeWindow>,
    initialized: bool,
    _tray: Option<TrayIcon>,
    tray_toggle_id: String,
    tray_autohide_id: String,
    tray_center_id: String,
    tray_quit_id: String,

    visible: bool,
    expanded: bool,
    pinned: bool,
    auto_hide: bool,
    is_auto_hidden: bool,
    active_tab: Tab,

    // Hover & timing
    was_hovered: bool,
    hover_leave_at: Option<Instant>,
    idle_since: Instant,
    last_frame_time: Instant,
    last_win_frame: (f64, f64, bool),
    collapse_frame_at: Option<Instant>,

    // Springs for authentic Apple Dynamic Island physics
    w_spring: Spring,
    h_spring: Spring,
    r_spring: Spring,
    sat_spring: Spring,

    // Shared background telemetry
    shared: Arc<Mutex<SharedWorkerState>>,
    media: MediaState,
    is_seeking_media: bool,
    last_seek_sent: Instant,
    stats: SystemStats,
    artwork_tex: Option<TextureHandle>,
    prev_charging: Option<bool>,
    prev_volume: Option<u8>,
    ignore_next_vol_hud: bool,

    // Timer & Stopwatch
    timer_mode: TimerMode,
    timer_total_sec: f64,
    timer_remaining_sec: f64,
    timer_running: bool,
    stopwatch_sec: f64,
    stopwatch_running: bool,

    // File Shelf
    shelf_files: Vec<ShelfFile>,
    is_dragging_files: bool,

    // Transient HUD Alert
    hud_alert: Option<(HudAlert, Instant)>,
}

impl RustIslandApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_apple_fonts(&cc.egui_ctx);

        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = Color32::TRANSPARENT;
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.override_text_color = Some(Color32::WHITE);
        cc.egui_ctx.set_visuals(visuals);

        let shared = Arc::new(Mutex::new(SharedWorkerState::default()));
        spawn_telemetry_worker(Arc::clone(&shared), cc.egui_ctx.clone());

        // Setup native Menu Bar / System Tray
        let toggle_i = MenuItem::new("Show / Hide Island", true, None);
        let autohide_i = MenuItem::new("Toggle Auto-Hide When Idle", true, None);
        let center_i = MenuItem::new("Recenter on Top", true, None);
        let quit_i = MenuItem::new("Quit RustIsland", true, None);

        let tray_toggle_id = toggle_i.id().0.clone();
        let tray_autohide_id = autohide_i.id().0.clone();
        let tray_center_id = center_i.id().0.clone();
        let tray_quit_id = quit_i.id().0.clone();

        let tray = (|| -> Option<TrayIcon> {
            let menu = Menu::new();
            let _ = menu.append(&toggle_i);
            let _ = menu.append(&autohide_i);
            let _ = menu.append(&center_i);
            let _ = menu.append(&quit_i);

            let png_bytes = include_bytes!("../assets/tray-icon.png");
            let img = image::load_from_memory(png_bytes).ok()?.to_rgba8();
            let (w, h) = img.dimensions();
            let icon = Icon::from_rgba(img.into_raw(), w, h).ok()?;

            TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("RustIsland — Dynamic Island")
                .with_icon(icon)
                .build()
                .ok()
        })();

        let now = Instant::now();
        Self {
            native_win: None,
            initialized: false,
            _tray: tray,
            tray_toggle_id,
            tray_autohide_id,
            tray_center_id,
            tray_quit_id,

            visible: true,
            expanded: false,
            pinned: false,
            auto_hide: load_autohide(),
            is_auto_hidden: false,
            active_tab: Tab::Media,

            was_hovered: false,
            hover_leave_at: None,
            idle_since: now,
            last_frame_time: now,
            last_win_frame: (230.0, 54.0, false),
            collapse_frame_at: None,

            w_spring: Spring::new(186.0, 380.0, 29.0),
            h_spring: Spring::new(36.0, 380.0, 29.0),
            r_spring: Spring::new(18.0, 380.0, 29.0),
            sat_spring: Spring::new(0.0, 400.0, 28.0),

            shared,
            media: MediaState::default(),
            is_seeking_media: false,
            last_seek_sent: now,
            stats: SystemStats::default(),
            artwork_tex: None,
            prev_charging: None,
            prev_volume: None,
            ignore_next_vol_hud: false,

            timer_mode: TimerMode::Countdown,
            timer_total_sec: 300.0,
            timer_remaining_sec: 300.0,
            timer_running: false,
            stopwatch_sec: 0.0,
            stopwatch_running: false,

            shelf_files: Vec::new(),
            is_dragging_files: false,
            hud_alert: None,
        }
    }

    fn show_hud(&mut self, alert: HudAlert, dur_ms: u64) {
        self.is_auto_hidden = false;
        self.idle_since = Instant::now();
        self.hud_alert = Some((alert, Instant::now() + Duration::from_millis(dur_ms)));
    }

    fn has_active_timer(&self) -> bool {
        self.timer_running
            || self.stopwatch_running
            || (self.timer_remaining_sec > 0.0 && self.timer_remaining_sec < self.timer_total_sec)
    }

    fn sync_from_worker(&mut self, ctx: &egui::Context) {
        let (new_media, new_stats, artwork_update) = {
            let Ok(mut st) = self.shared.lock() else {
                return;
            };
            let art = if st.artwork_dirty {
                st.artwork_dirty = false;
                Some(st.artwork_rgba.clone())
            } else {
                None
            };
            (st.media.clone(), st.stats.clone(), art)
        };

        let mut merged_media = new_media;
        if merged_media.active
            && !merged_media.playback_known
            && self.media.active
            && merged_media.title == self.media.title
        {
            merged_media.is_playing = self.media.is_playing;
        }
        // Don't overwrite slider position while user is actively scrubbing or within 1.2s of a seek
        if self.is_seeking_media || Instant::now().duration_since(self.last_seek_sent) < Duration::from_millis(1200) {
            if merged_media.title == self.media.title && merged_media.duration_sec > 0.0 {
                merged_media.position_sec = self.media.position_sec;
            }
        }
        self.media = merged_media;

        if let Some(prev_chg) = self.prev_charging {
            if !prev_chg && new_stats.is_charging {
                let pct = new_stats.battery_percent.unwrap_or(100);
                self.show_hud(HudAlert::Charging(pct), 2600);
            }
        }
        self.prev_charging = Some(new_stats.is_charging);

        if let Some(prev_vol) = self.prev_volume {
            if prev_vol != new_stats.volume_percent {
                if self.ignore_next_vol_hud {
                    self.ignore_next_vol_hud = false;
                } else {
                    self.show_hud(
                        HudAlert::Volume(new_stats.volume_percent, new_stats.is_muted),
                        1900,
                    );
                }
            }
        }
        self.prev_volume = Some(new_stats.volume_percent);
        self.stats = new_stats;

        if let Some(art_opt) = artwork_update {
            if let Some((size, rgba)) = art_opt {
                let img = ColorImage::from_rgba_unmultiplied(size, &rgba);
                self.artwork_tex =
                    Some(ctx.load_texture("island_artwork", img, TextureOptions::LINEAR));
            } else {
                self.artwork_tex = None;
            }
        }
    }

    fn process_tray_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let id = &ev.id.0;
            if id == &self.tray_toggle_id {
                self.visible = !self.visible;
                if let Some(win) = self.native_win {
                    win.set_visible(self.visible);
                }
            } else if id == &self.tray_autohide_id {
                self.auto_hide = !self.auto_hide;
                save_autohide(self.auto_hide);
                self.is_auto_hidden = false;
                self.idle_since = Instant::now();
                self.visible = true;
                if let Some(win) = self.native_win {
                    win.set_visible(true);
                }
            } else if id == &self.tray_center_id {
                self.visible = true;
                self.is_auto_hidden = false;
                self.idle_since = Instant::now();
                if let Some(win) = self.native_win {
                    win.set_top_center_frame(230.0, 54.0, false);
                    win.set_visible(true);
                }
                self.last_win_frame = (230.0, 54.0, false);
            } else if id == &self.tray_quit_id {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                std::process::exit(0);
            }
        }
    }

    fn sync_window_frame(&mut self, target_w: f64, target_h: f64, flush_top: bool, now: Instant) {
        let Some(win) = self.native_win else {
            return;
        };
        let desired = (target_w, target_h, flush_top);
        if desired == self.last_win_frame {
            self.collapse_frame_at = None;
            return;
        }

        let growing = target_w > self.last_win_frame.0 || target_h > self.last_win_frame.1;
        if growing {
            self.collapse_frame_at = None;
            win.set_top_center_frame(target_w, target_h, flush_top);
            if self.visible {
                win.order_front();
            }
            self.last_win_frame = desired;
        } else {
            // Wait until the shrink spring finishes so the pill never clips while collapsing
            match self.collapse_frame_at {
                None => self.collapse_frame_at = Some(now + Duration::from_millis(280)),
                Some(due) if now >= due => {
                    win.set_top_center_frame(target_w, target_h, flush_top);
                    self.last_win_frame = desired;
                    self.collapse_frame_at = None;
                }
                _ => {}
            }
        }
    }
}

fn spawn_telemetry_worker(shared: Arc<Mutex<SharedWorkerState>>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let mut sys = SystemMonitor::new();
        let mut last_art_url: Option<String> = None;
        let mut tick: u64 = 0;

        loop {
            // Poll media every 1.8s, system every 3.6s
            let media_state = media::get_now_playing();
            let stats = if tick % 2 == 0 {
                Some(sys.collect())
            } else {
                None
            };

            let mut new_art: Option<Option<([usize; 2], Vec<u8>)>> = None;
            if media_state.artwork_url != last_art_url {
                last_art_url = media_state.artwork_url.clone();
                if let Some(ref url) = last_art_url {
                    new_art = Some(media::fetch_artwork_rgba(url));
                } else {
                    new_art = Some(None);
                }
            }

            if let Ok(mut st) = shared.lock() {
                st.media = media_state;
                if let Some(s) = stats {
                    st.stats = s;
                }
                if let Some(art) = new_art {
                    st.artwork_url = last_art_url.clone();
                    st.artwork_rgba = art;
                    st.artwork_dirty = true;
                }
            }

            ctx.request_repaint();
            tick = tick.wrapping_add(1);
            std::thread::sleep(Duration::from_millis(1800));
        }
    });
}

fn format_mmss(sec: f64) -> String {
    let s = sec.max(0.0).ceil() as u64;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let rem = s % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, rem)
    } else {
        format!("{:02}:{:02}", m, rem)
    }
}

fn format_stopwatch(sec: f64) -> String {
    let ms = (sec.max(0.0) * 1000.0) as u64;
    let total_s = ms / 1000;
    let m = total_s / 60;
    let s = total_s % 60;
    let tenths = (ms % 1000) / 100;
    format!("{:02}:{:02}.{}", m, s, tenths)
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let taken: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", taken.trim_end())
    } else {
        taken
    }
}

impl eframe::App for RustIslandApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame_time = now;

        // One-time macOS NSPanel / Windows topmost initialization
        if !self.initialized {
            if let Ok(handle) = frame.window_handle() {
                if let Some(nw) = NativeWindow::from_raw(handle.as_raw()) {
                    nw.init_overlay();
                    nw.set_top_center_frame(230.0, 54.0, false);
                    self.native_win = Some(nw);
                    self.last_win_frame = (230.0, 54.0, false);
                    self.initialized = true;
                }
            }
        }

        self.process_tray_events(ctx);
        self.sync_from_worker(ctx);

        // Expire transient HUD
        if let Some((_, exp)) = &self.hud_alert {
            if now >= *exp {
                self.hud_alert = None;
                self.idle_since = now;
            }
        }

        // Advance Timer / Stopwatch
        if self.timer_running {
            self.timer_remaining_sec -= dt as f64;
            if self.timer_remaining_sec <= 0.0 {
                self.timer_remaining_sec = 0.0;
                self.timer_running = false;
                self.show_hud(HudAlert::TimerDone, 3500);
            }
        }
        if self.stopwatch_running {
            self.stopwatch_sec += dt as f64;
        }

        // Smoothly interpolate media playback progress between 1.8s polls
        if self.media.active
            && self.media.is_playing
            && self.media.duration_sec > 0.0
            && !self.is_seeking_media
        {
            self.media.position_sec = (self.media.position_sec + dt as f64).min(self.media.duration_sec);
        }

        // Handle Native OS Drag & Drop
        let (hovering_files, dropped_files) = ctx.input(|i| {
            (
                !i.raw.hovered_files.is_empty(),
                i.raw.dropped_files.clone(),
            )
        });
        self.is_dragging_files = hovering_files;
        if hovering_files {
            self.is_auto_hidden = false;
            self.expanded = true;
            self.active_tab = Tab::Shelf;
        }
        if !dropped_files.is_empty() {
            let mut added = 0;
            for df in dropped_files {
                if let Some(path) = df.path {
                    if let Some(sf) = shelf::inspect_path(&path) {
                        if !self.shelf_files.iter().any(|f| f.path == sf.path) {
                            self.shelf_files.insert(0, sf);
                            added += 1;
                        }
                    }
                }
            }
            if added > 0 {
                self.active_tab = Tab::Shelf;
                self.expanded = true;
                self.show_hud(HudAlert::FileAdded(added), 2000);
            }
        }

        // Zero-click global cursor hover detection (runs safely on main thread!)
        if self.visible {
            if let Some(win) = self.native_win {
                let hovered = win.is_cursor_hovering(self.is_auto_hidden, self.was_hovered);
                if hovered {
                    self.hover_leave_at = None;
                    if !self.was_hovered {
                        win.order_front();
                    }
                    self.is_auto_hidden = false;
                    self.expanded = true;
                    self.idle_since = now;
                } else if self.was_hovered {
                    self.hover_leave_at = Some(now + Duration::from_millis(240));
                }
                self.was_hovered = hovered;
            }
        }

        if let Some(leave_due) = self.hover_leave_at {
            if now >= leave_due {
                self.hover_leave_at = None;
                if !self.pinned && !self.is_dragging_files && !self.is_seeking_media {
                    self.expanded = false;
                    self.idle_since = now;
                }
            }
        }

        // Auto-Hide timer when idle
        if self.auto_hide
            && !self.expanded
            && !self.pinned
            && !self.is_dragging_files
            && self.hud_alert.is_none()
        {
            if now.duration_since(self.idle_since) >= Duration::from_millis(2800) {
                self.is_auto_hidden = true;
            }
        } else {
            self.is_auto_hidden = false;
        }

        let has_media = self.media.active;
        let has_timer = self.has_active_timer();
        let has_hud = self.hud_alert.is_some();
        let is_open = self.expanded || self.is_dragging_files;
        let show_satellite = !is_open && !has_hud && !self.is_auto_hidden && has_media && has_timer;

        // Target pill dimensions
        let (pill_w, pill_h, pill_r) = if is_open {
            (408.0_f32, 184.0_f32, 34.0_f32)
        } else if has_hud {
            (268.0, 40.0, 20.0)
        } else if self.is_auto_hidden {
            (92.0, 6.0, 3.0)
        } else if has_media || has_timer {
            (226.0, 36.0, 18.0)
        } else {
            (186.0, 36.0, 18.0)
        };

        // Native window frame dimensions
        let (win_w, win_h, flush_top) = if is_open {
            (436.0, 208.0, false)
        } else if has_hud {
            (300.0, 58.0, false)
        } else if self.is_auto_hidden {
            (140.0, 18.0, true)
        } else if show_satellite {
            (296.0, 54.0, false)
        } else if has_media || has_timer {
            (256.0, 54.0, false)
        } else {
            (224.0, 54.0, false)
        };
        self.sync_window_frame(win_w, win_h, flush_top, now);

        // Step springs
        self.w_spring.set_target(pill_w);
        self.h_spring.set_target(pill_h);
        self.r_spring.set_target(pill_r);
        self.sat_spring.set_target(if show_satellite { 1.0 } else { 0.0 });

        let anim_w = self.w_spring.step(dt);
        let anim_h = self.h_spring.step(dt);
        let anim_r = self.r_spring.step(dt);
        let anim_s = self.sat_spring.step(dt);
        let spring_moving = anim_w || anim_h || anim_r || anim_s;

        // Render Dynamic Island on completely transparent canvas
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let avail = ui.max_rect();
                let cur_w = self.w_spring.value.max(40.0);
                let cur_h = self.h_spring.value.max(6.0);
                let cur_r = self.r_spring.value.clamp(3.0, (cur_h * 0.5).max(3.0));
                let sat_t = self.sat_spring.value.clamp(0.0, 1.0);

                let sat_total_w = if sat_t > 0.02 { (36.0 + 8.0) * sat_t } else { 0.0 };
                let top_y = if self.is_auto_hidden && !is_open {
                    avail.top() + 1.0
                } else {
                    avail.top() + 4.0
                };
                let center_x = avail.center().x - sat_total_w * 0.5;
                let pill_rect =
                    Rect::from_min_size(pos2(center_x - cur_w * 0.5, top_y), vec2(cur_w, cur_h));

                let painter = ui.painter();

                // Soft ambient shadow + obsidian pill + crisp Apple hairline rim
                if !self.is_auto_hidden || is_open {
                    let sh1 = pill_rect.expand2(vec2(3.0, 4.0)).translate(vec2(0.0, 3.0));
                    painter.rect_filled(
                        sh1,
                        CornerRadius::same((cur_r + 3.0).min(40.0) as u8),
                        Color32::from_black_alpha(70),
                    );
                    let sh2 = pill_rect.expand2(vec2(1.0, 2.0)).translate(vec2(0.0, 1.5));
                    painter.rect_filled(
                        sh2,
                        CornerRadius::same((cur_r + 1.0).min(38.0) as u8),
                        Color32::from_black_alpha(110),
                    );
                }

                let bg_alpha = if self.is_auto_hidden && !is_open { 165 } else { 255 };
                painter.rect_filled(
                    pill_rect,
                    CornerRadius::same(cur_r.round() as u8),
                    Color32::from_rgba_unmultiplied(0, 0, 0, bg_alpha),
                );
                painter.rect_stroke(
                    pill_rect,
                    CornerRadius::same(cur_r.round() as u8),
                    Stroke::new(0.85_f32, Color32::from_white_alpha(if self.is_auto_hidden && !is_open { 30 } else { 24 })),
                    StrokeKind::Inside,
                );

                // Detached Satellite Bubble (when BOTH Music & Timer are running!)
                if sat_t > 0.05 {
                    let sat_d = 36.0 * sat_t;
                    let sat_center = pos2(pill_rect.right() + 8.0 * sat_t + sat_d * 0.5, pill_rect.center().y);
                    let sat_rect = Rect::from_center_size(sat_center, vec2(sat_d, sat_d));
                    painter.circle_filled(
                        sat_center + vec2(0.0, 2.0),
                        sat_d * 0.5 + 2.0,
                        Color32::from_black_alpha((80.0 * sat_t) as u8),
                    );
                    painter.circle_filled(sat_center, sat_d * 0.5, Color32::BLACK);
                    painter.circle_stroke(
                        sat_center,
                        sat_d * 0.5,
                        Stroke::new(0.85_f32, Color32::from_white_alpha(24)),
                    );
                    icons::draw_timer_icon(
                        painter,
                        sat_center,
                        6.5 * sat_t,
                        Color32::from_rgb(255, 159, 10),
                    );
                    let resp = ui.interact(sat_rect, egui::Id::new("sat_btn"), Sense::click());
                    if resp.clicked() {
                        self.active_tab = Tab::Timer;
                        self.expanded = true;
                    }
                }

                // Draw content inside pill
                let time_sec = ctx.input(|i| i.time);
                if self.is_auto_hidden && !is_open && !has_hud {
                    let bar = Rect::from_center_size(pill_rect.center(), vec2(38.0, 2.0));
                    painter.rect_filled(bar, CornerRadius::same(1), Color32::from_white_alpha(85));
                } else if is_open && cur_h > 110.0 {
                    self.draw_expanded_content(ui, pill_rect, time_sec);
                } else if let Some((ref alert, _)) = self.hud_alert.clone() {
                    self.draw_hud_content(ui, pill_rect, alert);
                } else if cur_h >= 24.0 {
                    self.draw_compact_content(ui, pill_rect, time_sec);
                }
            });

        // Smart repaint scheduling: 60 FPS ONLY during active motion/animation, low-power when idle!
        let waveform_visible = !self.is_auto_hidden
            && self.media.active
            && self.media.is_playing
            && (!is_open || self.active_tab == Tab::Media);

        if spring_moving || waveform_visible || self.stopwatch_running {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if self.timer_running || has_hud || self.collapse_frame_at.is_some() || self.hover_leave_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(60));
        } else {
            // 75ms lightweight poll for zero-click global cursor hover & auto-hide timer (CPU ~0.0%)
            ctx.request_repaint_after(Duration::from_millis(75));
        }
    }
}

impl RustIslandApp {
    fn draw_compact_content(&mut self, ui: &mut egui::Ui, rect: Rect, time_sec: f64) {
        let painter = ui.painter();
        let inner = rect.shrink2(vec2(12.0, 0.0));

        if self.media.active {
            // Left: mini rounded album art
            let art_rect = Rect::from_min_size(
                pos2(inner.left(), inner.center().y - 10.0),
                vec2(20.0, 20.0),
            );
            self.draw_artwork_box(painter, art_rect, 6);

            // Title
            let title = truncate_str(&self.media.title, 18);
            painter.text(
                pos2(art_rect.right() + 7.0, inner.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(11.5),
                Color32::from_white_alpha(232),
            );

            // Right: compact animated waveform
            let wave_rect = Rect::from_min_size(
                pos2(inner.right() - 22.0, inner.center().y - 7.0),
                vec2(22.0, 14.0),
            );
            let wave_col = if self.media.app_name == "Spotify" {
                Color32::from_rgb(29, 185, 84)
            } else {
                Color32::from_rgb(250, 88, 106)
            };
            icons::draw_waveform(painter, wave_rect, time_sec, self.media.is_playing, true, wave_col);
        } else if self.has_active_timer() {
            let amber = Color32::from_rgb(255, 159, 10);
            icons::draw_timer_icon(painter, pos2(inner.left() + 7.0, inner.center().y), 5.5, amber);
            let label = if self.timer_mode == TimerMode::Countdown {
                "Timer"
            } else {
                "Stopwatch"
            };
            painter.text(
                pos2(inner.left() + 18.0, inner.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(11.0),
                amber,
            );
            let readout = if self.timer_mode == TimerMode::Countdown {
                format_mmss(self.timer_remaining_sec)
            } else {
                format_stopwatch(self.stopwatch_sec)
            };
            painter.text(
                pos2(inner.right(), inner.center().y),
                Align2::RIGHT_CENTER,
                readout,
                FontId::monospace(12.5),
                amber,
            );
        } else {
            // Idle Authentic Dynamic Island: TrueDepth sensor + Clock + Battery
            icons::draw_truedepth_camera(painter, pos2(inner.left() + 5.0, inner.center().y));
            let clock = Local::now().format("%H:%M").to_string();
            painter.text(
                pos2(inner.left() + 17.0, inner.center().y),
                Align2::LEFT_CENTER,
                clock,
                FontId::proportional(11.5),
                Color32::from_white_alpha(210),
            );

            let mut right_x = inner.right();
            if let Some(pct) = self.stats.battery_percent {
                let bat_col = if self.stats.is_charging {
                    Color32::from_rgb(48, 209, 88)
                } else if pct <= 20 {
                    Color32::from_rgb(255, 69, 58)
                } else {
                    Color32::from_white_alpha(150)
                };
                let txt = format!("{}%", pct);
                let g = painter.text(
                    pos2(right_x, inner.center().y),
                    Align2::RIGHT_CENTER,
                    txt,
                    FontId::proportional(10.5),
                    bat_col,
                );
                right_x = g.left() - 5.0;
                if self.stats.is_charging {
                    icons::draw_bolt(painter, pos2(right_x - 3.0, inner.center().y), 9.0, bat_col);
                    right_x -= 11.0;
                }
            }
            if !self.shelf_files.is_empty() {
                painter.text(
                    pos2(right_x, inner.center().y),
                    Align2::RIGHT_CENTER,
                    format!("[{}]", self.shelf_files.len()),
                    FontId::proportional(10.0),
                    Color32::from_rgb(100, 210, 255),
                );
            }
        }
    }

    fn draw_hud_content(&self, ui: &mut egui::Ui, rect: Rect, alert: &HudAlert) {
        let painter = ui.painter();
        let inner = rect.shrink2(vec2(15.0, 0.0));
        let cy = inner.center().y;

        match alert {
            HudAlert::Charging(pct) => {
                let green = Color32::from_rgb(48, 209, 88);
                icons::draw_bolt(painter, pos2(inner.left() + 6.0, cy), 13.0, green);
                painter.text(
                    pos2(inner.left() + 20.0, cy),
                    Align2::LEFT_CENTER,
                    "Charging",
                    FontId::proportional(12.5),
                    Color32::from_white_alpha(235),
                );
                painter.text(
                    pos2(inner.right(), cy),
                    Align2::RIGHT_CENTER,
                    format!("{}%", pct),
                    FontId::proportional(13.5),
                    green,
                );
            }
            HudAlert::Volume(pct, muted) => {
                icons::draw_speaker(
                    painter,
                    pos2(inner.left() + 7.0, cy),
                    13.0,
                    *muted || *pct == 0,
                    Color32::WHITE,
                );
                painter.text(
                    pos2(inner.left() + 21.0, cy),
                    Align2::LEFT_CENTER,
                    "Volume",
                    FontId::proportional(11.5),
                    Color32::from_white_alpha(210),
                );
                let bar = Rect::from_min_size(pos2(inner.right() - 120.0, cy - 3.0), vec2(84.0, 6.0));
                painter.rect_filled(bar, CornerRadius::same(3), Color32::from_white_alpha(45));
                let fill_w = (bar.width() * (*pct as f32 / 100.0)).max(0.0);
                painter.rect_filled(
                    Rect::from_min_size(bar.min, vec2(fill_w, 6.0)),
                    CornerRadius::same(3),
                    Color32::WHITE,
                );
                painter.text(
                    pos2(inner.right(), cy),
                    Align2::RIGHT_CENTER,
                    format!("{}%", pct),
                    FontId::proportional(11.0),
                    Color32::from_white_alpha(215),
                );
            }
            HudAlert::TimerDone => {
                let amber = Color32::from_rgb(255, 159, 10);
                icons::draw_timer_icon(painter, pos2(inner.left() + 7.0, cy), 6.0, amber);
                painter.text(
                    pos2(inner.left() + 20.0, cy),
                    Align2::LEFT_CENTER,
                    "Timer Selesai!",
                    FontId::proportional(12.5),
                    amber,
                );
                painter.text(
                    pos2(inner.right(), cy),
                    Align2::RIGHT_CENTER,
                    "00:00",
                    FontId::monospace(11.5),
                    Color32::from_white_alpha(150),
                );
            }
            HudAlert::FileAdded(count) => {
                let blue = Color32::from_rgb(100, 210, 255);
                painter.text(
                    pos2(inner.center().x, cy),
                    Align2::CENTER_CENTER,
                    format!("{} file disimpan ke Shelf", count),
                    FontId::proportional(12.0),
                    blue,
                );
            }
        }
    }

    fn draw_artwork_box(&self, painter: &egui::Painter, rect: Rect, radius: u8) {
        if let Some(ref tex) = self.artwork_tex {
            painter.image(
                tex.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            // Crisp rounded frame mask blending seamlessly into #000000 pill
            painter.rect_stroke(
                rect.expand(1.2),
                CornerRadius::same(radius + 1),
                Stroke::new(3.0_f32, Color32::BLACK),
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(radius),
                Stroke::new(0.8_f32, Color32::from_white_alpha(38)),
                StrokeKind::Inside,
            );
        } else {
            painter.rect_filled(rect, CornerRadius::same(radius), Color32::from_rgb(44, 24, 58));
            painter.rect_stroke(
                rect,
                CornerRadius::same(radius),
                Stroke::new(0.8_f32, Color32::from_white_alpha(34)),
                StrokeKind::Inside,
            );
            icons::draw_disc(
                painter,
                rect.center(),
                rect.width() * 0.26,
                Color32::from_white_alpha(200),
            );
        }
    }

    fn draw_expanded_content(&mut self, ui: &mut egui::Ui, pill_rect: Rect, time_sec: f64) {
        let content_rect = pill_rect.shrink2(vec2(16.0, 12.0));
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(Layout::top_down(Align::Min)),
        );

        // ===== Top Segmented Bar: Tabs + Eye (Auto-Hide) + Pin/Clock =====
        let top_rect = Rect::from_min_size(content_rect.min, vec2(content_rect.width(), 26.0));
        let painter = child_ui.painter();

        // Segmented tabs capsule background
        let seg_rect = Rect::from_min_size(top_rect.min, vec2(236.0, 24.0));
        painter.rect_filled(seg_rect, CornerRadius::same(12), Color32::from_white_alpha(15));

        let tab_defs = [
            (Tab::Media, "Music"),
            (Tab::Timer, "Timer"),
            (Tab::System, "System"),
            (Tab::Shelf, "Shelf"),
        ];
        let tab_w = (seg_rect.width() - 4.0) / 4.0;
        for (idx, (tab, label)) in tab_defs.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(seg_rect.left() + 2.0 + idx as f32 * tab_w, seg_rect.top() + 2.0),
                vec2(tab_w, 20.0),
            );
            let resp = child_ui.interact(r, egui::Id::new(("tab", idx)), Sense::click());
            let active = self.active_tab == *tab;
            if active {
                child_ui.painter().rect_filled(r, CornerRadius::same(10), Color32::from_white_alpha(40));
            } else if resp.hovered() {
                child_ui.painter().rect_filled(r, CornerRadius::same(10), Color32::from_white_alpha(16));
            }
            let text_label = if *tab == Tab::Shelf && !self.shelf_files.is_empty() {
                format!("{} {}", label, self.shelf_files.len())
            } else {
                (*label).to_string()
            };
            child_ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                text_label,
                FontId::proportional(11.0),
                if active { Color32::WHITE } else { Color32::from_white_alpha(140) },
            );
            if resp.clicked() {
                self.active_tab = *tab;
            }
        }

        // Right controls: Auto-Hide Eye toggle + Pin/Clock
        let pin_rect = Rect::from_min_size(
            pos2(top_rect.right() - 48.0, top_rect.top() + 2.0),
            vec2(48.0, 20.0),
        );
        let pin_resp = child_ui.interact(pin_rect, egui::Id::new("pin_btn"), Sense::click());
        if self.pinned {
            child_ui.painter().rect_filled(pin_rect, CornerRadius::same(10), Color32::from_white_alpha(48));
        } else if pin_resp.hovered() {
            child_ui.painter().rect_filled(pin_rect, CornerRadius::same(10), Color32::from_white_alpha(20));
        }
        let pin_txt = if self.pinned {
            "Pinned".to_string()
        } else {
            Local::now().format("%H:%M").to_string()
        };
        child_ui.painter().text(
            pin_rect.center(),
            Align2::CENTER_CENTER,
            pin_txt,
            FontId::proportional(10.5),
            if self.pinned { Color32::WHITE } else { Color32::from_white_alpha(135) },
        );
        if pin_resp.clicked() {
            self.pinned = !self.pinned;
        }

        let eye_rect = Rect::from_min_size(
            pos2(pin_rect.left() - 26.0, top_rect.top() + 2.0),
            vec2(22.0, 20.0),
        );
        let eye_resp = child_ui.interact(eye_rect, egui::Id::new("autohide_btn"), Sense::click());
        if self.auto_hide {
            child_ui.painter().rect_filled(
                eye_rect,
                CornerRadius::same(10),
                Color32::from_rgba_unmultiplied(10, 132, 255, 65),
            );
        } else if eye_resp.hovered() {
            child_ui.painter().rect_filled(eye_rect, CornerRadius::same(10), Color32::from_white_alpha(22));
        }
        icons::draw_eye_icon(
            child_ui.painter(),
            eye_rect.center(),
            12.0,
            self.auto_hide,
            if self.auto_hide {
                Color32::from_rgb(100, 210, 255)
            } else {
                Color32::from_white_alpha(145)
            },
        );
        if eye_resp.clicked() {
            self.auto_hide = !self.auto_hide;
            save_autohide(self.auto_hide);
        }

        // ===== Feature Body Area =====
        let body_rect = Rect::from_min_max(pos2(content_rect.left(), top_rect.bottom() + 8.0), content_rect.max);
        match self.active_tab {
            Tab::Media => self.draw_media_tab(&mut child_ui, body_rect, time_sec),
            Tab::Timer => self.draw_timer_tab(&mut child_ui, body_rect),
            Tab::System => self.draw_system_tab(&mut child_ui, body_rect),
            Tab::Shelf => self.draw_shelf_tab(&mut child_ui, body_rect),
        }
    }

    fn draw_media_tab(&mut self, ui: &mut egui::Ui, rect: Rect, time_sec: f64) {
        let painter = ui.painter();
        if !self.media.active {
            let icon_box = Rect::from_center_size(pos2(rect.center().x, rect.top() + 36.0), vec2(40.0, 40.0));
            painter.rect_filled(icon_box, CornerRadius::same(14), Color32::from_white_alpha(14));
            icons::draw_disc(painter, icon_box.center(), 10.0, Color32::from_white_alpha(110));
            painter.text(
                pos2(rect.center().x, rect.top() + 72.0),
                Align2::CENTER_CENTER,
                "Not Playing",
                FontId::proportional(13.0),
                Color32::from_white_alpha(220),
            );
            painter.text(
                pos2(rect.center().x, rect.top() + 92.0),
                Align2::CENTER_CENTER,
                "Putar lagu di Spotify, Apple Music, atau YouTube di browser",
                FontId::proportional(11.0),
                Color32::from_white_alpha(120),
            );
            return;
        }

        // Top row: Artwork (48x48) + Title/Artist + Waveform
        let art_rect = Rect::from_min_size(pos2(rect.left(), rect.top() + 2.0), vec2(48.0, 48.0));
        self.draw_artwork_box(painter, art_rect, 12);

        let text_x = art_rect.right() + 12.0;
        let title = truncate_str(&self.media.title, 34);
        let artist = truncate_str(
            if self.media.artist.is_empty() {
                &self.media.app_name
            } else {
                &self.media.artist
            },
            38,
        );
        painter.text(
            pos2(text_x, art_rect.top() + 15.0),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(13.5),
            Color32::WHITE,
        );
        painter.text(
            pos2(text_x, art_rect.top() + 34.0),
            Align2::LEFT_CENTER,
            artist,
            FontId::proportional(11.5),
            Color32::from_white_alpha(145),
        );

        let wave_rect = Rect::from_min_size(pos2(rect.right() - 32.0, art_rect.center().y - 10.0), vec2(30.0, 20.0));
        let wave_col = if self.media.app_name == "Spotify" {
            Color32::from_rgb(29, 185, 84)
        } else {
            Color32::from_rgb(250, 88, 106)
        };
        icons::draw_waveform(painter, wave_rect, time_sec, self.media.is_playing, false, wave_col);

        // Interactive Progress / Seek Slider (or clean in-app setup reminder when browser JS Apple Events is OFF)
        let prog_y = art_rect.bottom() + 17.0;
        if self.media.browser_js_disabled {
            let ax_ok = media::is_accessibility_trusted();
            let hint_rect = Rect::from_min_max(
                pos2(rect.left(), prog_y - 9.0),
                pos2(rect.right(), prog_y + 9.0),
            );
            let js_menu = if self.media.app_name == "Safari" {
                "Develop → Allow JS from Apple Events"
            } else {
                "View → Developer → Allow JS from Apple Events"
            };
            if ax_ok {
                painter.rect_filled(
                    hint_rect,
                    CornerRadius::same(9),
                    Color32::from_rgba_unmultiplied(255, 159, 10, 26),
                );
                painter.text(
                    hint_rect.center(),
                    Align2::CENTER_CENTER,
                    format!("Seek slider: centang {} di {}", js_menu, self.media.app_name),
                    FontId::proportional(9.0),
                    Color32::from_rgb(255, 190, 80),
                );
            } else {
                let hint_resp = ui.interact(hint_rect, egui::Id::new("ax_perm_btn"), Sense::click());
                ui.painter().rect_filled(
                    hint_rect,
                    CornerRadius::same(9),
                    if hint_resp.hovered() {
                        Color32::from_rgba_unmultiplied(10, 132, 255, 78)
                    } else {
                        Color32::from_rgba_unmultiplied(10, 132, 255, 48)
                    },
                );
                ui.painter().text(
                    hint_rect.center(),
                    Align2::CENTER_CENTER,
                    format!(
                        "Klik: Izin Media Keys  •  Seek: {} ({})",
                        if self.media.app_name == "Safari" { "Develop → Allow JS" } else { "View → Developer → Allow JS" },
                        self.media.app_name
                    ),
                    FontId::proportional(9.0),
                    Color32::from_rgb(130, 205, 255),
                );
                if hint_resp.clicked() {
                    media::request_accessibility_permission();
                }
            }
        } else {
            let prog = if self.media.duration_sec > 0.0 {
                (self.media.position_sec / self.media.duration_sec).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            let rem = (self.media.duration_sec - self.media.position_sec).max(0.0);
            painter.text(
                pos2(rect.left(), prog_y),
                Align2::LEFT_CENTER,
                format_mmss(self.media.position_sec),
                FontId::monospace(10.0),
                Color32::from_white_alpha(135),
            );
            painter.text(
                pos2(rect.right(), prog_y),
                Align2::RIGHT_CENTER,
                format!("-{}", format_mmss(rem)),
                FontId::monospace(10.0),
                Color32::from_white_alpha(135),
            );

            let bar_rect = Rect::from_min_max(
                pos2(rect.left() + 42.0, prog_y - 2.5),
                pos2(rect.right() - 46.0, prog_y + 2.5),
            );
            let seek_hit = bar_rect.expand2(vec2(4.0, 9.0));
            let seek_resp = ui.interact(seek_hit, egui::Id::new("media_seek"), Sense::click_and_drag());

            let active_seek = seek_resp.hovered() || seek_resp.dragged();
            self.is_seeking_media = seek_resp.dragged();

            if self.media.duration_sec > 0.0
                && (seek_resp.clicked() || seek_resp.dragged())
                && seek_resp.interact_pointer_pos().is_some()
            {
                let px = seek_resp.interact_pointer_pos().unwrap().x;
                let frac = ((px - bar_rect.left()) / bar_rect.width()).clamp(0.0, 1.0);
                let target_sec = (frac as f64) * self.media.duration_sec;
                self.media.position_sec = target_sec;

                let now = Instant::now();
                if seek_resp.clicked()
                    || seek_resp.drag_stopped()
                    || now.duration_since(self.last_seek_sent) >= Duration::from_millis(160)
                {
                    self.last_seek_sent = now;
                    std::thread::spawn(move || media::seek_media(target_sec));
                }
            } else if seek_resp.drag_stopped() && self.media.duration_sec > 0.0 {
                let target_sec = self.media.position_sec;
                self.last_seek_sent = Instant::now();
                std::thread::spawn(move || media::seek_media(target_sec));
            }

            let cur_prog = if self.media.duration_sec > 0.0 {
                (self.media.position_sec / self.media.duration_sec).clamp(0.0, 1.0) as f32
            } else {
                prog
            };
            let track_h = if active_seek { 6.0 } else { 4.5 };
            let draw_bar = Rect::from_center_size(bar_rect.center(), vec2(bar_rect.width(), track_h));
            ui.painter().rect_filled(draw_bar, CornerRadius::same(3), Color32::from_white_alpha(40));
            if cur_prog > 0.0 {
                ui.painter().rect_filled(
                    Rect::from_min_size(draw_bar.min, vec2(draw_bar.width() * cur_prog, track_h)),
                    CornerRadius::same(3),
                    Color32::WHITE,
                );
            }
            if active_seek && self.media.duration_sec > 0.0 {
                let knob_x = draw_bar.left() + draw_bar.width() * cur_prog;
                ui.painter().circle_filled(pos2(knob_x, draw_bar.center().y), 5.5, Color32::WHITE);
            }
        }

        // Playback Controls: Prev | Play/Pause | Next
        let ctrl_y = rect.bottom() - 19.0;
        let cx = rect.center().x;

        let prev_rect = Rect::from_center_size(pos2(cx - 56.0, ctrl_y), vec2(32.0, 32.0));
        let prev_r = ui.interact(prev_rect, egui::Id::new("media_prev"), Sense::click());
        if prev_r.hovered() {
            ui.painter().circle_filled(prev_rect.center(), 15.0, Color32::from_white_alpha(22));
        }
        icons::draw_skip_back(ui.painter(), prev_rect.center(), 15.0, Color32::from_white_alpha(225));
        if prev_r.clicked() {
            std::thread::spawn(|| media::control_media("prev"));
        }

        let play_rect = Rect::from_center_size(pos2(cx, ctrl_y), vec2(36.0, 36.0));
        let play_r = ui.interact(play_rect, egui::Id::new("media_play"), Sense::click());
        ui.painter().circle_filled(
            play_rect.center(),
            17.5,
            if play_r.hovered() { Color32::from_rgb(235, 235, 240) } else { Color32::WHITE },
        );
        if self.media.is_playing {
            icons::draw_pause(ui.painter(), play_rect.center(), 14.0, Color32::BLACK);
        } else {
            icons::draw_play(ui.painter(), play_rect.center(), 14.0, Color32::BLACK);
        }
        if play_r.clicked() {
            self.media.is_playing = !self.media.is_playing;
            std::thread::spawn(|| media::control_media("play_pause"));
        }

        let next_rect = Rect::from_center_size(pos2(cx + 56.0, ctrl_y), vec2(32.0, 32.0));
        let next_r = ui.interact(next_rect, egui::Id::new("media_next"), Sense::click());
        if next_r.hovered() {
            ui.painter().circle_filled(next_rect.center(), 15.0, Color32::from_white_alpha(22));
        }
        icons::draw_skip_forward(ui.painter(), next_rect.center(), 15.0, Color32::from_white_alpha(225));
        if next_r.clicked() {
            std::thread::spawn(|| media::control_media("next"));
        }
    }

    fn draw_timer_tab(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let amber = Color32::from_rgb(255, 159, 10);
        let green = Color32::from_rgb(48, 209, 88);
        let is_cd = self.timer_mode == TimerMode::Countdown;

        // Top row: Timer / Stopwatch toggle + Presets
        let sw_rect = Rect::from_min_size(rect.min, vec2(138.0, 22.0));
        ui.painter().rect_filled(sw_rect, CornerRadius::same(11), Color32::from_white_alpha(18));

        for (i, (m, txt)) in [(TimerMode::Countdown, "Timer"), (TimerMode::Stopwatch, "Stopwatch")].iter().enumerate() {
            let r = Rect::from_min_size(pos2(sw_rect.left() + 2.0 + i as f32 * 67.0, sw_rect.top() + 2.0), vec2(67.0, 18.0));
            let resp = ui.interact(r, egui::Id::new(("tmode", i)), Sense::click());
            let act = self.timer_mode == *m;
            if act {
                ui.painter().rect_filled(r, CornerRadius::same(9), amber);
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *txt,
                FontId::proportional(10.5),
                if act { Color32::BLACK } else { Color32::from_white_alpha(175) },
            );
            if resp.clicked() {
                self.timer_mode = *m;
            }
        }

        if is_cd {
            let presets = [1, 5, 10, 25];
            let mut px = rect.right();
            for mins in presets.iter().rev() {
                let pr = Rect::from_min_size(pos2(px - 34.0, rect.top() + 1.0), vec2(34.0, 20.0));
                let r = ui.interact(pr, egui::Id::new(("preset", mins)), Sense::click());
                ui.painter().rect_filled(
                    pr,
                    CornerRadius::same(10),
                    if r.hovered() { Color32::from_white_alpha(40) } else { Color32::from_white_alpha(20) },
                );
                ui.painter().text(
                    pr.center(),
                    Align2::CENTER_CENTER,
                    format!("{}m", mins),
                    FontId::proportional(10.0),
                    Color32::from_white_alpha(210),
                );
                if r.clicked() {
                    self.timer_running = false;
                    self.timer_total_sec = (*mins as f64) * 60.0;
                    self.timer_remaining_sec = self.timer_total_sec;
                }
                px -= 39.0;
            }
        }

        // Middle: Circular Start/Pause + Reset on left, big Apple Amber readout on right
        let mid_y = rect.top() + 68.0;
        let running = if is_cd { self.timer_running } else { self.stopwatch_running };

        let start_r = Rect::from_center_size(pos2(rect.left() + 24.0, mid_y), vec2(40.0, 40.0));
        let start_resp = ui.interact(start_r, egui::Id::new("timer_start"), Sense::click());
        let (btn_bg, btn_fg) = if running {
            (Color32::from_rgba_unmultiplied(255, 159, 10, 58), amber)
        } else {
            (Color32::from_rgba_unmultiplied(48, 209, 88, 58), green)
        };
        ui.painter().circle_filled(start_r.center(), 20.0, btn_bg);
        ui.painter().circle_stroke(start_r.center(), 20.0, Stroke::new(1.0_f32, btn_fg.linear_multiply(0.5)));
        if running {
            icons::draw_pause(ui.painter(), start_r.center(), 14.0, btn_fg);
        } else {
            icons::draw_play(ui.painter(), start_r.center(), 14.0, btn_fg);
        }
        if start_resp.clicked() {
            if is_cd {
                if self.timer_remaining_sec <= 0.0 {
                    self.timer_remaining_sec = self.timer_total_sec;
                }
                self.timer_running = !self.timer_running;
            } else {
                self.stopwatch_running = !self.stopwatch_running;
            }
        }

        let reset_r = Rect::from_center_size(pos2(rect.left() + 74.0, mid_y), vec2(40.0, 40.0));
        let reset_resp = ui.interact(reset_r, egui::Id::new("timer_reset"), Sense::click());
        ui.painter().circle_filled(
            reset_r.center(),
            20.0,
            if reset_resp.hovered() { Color32::from_white_alpha(40) } else { Color32::from_white_alpha(24) },
        );
        icons::draw_reset_icon(ui.painter(), reset_r.center(), 7.5, Color32::from_white_alpha(215));
        if reset_resp.clicked() {
            if is_cd {
                self.timer_running = false;
                self.timer_remaining_sec = self.timer_total_sec;
            } else {
                self.stopwatch_running = false;
                self.stopwatch_sec = 0.0;
            }
        }

        // Big readout
        ui.painter().text(
            pos2(rect.right(), mid_y - 20.0),
            Align2::RIGHT_CENTER,
            if is_cd { "COUNTDOWN" } else { "ELAPSED" },
            FontId::proportional(9.5),
            Color32::from_rgba_unmultiplied(255, 159, 10, 190),
        );
        let readout = if is_cd {
            format_mmss(self.timer_remaining_sec)
        } else {
            format_stopwatch(self.stopwatch_sec)
        };
        ui.painter().text(
            pos2(rect.right(), mid_y + 8.0),
            Align2::RIGHT_CENTER,
            readout,
            FontId::monospace(31.0),
            amber,
        );

        // Bottom thin progress bar
        let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 4.0), pos2(rect.right(), rect.bottom()));
        ui.painter().rect_filled(bar, CornerRadius::same(2), Color32::from_white_alpha(26));
        let frac = if is_cd && self.timer_total_sec > 0.0 {
            (self.timer_remaining_sec / self.timer_total_sec).clamp(0.0, 1.0) as f32
        } else if running {
            1.0
        } else {
            0.0
        };
        if frac > 0.0 {
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, vec2(bar.width() * frac, 4.0)),
                CornerRadius::same(2),
                amber,
            );
        }
    }

    fn draw_system_tab(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let card_h = 68.0;
        let gap = 8.0;
        let card_w = (rect.width() - gap * 2.0) / 3.0;
        let card_bg = Color32::from_white_alpha(15);
        let card_border = Stroke::new(0.8_f32, Color32::from_white_alpha(18));

        // 1. Battery card
        let c1 = Rect::from_min_size(rect.min, vec2(card_w, card_h));
        ui.painter().rect_filled(c1, CornerRadius::same(14), card_bg);
        ui.painter().rect_stroke(c1, CornerRadius::same(14), card_border, StrokeKind::Inside);
        ui.painter().text(pos2(c1.left() + 10.0, c1.top() + 14.0), Align2::LEFT_CENTER, "Battery", FontId::proportional(10.0), Color32::from_white_alpha(135));
        let bat_col = if self.stats.is_charging {
            Color32::from_rgb(48, 209, 88)
        } else if self.stats.battery_percent.is_some_and(|p| p <= 20) {
            Color32::from_rgb(255, 69, 58)
        } else {
            Color32::WHITE
        };
        if self.stats.is_charging {
            icons::draw_bolt(ui.painter(), pos2(c1.right() - 14.0, c1.top() + 14.0), 10.0, bat_col);
        }
        let bat_val = self.stats.battery_percent.map(|p| format!("{}%", p)).unwrap_or_else(|| "AC".into());
        ui.painter().text(pos2(c1.left() + 10.0, c1.top() + 38.0), Align2::LEFT_CENTER, bat_val, FontId::proportional(18.0), bat_col);
        let bat_sub = if self.stats.is_charging {
            "Charging"
        } else if self.stats.on_ac_power {
            "Power Adapter"
        } else {
            "On Battery"
        };
        ui.painter().text(pos2(c1.left() + 10.0, c1.top() + 56.0), Align2::LEFT_CENTER, bat_sub, FontId::proportional(9.5), Color32::from_white_alpha(120));

        // 2. CPU card
        let c2 = Rect::from_min_size(pos2(c1.right() + gap, rect.top()), vec2(card_w, card_h));
        ui.painter().rect_filled(c2, CornerRadius::same(14), card_bg);
        ui.painter().rect_stroke(c2, CornerRadius::same(14), card_border, StrokeKind::Inside);
        let cyan = Color32::from_rgb(100, 210, 255);
        ui.painter().text(pos2(c2.left() + 10.0, c2.top() + 14.0), Align2::LEFT_CENTER, "CPU", FontId::proportional(10.0), Color32::from_white_alpha(135));
        ui.painter().text(pos2(c2.left() + 10.0, c2.top() + 38.0), Align2::LEFT_CENTER, format!("{}%", self.stats.cpu_percent.round() as u32), FontId::proportional(18.0), Color32::WHITE);
        let cpu_bar = Rect::from_min_size(pos2(c2.left() + 10.0, c2.top() + 54.0), vec2(card_w - 20.0, 4.0));
        ui.painter().rect_filled(cpu_bar, CornerRadius::same(2), Color32::from_white_alpha(26));
        ui.painter().rect_filled(
            Rect::from_min_size(cpu_bar.min, vec2(cpu_bar.width() * (self.stats.cpu_percent / 100.0).clamp(0.0, 1.0), 4.0)),
            CornerRadius::same(2),
            cyan,
        );

        // 3. RAM card
        let c3 = Rect::from_min_size(pos2(c2.right() + gap, rect.top()), vec2(card_w, card_h));
        ui.painter().rect_filled(c3, CornerRadius::same(14), card_bg);
        ui.painter().rect_stroke(c3, CornerRadius::same(14), card_border, StrokeKind::Inside);
        ui.painter().text(pos2(c3.left() + 10.0, c3.top() + 14.0), Align2::LEFT_CENTER, "Memory", FontId::proportional(10.0), Color32::from_white_alpha(135));
        ui.painter().text(pos2(c3.left() + 10.0, c3.top() + 38.0), Align2::LEFT_CENTER, format!("{}%", self.stats.ram_percent.round() as u32), FontId::proportional(18.0), Color32::WHITE);
        ui.painter().text(
            pos2(c3.left() + 10.0, c3.top() + 56.0),
            Align2::LEFT_CENTER,
            format!("{:.1}/{:.0} GB", self.stats.ram_used_gb, self.stats.ram_total_gb),
            FontId::proportional(9.5),
            Color32::from_white_alpha(120),
        );

        // Interactive Apple-style Volume Slider Pill
        let vol_box = Rect::from_min_max(pos2(rect.left(), c1.bottom() + 10.0), pos2(rect.right(), rect.bottom()));
        ui.painter().rect_filled(vol_box, CornerRadius::same(14), card_bg);
        ui.painter().rect_stroke(vol_box, CornerRadius::same(14), card_border, StrokeKind::Inside);

        let cy = vol_box.center().y;
        icons::draw_speaker(
            ui.painter(),
            pos2(vol_box.left() + 17.0, cy),
            13.0,
            self.stats.is_muted || self.stats.volume_percent == 0,
            Color32::from_white_alpha(225),
        );

        let track = Rect::from_min_max(pos2(vol_box.left() + 34.0, cy - 3.0), pos2(vol_box.right() - 42.0, cy + 3.0));
        let hit = track.expand2(vec2(4.0, 10.0));
        let resp = ui.interact(hit, egui::Id::new("vol_slider"), Sense::click_and_drag());
        if (resp.clicked() || resp.dragged()) && resp.interact_pointer_pos().is_some() {
            let px = resp.interact_pointer_pos().unwrap().x;
            let frac = ((px - track.left()) / track.width()).clamp(0.0, 1.0);
            let new_vol = (frac * 100.0).round() as u8;
            if new_vol != self.stats.volume_percent {
                self.stats.volume_percent = new_vol;
                self.stats.is_muted = new_vol == 0;
                self.ignore_next_vol_hud = true;
                std::thread::spawn(move || system::set_volume(new_vol));
            }
        }

        let frac = self.stats.volume_percent as f32 / 100.0;
        ui.painter().rect_filled(track, CornerRadius::same(3), Color32::from_white_alpha(40));
        ui.painter().rect_filled(
            Rect::from_min_size(track.min, vec2(track.width() * frac, 6.0)),
            CornerRadius::same(3),
            Color32::WHITE,
        );
        let knob_x = track.left() + track.width() * frac;
        ui.painter().circle_filled(pos2(knob_x, cy), 6.5, Color32::WHITE);

        ui.painter().text(
            pos2(vol_box.right() - 10.0, cy),
            Align2::RIGHT_CENTER,
            format!("{}%", self.stats.volume_percent),
            FontId::proportional(11.0),
            Color32::from_white_alpha(200),
        );
    }

    fn draw_shelf_tab(&mut self, ui: &mut egui::Ui, rect: Rect) {
        if self.is_dragging_files {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(16),
                Color32::from_rgba_unmultiplied(10, 132, 255, 40),
            );
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(16),
                Stroke::new(1.5_f32, Color32::from_rgb(10, 132, 255)),
                StrokeKind::Inside,
            );
            ui.painter().text(
                pos2(rect.center().x, rect.center().y - 8.0),
                Align2::CENTER_CENTER,
                "Lepas file di sini",
                FontId::proportional(13.0),
                Color32::WHITE,
            );
            ui.painter().text(
                pos2(rect.center().x, rect.center().y + 11.0),
                Align2::CENTER_CENTER,
                "Simpan sementara di Dynamic Island Shelf",
                FontId::proportional(10.5),
                Color32::from_white_alpha(165),
            );
            return;
        }

        if self.shelf_files.is_empty() {
            ui.painter().rect_filled(rect, CornerRadius::same(16), Color32::from_white_alpha(8));
            ui.painter().rect_stroke(rect, CornerRadius::same(16), Stroke::new(1.0_f32, Color32::from_white_alpha(30)), StrokeKind::Inside);
            ui.painter().text(
                pos2(rect.center().x, rect.center().y - 9.0),
                Align2::CENTER_CENTER,
                "AirDrop-Style File Shelf",
                FontId::proportional(12.5),
                Color32::from_white_alpha(215),
            );
            ui.painter().text(
                pos2(rect.center().x, rect.center().y + 10.0),
                Align2::CENTER_CENTER,
                "Tarik & lepas file dari Finder / Explorer ke Dynamic Island",
                FontId::proportional(10.5),
                Color32::from_white_alpha(120),
            );
            return;
        }

        // Header
        ui.painter().text(
            pos2(rect.left() + 2.0, rect.top() + 8.0),
            Align2::LEFT_CENTER,
            format!("{} item di Shelf", self.shelf_files.len()),
            FontId::proportional(10.5),
            Color32::from_white_alpha(135),
        );
        let clear_r = Rect::from_min_size(pos2(rect.right() - 62.0, rect.top()), vec2(62.0, 16.0));
        let clear_resp = ui.interact(clear_r, egui::Id::new("clear_shelf"), Sense::click());
        ui.painter().text(
            clear_r.center(),
            Align2::CENTER_CENTER,
            "Bersihkan",
            FontId::proportional(10.5),
            if clear_resp.hovered() {
                Color32::from_rgb(255, 69, 58)
            } else {
                Color32::from_white_alpha(130)
            },
        );
        if clear_resp.clicked() {
            self.shelf_files.clear();
            return;
        }

        // File list (scrollable)
        let list_rect = Rect::from_min_max(pos2(rect.left(), rect.top() + 22.0), rect.max);
        let mut remove_path: Option<String> = None;

        let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
        egui::ScrollArea::vertical()
            .id_salt("shelf_scroll")
            .max_height(list_rect.height())
            .show(&mut list_ui, |ui| {
                for (i, f) in self.shelf_files.iter().enumerate() {
                    let (row_rect, _) = ui.allocate_exact_size(vec2(list_rect.width() - 4.0, 32.0), Sense::hover());
                    ui.painter().rect_filled(row_rect, CornerRadius::same(10), Color32::from_white_alpha(16));

                    // Colored badge dot
                    let badge_col = if f.is_dir {
                        Color32::from_rgb(100, 210, 255)
                    } else if ["png", "jpg", "jpeg", "webp", "svg"].contains(&f.extension.as_str()) {
                        Color32::from_rgb(255, 159, 10)
                    } else if ["rs", "ts", "tsx", "js", "py", "json"].contains(&f.extension.as_str()) {
                        Color32::from_rgb(48, 209, 88)
                    } else {
                        Color32::from_rgb(191, 90, 242)
                    };
                    let badge = Rect::from_min_size(pos2(row_rect.left() + 6.0, row_rect.top() + 6.0), vec2(20.0, 20.0));
                    ui.painter().rect_filled(badge, CornerRadius::same(6), badge_col.linear_multiply(0.35));
                    let ext_lbl = if f.is_dir {
                        "DIR".to_string()
                    } else if f.extension.is_empty() {
                        "FILE".to_string()
                    } else {
                        f.extension.chars().take(3).collect::<String>().to_uppercase()
                    };
                    ui.painter().text(badge.center(), Align2::CENTER_CENTER, ext_lbl, FontId::proportional(7.5), badge_col);

                    // Filename + Size
                    ui.painter().text(
                        pos2(badge.right() + 8.0, row_rect.top() + 11.0),
                        Align2::LEFT_CENTER,
                        truncate_str(&f.name, 26),
                        FontId::proportional(11.5),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        pos2(badge.right() + 8.0, row_rect.top() + 23.0),
                        Align2::LEFT_CENTER,
                        &f.size_label,
                        FontId::proportional(9.5),
                        Color32::from_white_alpha(125),
                    );

                    // Action pills: Open | Reveal | X
                    let x_r = Rect::from_min_size(pos2(row_rect.right() - 22.0, row_rect.top() + 6.0), vec2(18.0, 20.0));
                    let x_resp = ui.interact(x_r, egui::Id::new(("sf_x", i)), Sense::click());
                    ui.painter().text(x_r.center(), Align2::CENTER_CENTER, "×", FontId::proportional(13.0), if x_resp.hovered() { Color32::from_rgb(255, 69, 58) } else { Color32::from_white_alpha(150) });
                    if x_resp.clicked() {
                        remove_path = Some(f.path.clone());
                    }

                    let rev_r = Rect::from_min_size(pos2(x_r.left() - 36.0, row_rect.top() + 6.0), vec2(34.0, 20.0));
                    let rev_resp = ui.interact(rev_r, egui::Id::new(("sf_rev", i)), Sense::click());
                    ui.painter().rect_filled(rev_r, CornerRadius::same(6), if rev_resp.hovered() { Color32::from_white_alpha(32) } else { Color32::from_white_alpha(14) });
                    ui.painter().text(rev_r.center(), Align2::CENTER_CENTER, "Show", FontId::proportional(9.5), Color32::from_white_alpha(210));
                    if rev_resp.clicked() {
                        shelf::reveal_in_folder(&f.path);
                    }

                    let open_r = Rect::from_min_size(pos2(rev_r.left() - 36.0, row_rect.top() + 6.0), vec2(32.0, 20.0));
                    let open_resp = ui.interact(open_r, egui::Id::new(("sf_open", i)), Sense::click());
                    ui.painter().rect_filled(open_r, CornerRadius::same(6), if open_resp.hovered() { Color32::from_white_alpha(32) } else { Color32::from_white_alpha(14) });
                    ui.painter().text(open_r.center(), Align2::CENTER_CENTER, "Open", FontId::proportional(9.5), Color32::WHITE);
                    if open_resp.clicked() {
                        shelf::open_file(&f.path);
                    }

                    ui.add_space(4.0);
                }
            });

        if let Some(p) = remove_path {
            self.shelf_files.retain(|f| f.path != p);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustIsland")
            .with_inner_size(Vec2::new(230.0, 54.0))
            .with_transparent(true)
            .with_decorations(false)
            .with_always_on_top()
            .with_resizable(false)
            .with_taskbar(false),
        ..Default::default()
    };

    eframe::run_native(
        "RustIsland",
        options,
        Box::new(|cc| Ok(Box::new(RustIslandApp::new(cc)))),
    )
}
