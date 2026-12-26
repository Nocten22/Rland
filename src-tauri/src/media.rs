use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub active: bool,
    pub app_name: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub artwork_url: Option<String>,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            active: false,
            app_name: String::new(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            is_playing: false,
            position_sec: 0.0,
            duration_sec: 0.0,
            artwork_url: None,
        }
    }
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
    if let Some(idx) = url.find("v=") {
        let rest = &url[idx + 2..];
        let id: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if id.len() >= 8 {
            return Some(id);
        }
    }
    if let Some(idx) = url.find("/shorts/") {
        let rest = &url[idx + 8..];
        let id: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if id.len() >= 8 {
            return Some(id);
        }
    }
    if let Some(idx) = url.find("youtu.be/") {
        let rest = &url[idx + 9..];
        let id: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if id.len() >= 8 {
            return Some(id);
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn clean_browser_title(raw_title: &str, url: &str, browser_name: &str) -> (String, String, String) {
    // Strip leading unread counter like "(135) "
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

    // If title looks like "Artist - Track", split neatly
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

/// Queries a single Chromium-based macOS browser using a compile-time literal app name
/// (AppleScript requires literal app names to resolve Chromium `tabs`/`URL`/`execute` dictionary terms).
#[cfg(target_os = "macos")]
fn query_chromium_browser(app_name: &str, short_name: &str) -> Option<MediaState> {
    use std::process::Command;

    let script = format!(
        r#"
        set sep to character id 31
        tell application "{app}"
            -- 1. Check active tab of each window first
            repeat with w in windows
                try
                    set t to active tab of w
                    set u to URL of t
                    if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                        set tTitle to title of t
                        set jsState to "playing" & sep & "0" & sep & "0"
                        try
                            set jsState to execute t javascript "(function(){{var m=document.querySelector('video,audio');if(!m)return 'playing\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);}})()"
                        end try
                        return tTitle & sep & u & sep & jsState
                    end if
                end try
            end repeat
            -- 2. Scan background tabs across windows
            repeat with w in windows
                repeat with t in tabs of w
                    try
                        set u to URL of t
                        if u contains "youtube.com/watch" or u contains "youtube.com/shorts/" or u contains "music.youtube.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "soundcloud.com" or u contains "twitch.tv/" or u contains "netflix.com/watch" then
                            set tTitle to title of t
                            set jsState to "playing" & sep & "0" & sep & "0"
                            try
                                set jsState to execute t javascript "(function(){{var m=document.querySelector('video,audio');if(!m)return 'playing\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);}})()"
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
                        set jsState to "playing" & sep & "0" & sep & "0"
                        try
                            set jsState to do JavaScript "(function(){var m=document.querySelector('video,audio');if(!m)return 'playing\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);})()" in t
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
                            set jsState to "playing" & sep & "0" & sep & "0"
                            try
                                set jsState to do JavaScript "(function(){var m=document.querySelector('video,audio');if(!m)return 'playing\\x1f0\\x1f0';return (m.paused?'paused':'playing')+'\\x1f'+(m.currentTime||0)+'\\x1f'+(isFinite(m.duration)?m.duration:0);})()" in t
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
        let is_playing = parts.get(2).map(|s| s.trim() != "paused").unwrap_or(true);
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

    // 1. Check actively playing native Spotify / Apple Music first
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

    // 2. Check running browsers with literal AppleScript targets
    let chromium_browsers = [
        ("/Brave Browser", "Brave Browser", "Brave"),
        ("/Google Chrome", "Google Chrome", "Chrome"),
        ("/Arc", "Arc", "Arc"),
        ("/Microsoft Edge", "Microsoft Edge", "Edge"),
    ];

    for (suffix, app_name, short_name) in chromium_browsers {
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

    // 3. Fallback to paused native player
    paused_native.unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn control_chromium_browser(app_name: &str, js_cmd: &str) -> bool {
    use std::process::Command;

    let script = format!(
        r#"
        tell application "{app}"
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
pub fn control_media(action: &str) -> Result<(), String> {
    use std::process::Command;

    let native_cmd = match action {
        "play_pause" => "playpause",
        "next" => "next track",
        "prev" => "previous track",
        _ => return Err(format!("Unknown media action: {}", action)),
    };

    let js_cmd = match action {
        "play_pause" => "(function(){var m=document.querySelector('video,audio');if(m){m.paused?m.play():m.pause();}})()",
        "next" => "(function(){var b=document.querySelector('.ytp-next-button, .next-button, [data-testid=\"control-button-skip-forward\"]');if(b){b.click();}})()",
        "prev" => "(function(){var b=document.querySelector('.ytp-prev-button, .previous-button, [data-testid=\"control-button-skip-back\"]');if(b){b.click();}else{var m=document.querySelector('video,audio');if(m)m.currentTime=0;}})()",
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
                return Ok(());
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
                return Ok(());
            }
        }
    }

    for (suffix, app_name) in [
        ("/Brave Browser", "Brave Browser"),
        ("/Google Chrome", "Google Chrome"),
        ("/Arc", "Arc"),
        ("/Microsoft Edge", "Microsoft Edge"),
    ] {
        if is_app_running(&procs, suffix) && control_chromium_browser(app_name, js_cmd) {
            return Ok(());
        }
    }

    if is_app_running(&procs, "/Safari") {
        let script = format!(
            r#"
            tell application "Safari"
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
            "#,
            js = js_cmd.replace('"', "\\\"")
        );
        let _ = Command::new("osascript").arg("-e").arg(script).output();
        return Ok(());
    }

    // Fallback to paused Spotify / Apple Music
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

    Ok(())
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
pub fn control_media(action: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let method = match action {
        "play_pause" => "TryTogglePlayPauseAsync",
        "next" => "TrySkipNextAsync",
        "prev" => "TrySkipPreviousAsync",
        _ => return Err(format!("Unknown media action: {}", action)),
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

    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn get_now_playing() -> MediaState {
    MediaState::default()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn control_media(_action: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_live_media_detection() {
        let state = get_now_playing();
        println!("LIVE_MEDIA_STATE: {:?}", state);
    }
}
