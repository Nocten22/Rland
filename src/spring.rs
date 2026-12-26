use std::fs;
use std::path::PathBuf;

/// Damped second-order spring matching Apple iOS Dynamic Island physics.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advances the spring by `dt` seconds. Returns `true` if still moving.
    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.001, 0.033);
        let disp = self.value - self.target;
        let force = -self.stiffness * disp - self.damping * self.velocity;
        self.velocity += force * dt;
        self.value += self.velocity * dt;

        if disp.abs() < 0.25 && self.velocity.abs() < 0.5 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

fn config_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".config").join("rust-island").join("autohide"))
}

pub fn load_autohide() -> bool {
    config_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| s.trim() == "true")
        .unwrap_or(false)
}

pub fn save_autohide(enabled: bool) {
    if let Some(p) = config_path() {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(p, if enabled { "true" } else { "false" });
    }
}

/// Loads native Apple SF Pro (macOS) or Segoe UI (Windows) so typography matches the real Dynamic Island.
pub fn configure_apple_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    #[cfg(target_os = "macos")]
    let candidates = [
        "/System/Library/Fonts/SFNSRounded.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/System/Library/Fonts/SFNS.ttf",
    ];
    #[cfg(target_os = "windows")]
    let candidates = [
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let candidates: [&str; 0] = [];

    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts.font_data.insert(
                "system_sans".to_owned(),
                egui::FontData::from_owned(bytes).into(),
            );
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.insert(0, "system_sans".to_owned());
            }
            break;
        }
    }

    #[cfg(target_os = "macos")]
    if let Ok(bytes) = fs::read("/System/Library/Fonts/SFNSMono.ttf") {
        fonts.font_data.insert(
            "system_mono".to_owned(),
            egui::FontData::from_owned(bytes).into(),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.insert(0, "system_mono".to_owned());
        }
    }

    ctx.set_fonts(fonts);
}
