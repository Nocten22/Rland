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
pub fn get_now_playing() -> MediaState {
    use std::process::Command;

    let script = r#"
        set sep to "|||"
        if application "Spotify" is running then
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
        end if
        if application "Music" is running then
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
        end if
        return ""
    "#;

    let output = Command::new("osascript").arg("-e").arg(script).output();
    if let Ok(out) = output {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                let parts: Vec<&str> = text.split("|||").collect();
                if parts.len() >= 8 {
                    let artwork = parts[7].trim();
                    return MediaState {
                        active: true,
                        app_name: parts[0].to_string(),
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
                    };
                }
            }
        }
    }
    MediaState::default()
}

#[cfg(target_os = "macos")]
pub fn control_media(action: &str) -> Result<(), String> {
    use std::process::Command;

    let cmd = match action {
        "play_pause" => "playpause",
        "next" => "next track",
        "prev" => "previous track",
        _ => return Err(format!("Unknown media action: {}", action)),
    };

    let script = format!(
        r#"
        if application "Spotify" is running then
            tell application "Spotify" to {cmd}
        else if application "Music" is running then
            tell application "Music" to {cmd}
        end if
        "#
    );

    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| e.to_string())?;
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
            Write-Output "$app|||$status|||$($props.Title)|||$($props.Artist)|||$($props.AlbumTitle)|||$($tl.Position.TotalSeconds)|||$($tl.EndTime.TotalSeconds)"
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
                let parts: Vec<&str> = text.split("|||").collect();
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
