// Handlers manage HTTP logic

use anyhow;
use log::{debug, error};
use std::sync::Arc;
use tokio::sync::Mutex;
use urlencoding::decode;

use crate::config::Config;
use crate::download::download_m3u8;
use crate::openapi::{ApiResponse, DownloadParams, PlayParams};
use crate::state::{AppState, PlayerState};

#[derive(Debug)]
pub struct AnyhowRejection(anyhow::Error);

impl warp::reject::Reject for AnyhowRejection {}

pub fn anyhow_to_rejection(err: anyhow::Error) -> warp::Rejection {
    warp::reject::custom(AnyhowRejection(err))
}

pub mod routes;

#[utoipa::path(get, path = "/config", tags = [ "Configuration" ], responses((status = 200, description = "Get live configuration", body = Config)))]
pub async fn get_config(state: Arc<Mutex<AppState>>) -> Result<impl warp::Reply, anyhow::Error> {
    let app_state = state.lock().await;
    Ok(warp::reply::json(&app_state.config))
}

#[utoipa::path(put, path = "/volume/{volume}", params(("volume" = u8, Path, description = "Volume direction (1 = +10, 0 = -10)")), responses((status = 200, description = "Set volume", body = ApiResponse)))]
pub async fn set_volume(
    volume: u8,
    state: std::sync::Arc<Mutex<AppState>>,
) -> anyhow::Result<impl warp::Reply> {
    let mut app_state = state.lock().await;
    debug!(
        "set_volume: direction: {volume}, current_state: {:?}",
        app_state.volume
    );

    let step: i16 = if volume == 0 { -10 } else { 10 };
    let current = app_state.volume as i16;
    let next = (current + step).clamp(0, 100) as u8;

    app_state.volume = next;

    let volume_value = next.to_string();
    app_state
        .send_mpv_command(vec!["set", "volume", volume_value.as_str()])
        .await?;

    let volume_text = format!("Volume: {}%", next);
    app_state
        .send_mpv_command(vec!["show-text", volume_text.as_str(), "2000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

#[utoipa::path(put, path = "/seek/{seek}", params(("seek" = u8, Path, description = "Seek direction (1 = +10s, 0 = -10s)")), responses((status = 200, description = "Seek", body = ApiResponse)))]
// TODO: seek prolly won't work: mpv's session implements onSeekTo but not onFastForward/onRewind, and
// media keys for FF/REW hit the default no-op callbacks; panel-seeking mpv would need
// MediaController.getTransportControls().seekTo(pos) (via MediaSessionManager.getActiveSessions,
// which needs notification-listener access)
pub async fn seek(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let seek_val = if direction == 1 { "10" } else { "-10" };

    app_state
        .send_mpv_command(vec!["seek", seek_val, "relative"])
        .await?;
    app_state
        .send_mpv_command(vec!["show-text", "Seeking...", "1000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

#[utoipa::path(put, path = "/set/{direction}", params(("direction" = u8, Path, description = "Change set of channels (1 = next, 0 = prev)")), responses((status = 200, description = "Navigate Set", body = ApiResponse)))]
pub async fn change_set(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let max_sets = app_state.config.channels.len();
    if max_sets == 0 {
        return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
    }

    // find the first playable channel in the target set; if the whole set
    // failed, fall through to the next set in the same direction
    let mut set_idx = app_state.set_index;
    let mut next = None;
    for _ in 0..max_sets {
        set_idx = if direction == 1 {
            (set_idx + 1) % max_sets
        } else if set_idx == 0 {
            max_sets - 1
        } else {
            set_idx - 1
        };
        for (idx, (url, name)) in app_state.config.channels[set_idx].iter().enumerate() {
            if app_state.failed_urls.lock().unwrap().contains(url) {
                debug!("change_set: skipping previously failed URL: {url}");
                continue;
            }
            next = Some((set_idx, idx, url.clone(), name.clone()));
            break;
        }
        if next.is_some() {
            break;
        }
        debug!("change_set: no playable channels in set {set_idx}, trying next set");
    }

    let Some((set_idx, idx, url, name)) = next else {
        debug!("change_set: no playable channels in any set");
        return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
    };

    app_state.set_index = set_idx;
    app_state.channel_index = idx;
    app_state.play_file_name = name.clone();

    // display channel name if available, otherwise URL
    let display_name = if name.is_empty() { url.clone() } else { name.clone() };
    let text = format!("Playing {}...", display_name);

    app_state
        .send_mpv_command(vec!["loadfile", &url, "replace"])
        .await?;
    app_state
        .send_mpv_command(vec!["set", "pause", "no"])
        .await?;
    app_state
        .send_mpv_command(vec!["show-text", &text, "3000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

#[utoipa::path(put, path = "/channel/{direction}", params(("direction" = u8, Path, description = "Change channel of current set (1 = next, 0 = prev)")), responses((status = 200, description = "Navigate Channel", body = ApiResponse)))]
pub async fn change_channel(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let channels = app_state.config.channels[app_state.set_index].clone();
    let max_index = channels.len();
    if max_index == 0 {
        return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
    }

    // step in the requested direction until a non-failed URL is found,
    // so one click skips *all* previously failed channels
    let mut idx = app_state.channel_index;
    let mut next = None;
    for _ in 0..max_index {
        idx = if direction == 1 {
            (idx + 1) % max_index
        } else if idx == 0 {
            max_index - 1
        } else {
            idx - 1
        };
        let (url, name) = channels[idx].clone();
        if app_state.failed_urls.lock().unwrap().contains(&url) {
            debug!("change_channel: skipping previously failed URL: {url}");
            continue;
        }
        next = Some((idx, url, name));
        break;
    }

    let Some((idx, url, name)) = next else {
        debug!("change_channel: no playable channel left in this set");
        return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
    };

    app_state.channel_index = idx;
    app_state.play_file_name = name.clone();

    // display channel name if available, otherwise URL
    let display_name = if name.is_empty() {
        url.clone()
    } else {
        name.clone()
    };
    let text = format!("Playing {}...", display_name);

    app_state
        .send_mpv_command(vec!["loadfile", &url, "replace"])
        .await?;
    app_state
        .send_mpv_command(vec!["set", "pause", "no"])
        .await?;
    app_state
        .send_mpv_command(vec!["show-text", &text, "3000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// probes an HLS/m3u8 stream for features that Android MediaPlayer may not support
// (returns a human-readable warning if potential incompatibilities are detected)
#[cfg(feature = "android")]
async fn probe_stream_format(url: &str) -> Option<String> {
    let client = reqwest::Client::new();
    let content = match client.get(url).send().await.ok()?.text().await.ok() {
        Some(c) => c,
        None => return None,
    };

    // check for DRM / encryption (MediaPlayer may not support Widevine/FairPlay/PlayReady)
    if content.contains("#EXT-X-KEY:METHOD=") {
        let method = content
            .split("#EXT-X-KEY:METHOD=")
            .nth(1)
            .and_then(|s| s.split(',').next())
            .unwrap_or("")
            .trim();
        if method == "AES-128" || method == "SAMPLE-AES" || method == "SAMPLE-AES-CTR" {
            return Some(format!(
                "Encrypted HLS (METHOD={}) may not be supported by MediaPlayer",
                method
            ));
        }
    }

    // check for HEVC/H.265 codec (MediaPlayer support varies by device/API level)
    if content.contains("CODECS=\"hev") || content.contains("CODECS=\"hvc") {
        return Some("HEVC/H.265 codec may not be supported by MediaPlayer".to_string());
    }

    // check for AC3/E-AC3 audio (MediaPlayer support varies by device)
    if content.contains("CODECS=\"ac-3") || content.contains("CODECS=\"ec-3") {
        return Some("AC3/E-AC3 audio codec may not be supported by MediaPlayer".to_string());
    }

    // check for DASH manifest (MediaPlayer has limited DASH support pre-API 30)
    if url.contains(".mpd") || content.contains("#EXT-X-MAP") {
        return Some("DASH/fMP4 segments may not be supported by MediaPlayer".to_string());
    }

    // check for very high resolution (4K+) that may strain software decoding
    if content.contains("RESOLUTION=3840x") || content.contains("RESOLUTION=4096x") {
        return Some("4K+ resolution may exceed MediaPlayer decoding capabilities".to_string());
    }

    // check for unknown/unsupported audio codec profiles
    if content.contains("CODECS=\"mp4a.40.34") {
        return Some("FLAC audio in HLS may not be supported by MediaPlayer".to_string());
    }

    // check for Opus audio (not widely supported by MediaPlayer in HLS)
    if content.contains("CODECS=\"opus") {
        return Some("Opus audio codec may not be supported by MediaPlayer".to_string());
    }

    // check for AV1 video codec (very limited MediaPlayer support)
    if content.contains("CODECS=\"av01") {
        return Some("AV1 video codec may not be supported by MediaPlayer".to_string());
    }

    // check for VP9 video codec (limited MediaPlayer support in HLS)
    if content.contains("CODECS=\"vp9") {
        return Some("VP9 video codec may not be supported by MediaPlayer".to_string());
    }

    None // no obvious issues detected
}

#[utoipa::path(put, path = "/play/{url}", params(("url", Path, description = "Media m3u8 URL to play", example = "https://assets.afcdn.com/video49/20210722/v_645516.m3u8"), PlayParams), responses((status = 500, description = "Internal Server Error"), (status = 200, description = "Start playback", body = ApiResponse)))]
pub async fn play(
    url: String,
    query: PlayParams,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    debug!("play: url: {url}");
    let decoded_url = decode(&url).expect("decode failed").to_string();
    let file_name = query.file_name.clone().unwrap_or_default();
    let mut app_state = state.lock().await;

    // skip previously failed URLs (ignored until server restart)
    {
        let failed_urls_guard = app_state.failed_urls.lock().unwrap();
        if failed_urls_guard.contains(&decoded_url) {
            debug!("play: skipping previously failed URL: {url}");
            return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
        }
    }

    // probe stream format for Android compatibility before dispatching to playVideo()
    #[cfg(feature = "android")]
    {
        if let Some(warning) = probe_stream_format(&decoded_url).await {
            debug!("stream probe warning: {warning}");
        }
    }

    let video_set_index = app_state
        .config
        .channel_set_names
        .iter()
        .position(|n| n == "Video")
        .unwrap_or(0);

    app_state.config.channels[video_set_index].push((decoded_url.clone(), file_name.clone()));
    app_state.set_index = video_set_index;
    app_state.channel_index = app_state.config.channels[video_set_index].len() - 1;
    // set before loadfile so a playback failure OSD can use this name
    app_state.play_file_name = file_name.clone();

    app_state
        .send_mpv_command(vec!["loadfile", &decoded_url, "replace"])
        .await?;
    app_state
        .send_mpv_command(vec!["set", "pause", "no"])
        .await?;

    // determine what to display: file name if provided, otherwise the URL
    let display_name = if file_name.is_empty() {
        decoded_url.clone()
    } else {
        file_name.clone()
    };

    let text = format!("Playing {}...", display_name);
    app_state
        .send_mpv_command(vec!["show-text", &text, "3000"])
        .await?;

    app_state.player_state = PlayerState::Playing;
    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

#[utoipa::path(put, path = "/download/{url}", params(("url", Path, description = "Media m3u8 URL to download", example = "https://assets.afcdn.com/video49/20210722/v_645516.m3u8"), DownloadParams), responses((status = 500, description = "Internal Server Error"), (status = 200, description = "Start download", body = ApiResponse)))]
pub async fn download(
    url: String,
    query: DownloadParams,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    debug!("download: url: {url}");
    let decoded_url = decode(&url).expect("decode failed").to_string();
    let file_name = query.file_name.clone();

    // skip previously failed URLs (ignored until server restart)
    {
        let state_lock = state.lock().await;
        let failed_urls_guard = state_lock.failed_urls.lock().unwrap();
        if failed_urls_guard.contains(&decoded_url) {
            debug!("download: skipping previously failed URL: {url}");
            return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
        }
    }

    // determine what to display: file name if provided, otherwise the URL
    let display_name = if let Some(ref name) = file_name {
        if !name.is_empty() {
            name.clone()
        } else {
            decoded_url.clone()
        }
    } else {
        decoded_url.clone()
    };

    let download_dir = {
        let mut app_state = state.lock().await;
        app_state.download_file_name = file_name.clone().unwrap_or_default();

        let text = format!("Downloading {}...", display_name);
        app_state
            .send_mpv_command(vec!["show-text", &text, "3000"])
            .await?;

        app_state.download_dir.clone()
    };

    // spawning background download
    let video_url = decoded_url.clone();
    let state = Arc::clone(&state);
    tokio::spawn(async move {
        debug!("starting background download for: {}", video_url);
        match download_m3u8(&video_url, &download_dir, 16, file_name.as_deref()).await {
            Ok(output_path) => {
                debug!("download complete for {video_url}");
                let saved_stem = output_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("video")
                    .to_string();

                // MPV splash on success (best-effort; ignore lock contention)
                if let Ok(mut app_state) = state.try_lock() {
                    let text = format!("Downloaded: {}", saved_stem);
                    let _ = app_state
                        .send_mpv_command(vec!["show-text", &text, "5000"])
                        .await;
                }

                // refresh the "Video" channel set in-memory so GET /config sees the new file
                refresh_video_channel_set(&state, &download_dir).await;
            }
            Err(e) => {
                let error_msg = e.to_string();
                error!("download failed for {video_url}: {error_msg}");
                if let Ok(mut app_state) = state.try_lock() {
                    {
                        let mut guard = app_state.failed_urls.lock().unwrap();
                        guard.insert(video_url.clone());
                    }
                    let text = format!("Download failed: {error_msg}");
                    let _ = app_state
                        .send_mpv_command(vec!["show-text", &text, "5000"])
                        .await;
                }
            }
        }
    });

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// re-scan `download_dir` and replace the "Video" channel set in `config`,
// so `GET /config` reflects newly downloaded files without a restart
async fn refresh_video_channel_set(state: &Arc<Mutex<AppState>>, download_dir: &str) {
    let dir = download_dir.to_string();
    let value = dir.clone();
    let video_files =
        match tokio::task::spawn_blocking(move || crate::scanner::scan_for_video_files(&value))
            .await
        {
            Ok(files) => files,
            Err(e) => {
                error!("failed to rescan download directory {dir}: {e}");
                return;
            }
        };

    let mut app_state = state.lock().await;
    if let Some(video_set_index) = app_state
        .config
        .channel_set_names
        .iter()
        .position(|n| n == "Video")
    {
        let count = video_files.len();
        app_state.config.channels[video_set_index] = video_files;
        debug!("refreshed \"Video\" channel set: {count} files");
    }
}

#[utoipa::path(put, path = "/pause/{pause}", params(("pause" = i32, Path, description = "0 = pause, 1 = unpause, 2 = toggle")), responses((status = 200, description = "Toggle pause", body = ApiResponse)))]
pub async fn pause(
    pause: i32,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    debug!(
        "pause: pause: {pause}, current_state: {:?}",
        app_state.player_state
    );

    if pause == 2 {
        app_state.send_mpv_command(vec!["cycle", "pause"]).await?;
    } else {
        let pause_val = if pause == 0 { "yes" } else { "no" };
        app_state
            .send_mpv_command(vec!["set", "pause", pause_val])
            .await?;
    }
    // player_state is updated inside send_mpv_command only when applied

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}
