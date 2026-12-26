use image::imageops::FilterType;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MediaState {
    pub active: bool,
    pub app_name: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub playback_known: bool,
    pub browser_js_disabled: bool,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub artwork_url: Option<String>,
}

/// Fetches & downscales artwork to 96x96 RGBA (~36 KB RAM!) using OS-native curl (zero TLS crate bloat).
pub fn fetch_artwork_rgba(url: &str) -> Option<([usize; 2], Vec<u8>)> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args(["-sL", "--max-time", "4", url]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    let out = cmd.output().ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }

    let img = image::load_from_memory(&out.stdout).ok()?;
    // Center square crop + resize to 96x96 for razor-sharp Retina album art with tiny RAM footprint
    let (w, h) = (img.width(), img.height());
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    let cropped = img.crop_imm(x, y, side, side);
    let resized = cropped.resize_exact(96, 96, FilterType::Triangle).to_rgba8();
    Some(([96, 96], resized.into_raw()))
}

#[cfg(target_os = "macos")]
fn running_process_names() -> String {
    use std::process::Command;
    Command::new("ps")
        .args(["-A", "-o", "comm="])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn is_app_running(procs: &str, binary_suffix: &str) -> bool {
    procs.lines().any(|line| line.trim().ends_with(binary_suffix))
}

#[cfg(target_os = "macos")]
fn extract_youtube_video_id(url: &str) -> Option<String> {
    for marker in ["v=", "/shorts/", "youtu.be/"] {
        if let Some(idx) = url.find(marker) {
            let rest = &url[idx + marker.len()..];
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if id.len() >= 8 {
                return Some(id);
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn clean_browser_title(raw_title: &str, url: &str, browser_name: &str) -> (String, String, String) {
    let mut cleaned = raw_title.trim().to_string();
    if cleaned.starts_with('(') {
        if let Some(close_idx) = cleaned.find(") ") {
            let inside = &cleaned[1..close_idx];
            if inside.chars().all(|c| c.is_ascii_digit() || c == '+') {
                cleaned = cleaned[close_idx + 2..].trim().to_string();
            }
        }
    }

    let source_site = if url.contains("music.youtube.com") {
        "YouTube Music"
    } else if url.contains("youtube.com") || url.contains("youtu.be") {
        "YouTube"
    } else if url.contains("open.spotify.com") {
        "Spotify Web"
    } else if url.contains("music.apple.com") {
        "Apple Music Web"
    } else if url.contains("soundcloud.com") {
        "SoundCloud"
    } else if url.contains("twitch.tv") {
        "Twitch"
    } else if url.contains("netflix.com") {
        "Netflix"
    } else {
        "Browser"
    };

    for suffix in [
        " - YouTube Music",
        " - YouTube",
        " | Spotify",
        " • Spotify",
        " - SoundCloud",
        " - Twitch",
        " - Netflix",
    ] {
        if let Some(stripped) = cleaned.strip_suffix(suffix) {
            cleaned = stripped.trim().to_string();
            break;
        }
    }

    if let Some((left, right)) = cleaned.split_once(" - ") {
        let l = left.trim();
        let r = right.trim();
        if !l.is_empty() && !r.is_empty() && l.len() <= 45 {
            return (
                r.to_string(),
                format!("{} • {}", l, source_site),
                browser_name.to_string(),
            );
        }
    }

    (
        cleaned,
        format!("{} • {}", source_site, browser_name),
        source_site.to_string(),
    )
}

#[cfg(target_os = "macos")]
fn query_spotify() -> Option<MediaState> {
    use std::process::Command;

    let script = r#"
        set sep to character id 31
        tell application "Spotify"
            set pState to player state as string
            if pState is "playing" or pState is "paused" then
                set tName to name of current track
                set tArtist to artist of current track
                set tAlbum to album of current track
                set tPos to player position
                set tDur to (duration of current track) / 1000
                set tArt to ""
                try
                    set tArt to artwork url of current track
                end try
                return "Spotify" & sep & pState & sep & tName & sep & tArtist & sep & tAlbum & sep & tPos & sep & tDur & sep & tArt
            end if
        end tell
        return ""
    "#;

    let output = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let parts: Vec<&str> = text.split('\x1f').collect();
    if parts.len() >= 8 {
        let artwork = parts[7].trim();
        return Some(MediaState {
            active: true,
            app_name: "Spotify".to_string(),
            is_playing: parts[1] == "playing",
            playback_known: true,
            browser_js_disabled: false,
            title: parts[2].to_string(),
            artist: parts[3].to_string(),
            album: parts[4].to_string(),
            position_sec: parts[5].replace(',', ".").parse().unwrap_or(0.0),
            duration_sec: parts[6].replace(',', ".").parse().unwrap_or(0.0),
            artwork_url: if artwork.is_empty() {
                None
            } else {
                Some(artwork.to_string())
            },
        });
    }
    None
}

#[cfg(target_os = "macos")]
fn query_apple_music() -> Option<MediaState> {
    use std::process::Command;

    let script = r#"
        set sep to character id 31
        tell application "Music"
            set pState to player state as string
            if pState is "playing" or pState is "paused" then
                set tName to name of current track
                set tArtist to artist of current track
                set tAlbum to album of current track
                set tPos to player position
                set tDur to duration of current track
                return "Apple Music" & sep & pState & sep & tName & sep & tArtist & sep & tAlbum & sep & tPos & sep & tDur & sep & ""
            end if
        end tell
        return ""
    "#;

    let output = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let parts: Vec<&str> = text.split('\x1f').collect();
    if parts.len() >= 8 {
        return Some(MediaState {
            active: true,
            app_name: "Apple Music".to_string(),
            is_playing: parts[1] == "playing",
            playback_known: true,
            browser_js_disabled: false,
            title: parts[2].to_string(),
            artist: parts[3].to_string(),
            album: parts[4].to_string(),
            position_sec: parts[5].replace(',', ".").parse().unwrap_or(0.0),
            duration_sec: parts[6].replace(',', ".").parse().unwrap_or(0.0),
            artwork_url: None,
        });
    }
    None
}

#[cfg(target_os = "macos")]
fn query_chromium_browser(app_name: &str, short_name: &str) -> Option<MediaState> {
    use std::process::Command;

    let script = format!(
        r#"
        set sep to character id 31
        tell application "{app}"
            repeat with w in windows
                try
                    set t to active tab of w
                    set u to URL of t
                    if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                        set tTitle to title of t
                        set jsState to "unknown" & sep & "0" & sep & "0"
                        try
                            set jsState to execute t javascript "(function(){{var m=document.querySelector('video,audio');if(!m)return 'unknown\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);}})()"
                        on error errMsg
                            if errMsg contains "JavaScript" then
                                set jsState to "js_disabled" & sep & "0" & sep & "0"
                            end if
                        end try
                        return tTitle & sep & u & sep & jsState
                    end if
                end try
            end repeat
            repeat with w in windows
                repeat with t in tabs of w
                    try
                        set u to URL of t
                        if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                            set tTitle to title of t
                            set jsState to "unknown" & sep & "0" & sep & "0"
                            try
                                set jsState to execute t javascript "(function(){{var m=document.querySelector('video,audio');if(!m)return 'unknown\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);}})()"
                            on error errMsg
                                if errMsg contains "JavaScript" then
                                    set jsState to "js_disabled" & sep & "0" & sep & "0"
                                end if
                            end try
                            return tTitle & sep & u & sep & jsState
                        end if
                    end try
                end repeat
            end repeat
        end tell
        return ""
        "#,
        app = app_name
    );

    let output = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    if !output.status.success() {
        return None;
    }

    parse_browser_output(&String::from_utf8_lossy(&output.stdout), short_name)
}

#[cfg(target_os = "macos")]
fn query_safari() -> Option<MediaState> {
    use std::process::Command;

    let script = r#"
        set sep to character id 31
        tell application "Safari"
            repeat with w in windows
                try
                    set t to current tab of w
                    set u to URL of t
                    if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                        set tTitle to name of t
                        set jsState to "unknown" & sep & "0" & sep & "0"
                        try
                            set jsState to do JavaScript "(function(){var m=document.querySelector('video,audio');if(!m)return 'unknown\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);})()" in t
                        on error errMsg
                            if errMsg contains "JavaScript" then
                                set jsState to "js_disabled" & sep & "0" & sep & "0"
                            end if
                        end try
                        return tTitle & sep & u & sep & jsState
                    end if
                end try
            end repeat
            repeat with w in windows
                repeat with t in tabs of w
                    try
                        set u to URL of t
                        if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                            set tTitle to name of t
                            set jsState to "unknown" & sep & "0" & sep & "0"
                            try
                                set jsState to do JavaScript "(function(){var m=document.querySelector('video,audio');if(!m)return 'unknown\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);})()" in t
                            on error errMsg
                                if errMsg contains "JavaScript" then
                                    set jsState to "js_disabled" & sep & "0" & sep & "0"
                                end if
                            end try
                            return tTitle & sep & u & sep & jsState
                        end if
                    end try
                end repeat
            end repeat
        end tell
        return ""
    "#;

    let output = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    if !output.status.success() {
        return None;
    }

    parse_browser_output(&String::from_utf8_lossy(&output.stdout), "Safari")
}

#[cfg(target_os = "macos")]
fn parse_browser_output(raw: &str, short_browser: &str) -> Option<MediaState> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    let parts: Vec<&str> = text.split('\x1f').collect();
    if parts.len() >= 2 {
        let raw_title = parts[0].trim();
        let url = parts[1].trim();
        let raw_state = parts.get(2).map(|s| s.trim()).unwrap_or("unknown");
        let browser_js_disabled = raw_state == "js_disabled";
        let playback_known = raw_state == "playing" || raw_state == "paused";
        let is_playing = raw_state != "paused";
        let position_sec = parts
            .get(3)
            .and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
            .unwrap_or(0.0);
        let duration_sec = parts
            .get(4)
            .and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
            .unwrap_or(0.0);

        let (title, artist, album) = clean_browser_title(raw_title, url, short_browser);
        let artwork_url = extract_youtube_video_id(url)
            .map(|id| format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id));

        return Some(MediaState {
            active: true,
            app_name: short_browser.to_string(),
            title,
            artist,
            album,
            is_playing,
            playback_known,
            browser_js_disabled,
            position_sec,
            duration_sec,
            artwork_url,
        });
    }
    None
}

#[cfg(target_os = "macos")]
pub fn get_now_playing() -> MediaState {
    let procs = running_process_names();
    let mut paused_native: Option<MediaState> = None;

    if is_app_running(&procs, "/Spotify") {
        if let Some(m) = query_spotify() {
            if m.is_playing {
                return m;
            }
            paused_native = Some(m);
        }
    }

    if is_app_running(&procs, "/Music") {
        if let Some(m) = query_apple_music() {
            if m.is_playing {
                return m;
            }
            if paused_native.is_none() {
                paused_native = Some(m);
            }
        }
    }

    for (suffix, app_name, short_name) in [
        ("/Brave Browser", "Brave Browser", "Brave"),
        ("/Google Chrome", "Google Chrome", "Chrome"),
        ("/Arc", "Arc", "Arc"),
        ("/Microsoft Edge", "Microsoft Edge", "Edge"),
    ] {
        if is_app_running(&procs, suffix) {
            if let Some(m) = query_chromium_browser(app_name, short_name) {
                return m;
            }
        }
    }

    if is_app_running(&procs, "/Safari") {
        if let Some(m) = query_safari() {
            return m;
        }
    }

    paused_native.unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn control_chromium_browser(app_name: &str, js_cmd: &str) -> bool {
    use std::process::Command;

    let script = format!(
        r#"
        tell application "{app}"
            -- 1. Check active tab of each window first (matching query_chromium_browser priority)
            repeat with w in windows
                try
                    set t to active tab of w
                    set u to URL of t
                    if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                        execute t javascript "{js}"
                        return "ok"
                    end if
                end try
            end repeat
            -- 2. Scan background tabs
            repeat with w in windows
                repeat with t in tabs of w
                    try
                        set u to URL of t
                        if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                            execute t javascript "{js}"
                            return "ok"
                        end if
                    end try
                end repeat
            end repeat
        end tell
        return ""
        "#,
        app = app_name,
        js = js_cmd.replace('"', "\\\"")
    );

    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "ok")
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn control_safari_browser(js_cmd: &str) -> bool {
    use std::process::Command;

    let script = format!(
        r#"
        tell application "Safari"
            repeat with w in windows
                try
                    set t to current tab of w
                    set u to URL of t
                    if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                        do JavaScript "{js}" in t
                        return "ok"
                    end if
                end try
            end repeat
            repeat with w in windows
                repeat with t in tabs of w
                    try
                        set u to URL of t
                        if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                            do JavaScript "{js}" in t
                            return "ok"
                        end if
                    end try
                end repeat
            end repeat
        end tell
        return ""
        "#,
        js = js_cmd.replace('"', "\\\"")
    );

    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "ok")
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const std::ffi::c_void) -> bool;
    static kAXTrustedCheckOptionPrompt: *const std::ffi::c_void;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFBooleanTrue: *const std::ffi::c_void;
    static kCFTypeDictionaryKeyCallBacks: std::ffi::c_void;
    static kCFTypeDictionaryValueCallBacks: std::ffi::c_void;
    fn CFDictionaryCreate(
        allocator: *const std::ffi::c_void,
        keys: *const *const std::ffi::c_void,
        values: *const *const std::ffi::c_void,
        num_values: isize,
        key_callbacks: *const std::ffi::c_void,
        value_callbacks: *const std::ffi::c_void,
    ) -> *const std::ffi::c_void;
    fn CFRelease(cf: *const std::ffi::c_void);
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventPost(tap: u32, event: *const std::ffi::c_void);
}

#[cfg(target_os = "macos")]
pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
pub fn is_accessibility_trusted() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn request_accessibility_permission() -> bool {
    use std::ffi::c_void;
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let vals = [kCFBooleanTrue];
        let dict = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            vals.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks as *const c_void,
            &kCFTypeDictionaryValueCallBacks as *const c_void,
        );
        let trusted = AXIsProcessTrustedWithOptions(dict);
        if !dict.is_null() {
            CFRelease(dict);
        }
        trusted
    }
}

#[cfg(not(target_os = "macos"))]
pub fn request_accessibility_permission() -> bool {
    true
}

/// Posts a native macOS hardware Media Key event (Play/Pause, Next, Previous) via NSEvent + CGEventPost.
/// Requires standard macOS Accessibility permission (AXIsProcessTrusted) and works across ALL browsers & media apps.
#[cfg(target_os = "macos")]
fn post_macos_media_key(action: &str) -> bool {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_core_foundation::CGPoint;
    use std::ffi::c_void;

    if !is_accessibility_trusted() {
        return false;
    }

    // NX_KEYTYPE_PLAY = 16, NX_KEYTYPE_NEXT = 17, NX_KEYTYPE_PREVIOUS = 18
    let key: i32 = match action {
        "play_pause" => 16,
        "next" => 17,
        "prev" => 18,
        _ => return false,
    };

    unsafe {
        let Some(cls) = AnyClass::get(c"NSEvent") else {
            return false;
        };

        let mut posted = false;
        for down in [true, false] {
            let flags: usize = if down { 0x0a00 } else { 0x0b00 };
            let data1: isize = ((key << 16) | ((if down { 0x0a } else { 0x0b }) << 8)) as isize;
            let ev: *mut AnyObject = msg_send![
                cls,
                otherEventWithType: 14usize,
                location: CGPoint::new(0.0, 0.0),
                modifierFlags: flags,
                timestamp: 0.0f64,
                windowNumber: 0isize,
                context: std::ptr::null::<AnyObject>(),
                subtype: 8i16,
                data1: data1,
                data2: -1isize
            ];
            if !ev.is_null() {
                let cg_ev: *const c_void = msg_send![ev, CGEvent];
                if !cg_ev.is_null() {
                    // 0 = kCGHIDEventTap
                    CGEventPost(0, cg_ev);
                    posted = true;
                }
            }
        }
        posted
    }
}

#[cfg(target_os = "macos")]
pub fn control_media(action: &str) {
    use std::process::Command;

    let native_cmd = match action {
        "play_pause" => "playpause",
        "next" => "next track",
        "prev" => "previous track",
        _ => return,
    };

    let js_cmd = match action {
        "play_pause" => "(function(){var b=document.querySelector('ytmusic-player-bar #play-pause-button,[data-testid=\"control-button-playpause\"],.playControl');if(b&&b.offsetParent!==null){b.click();return;}var m=document.querySelector('video,audio');if(m){m.paused?m.play():m.pause();}})()",
        "next" => "(function(){var sels=['.ytp-next-button','ytmusic-player-bar .next-button','[data-testid=\"control-button-skip-forward\"]','.skipControl__next'];for(var i=0;i<sels.length;i++){var b=document.querySelector(sels[i]);if(b&&b.offsetParent!==null&&getComputedStyle(b).display!=='none'){b.click();return;}}})()",
        "prev" => "(function(){var m=document.querySelector('video,audio');if(m&&m.currentTime>4){m.currentTime=0;return;}var sels=['.ytp-prev-button','ytmusic-player-bar .previous-button','[data-testid=\"control-button-skip-back\"]','.skipControl__previous'];for(var i=0;i<sels.length;i++){var b=document.querySelector(sels[i]);if(b&&b.offsetParent!==null&&getComputedStyle(b).display!=='none'){b.click();return;}}if(history.length>1){history.back();}else if(m){m.currentTime=0;}})()",
        _ => "",
    };

    let procs = running_process_names();

    if is_app_running(&procs, "/Spotify") {
        if let Some(m) = query_spotify() {
            if m.is_playing {
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(format!("tell application \"Spotify\" to {}", native_cmd))
                    .output();
                return;
            }
        }
    }

    if is_app_running(&procs, "/Music") {
        if let Some(m) = query_apple_music() {
            if m.is_playing {
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(format!("tell application \"Music\" to {}", native_cmd))
                    .output();
                return;
            }
        }
    }

    // Try direct browser JS first (works seamlessly if user enabled JS from Apple Events)
    for (suffix, app_name) in [
        ("/Brave Browser", "Brave Browser"),
        ("/Google Chrome", "Google Chrome"),
        ("/Arc", "Arc"),
        ("/Microsoft Edge", "Microsoft Edge"),
    ] {
        if is_app_running(&procs, suffix) && control_chromium_browser(app_name, js_cmd) {
            return;
        }
    }

    if is_app_running(&procs, "/Safari") && control_safari_browser(js_cmd) {
        return;
    }

    // Fallback: native macOS Hardware Media Keys (works across ALL browsers including Brave/Chrome/Safari/Firefox!)
    if post_macos_media_key(action) {
        return;
    }

    // If neither browser JS nor Accessibility is enabled yet, prompt macOS Accessibility dialog
    if !is_accessibility_trusted() {
        request_accessibility_permission();
        return;
    }

    if is_app_running(&procs, "/Spotify") {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(format!("tell application \"Spotify\" to {}", native_cmd))
            .output();
    } else if is_app_running(&procs, "/Music") {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(format!("tell application \"Music\" to {}", native_cmd))
            .output();
    }
}

#[cfg(target_os = "macos")]
pub fn seek_media(position_sec: f64) {
    use std::process::Command;

    let pos = position_sec.max(0.0);
    let js_cmd = format!(
        "(function(){{var m=document.querySelector('video,audio');if(m&&isFinite(m.duration)){{m.currentTime={:.2};}}}})()",
        pos
    );

    let procs = running_process_names();

    if is_app_running(&procs, "/Spotify") {
        if let Some(m) = query_spotify() {
            if m.is_playing {
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(format!(
                        "tell application \"Spotify\" to set player position to {:.2}",
                        pos
                    ))
                    .output();
                return;
            }
        }
    }

    if is_app_running(&procs, "/Music") {
        if let Some(m) = query_apple_music() {
            if m.is_playing {
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(format!(
                        "tell application \"Music\" to set player position to {:.2}",
                        pos
                    ))
                    .output();
                return;
            }
        }
    }

    for (suffix, app_name) in [
        ("/Brave Browser", "Brave Browser"),
        ("/Google Chrome", "Google Chrome"),
        ("/Arc", "Arc"),
        ("/Microsoft Edge", "Microsoft Edge"),
    ] {
        if is_app_running(&procs, suffix) && control_chromium_browser(app_name, &js_cmd) {
            return;
        }
    }

    if is_app_running(&procs, "/Safari") && control_safari_browser(&js_cmd) {
        return;
    }

    if is_app_running(&procs, "/Spotify") {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(format!(
                "tell application \"Spotify\" to set player position to {:.2}",
                pos
            ))
            .output();
    } else if is_app_running(&procs, "/Music") {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(format!(
                "tell application \"Music\" to set player position to {:.2}",
                pos
            ))
            .output();
    }
}

#[cfg(target_os = "windows")]
pub fn get_now_playing() -> MediaState {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let ps_script = r#"
        Add-Type -AssemblyName System.Runtime.WindowsRuntime
        $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | ? { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
        Function Await($WinRtTask, $ResultType) {
            $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
            $netTask = $asTask.Invoke($null, @($WinRtTask))
            $netTask.Wait(-1) | Out-Null
            $netTask.Result
        }
        [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime] | Out-Null
        $mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
        $session = $mgr.GetCurrentSession()
        if ($null -ne $session) {
            $props = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
            $pb = $session.GetPlaybackInfo()
            $tl = $session.GetTimelineProperties()
            $status = if ($pb.PlaybackStatus -eq 4) { "playing" } else { "paused" }
            $app = $session.SourceAppUserModelId
            $s = [char]31
            Write-Output "$app$s$status$s$($props.Title)$s$($props.Artist)$s$($props.AlbumTitle)$s$($tl.Position.TotalSeconds)$s$($tl.EndTime.TotalSeconds)"
        }
    "#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                let parts: Vec<&str> = text.split('\x1f').collect();
                if parts.len() >= 7 {
                    return MediaState {
                        active: true,
                        app_name: parts[0].to_string(),
                        is_playing: parts[1] == "playing",
                        playback_known: true,
                        browser_js_disabled: false,
                        title: parts[2].to_string(),
                        artist: parts[3].to_string(),
                        album: parts[4].to_string(),
                        position_sec: parts[5].replace(',', ".").parse().unwrap_or(0.0),
                        duration_sec: parts[6].replace(',', ".").parse().unwrap_or(0.0),
                        artwork_url: None,
                    };
                }
            }
        }
    }
    MediaState::default()
}

#[cfg(target_os = "windows")]
pub fn control_media(action: &str) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let method = match action {
        "play_pause" => "TryTogglePlayPauseAsync",
        "next" => "TrySkipNextAsync",
        "prev" => "TrySkipPreviousAsync",
        _ => return,
    };

    let ps_script = format!(
        r#"
        Add-Type -AssemblyName System.Runtime.WindowsRuntime
        $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | ? {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
        Function Await($WinRtTask, $ResultType) {{
            $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
            $netTask = $asTask.Invoke($null, @($WinRtTask))
            $netTask.Wait(-1) | Out-Null
            $netTask.Result
        }}
        [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime] | Out-Null
        $mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
        $session = $mgr.GetCurrentSession()
        if ($null -ne $session) {{
            Await ($session.{method}()) ([bool]) | Out-Null
        }}
        "#
    );

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[cfg(target_os = "windows")]
pub fn seek_media(position_sec: f64) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let ticks = (position_sec.max(0.0) * 10_000_000.0) as i64;

    let ps_script = format!(
        r#"
        Add-Type -AssemblyName System.Runtime.WindowsRuntime
        $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | ? {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
        Function Await($WinRtTask, $ResultType) {{
            $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
            $netTask = $asTask.Invoke($null, @($WinRtTask))
            $netTask.Wait(-1) | Out-Null
            $netTask.Result
        }}
        [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime] | Out-Null
        $mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
        $session = $mgr.GetCurrentSession()
        if ($null -ne $session) {{
            Await ($session.TryChangePlaybackPositionAsync([int64]{ticks})) ([bool]) | Out-Null
        }}
        "#
    );

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn get_now_playing() -> MediaState {
    MediaState::default()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn control_media(_action: &str) {}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn seek_media(_position_sec: f64) {}
