// Handlers manage HTTP logic

use std::sync::Arc;
use tokio::sync::Mutex;
use urlencoding::decode;

use crate::config::Config;
use crate::openapi::ApiResponse;
use crate::state::{AppState, PlayerState};

// custom Rejection to allow anyhow::Error in Warp routes
#[derive(Debug)]
pub struct AnyhowRejection(anyhow::Error);
impl warp::reject::Reject for AnyhowRejection {}

// helper function to map anyhow errors into Warp rejections
pub fn anyhow_to_rejection(err: anyhow::Error) -> warp::Rejection {
    warp::reject::custom(AnyhowRejection(err))
}

// GET /config
#[utoipa::path(get, path = "/config", responses((status = 200, description = "Get live configuration", body = Config)))]
pub async fn get_config() -> Result<impl warp::Reply, anyhow::Error> {
    let cfg = Config::load_sources("sources.toml".to_string());
    Ok(warp::reply::json(&cfg))
}

// PUT /volume/{direction} (1 = +10, 0 = -10)
#[utoipa::path(put, path = "/volume/{volume}", params(("volume" = u8, Path, description = "Volume direction (1 = +10, 0 = -10)")), responses((status = 200, description = "Set volume", body = ApiResponse)))]
pub async fn set_volume(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let delta = if direction == 1 { 10 } else { -10 };
    app_state.volume = (app_state.volume as i16 + delta).clamp(0, 100) as u8;

    let vol_str = app_state.volume.to_string();
    app_state
        .send_mpv_command(vec!["set", "volume", &vol_str])
        .await?;
    app_state
        .send_mpv_command(vec![
            "show-text",
            &format!("Volume: {}%", app_state.volume),
            "2000",
        ])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// PUT /seek/{direction} (1 = +10s, 0 = -10s)
#[utoipa::path(put, path = "/seek/{seek}", params(("seek" = u8, Path, description = "Seek direction (1 = +10s, 0 = -10s)")), responses((status = 200, description = "Seek", body = ApiResponse)))]
pub async fn seek(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let app_state = state.lock().await;
    let seek_val = if direction == 1 { "10" } else { "-10" };

    app_state
        .send_mpv_command(vec!["seek", seek_val, "relative"])
        .await?;
    app_state
        .send_mpv_command(vec!["show-text", "Seeking...", "1000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// PUT /set/{direction} (1 = next set, 0 = prev set)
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

    if direction == 1 {
        app_state.set_index = (app_state.set_index + 1) % max_sets;
    } else if app_state.set_index == 0 {
        app_state.set_index = max_sets - 1;
    } else {
        app_state.set_index -= 1;
    }

    // reset channel index to 0 when switching sets
    app_state.channel_index = 0;

    let set_name = app_state.config.channel_set_names[app_state.set_index].clone();

    // auto-play the first channel of the new set if available
    if let Some(url) = app_state.config.channels[app_state.set_index].first() {
        app_state
            .send_mpv_command(vec!["loadfile", url, "replace"])
            .await?;
        app_state.clone().player_state = PlayerState::Playing;
        app_state
            .send_mpv_command(vec![
                "show-text",
                &format!("Set: {} - Playing: {}", set_name, url),
                "3000",
            ])
            .await?;
    } else {
        // if set is empty, show cover and display set name
        app_state
            .send_mpv_command(vec!["loadfile", &app_state.cover_path, "replace"])
            .await?;
        app_state.player_state = PlayerState::Stopped;
        app_state
            .send_mpv_command(vec![
                "show-text",
                &format!("Set: {} (Empty)", set_name),
                "3000",
            ])
            .await?;
    }

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// PUT /channel/{direction} (1 = next channel, 0 = prev channel)
#[utoipa::path(put, path = "/channel/{direction}", params(("direction" = u8, Path, description = "Change channel of current set (1 = next, 0 = prev)")), responses((status = 200, description = "Navigate Channel", body = ApiResponse)))]
pub async fn change_channel(
    direction: u8,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let max_index = app_state.config.channels[app_state.set_index].len();
    if max_index == 0 {
        return Ok(warp::reply::json(&ApiResponse { code: Some(1) }));
    }

    if direction == 1 {
        app_state.channel_index = (app_state.channel_index + 1) % max_index;
    } else if app_state.channel_index == 0 {
        app_state.channel_index = max_index - 1;
    } else {
        app_state.channel_index -= 1;
    }

    let url = app_state.config.channels[app_state.set_index][app_state.channel_index].clone();

    app_state
        .send_mpv_command(vec!["loadfile", &url, "replace"])
        .await?;
    app_state.player_state = PlayerState::Playing;
    app_state
        .send_mpv_command(vec!["show-text", &format!("Playing: {}", url), "3000"])
        .await?;

    println!("url: {url}");
    println!("app_state: {app_state:?}");

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// PUT /play/{url} (to play intercepted .m3u8 URL from client)
#[utoipa::path(put, path = "/play/{url}", params(("url" = String, Path, description = "Media m3u8 URL to play")), responses((status = 200, description = "Start playback", body = ApiResponse)))]
pub async fn play(
    url: String,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    println!("url: {url}");

    let t = &format!("{}", &url);
    let once = decode(&t).expect("first decode failed");
    let decoded_url = decode(&once).expect("second decode failed");

    let mut app_state = state.lock().await;

    // find or get the "Video" dynamic set index
    let video_set_index = app_state
        .config
        .channel_set_names
        .iter()
        .position(|n| n == "Video")
        .unwrap_or(0);

    app_state.config.channels[video_set_index].push(format!("{}", decoded_url));
    app_state.set_index = video_set_index;
    app_state.channel_index = app_state.config.channels[video_set_index].len() - 1;

    app_state
        .send_mpv_command(vec!["loadfile", &decoded_url, "replace"])
        .await?;
    app_state.player_state = PlayerState::Playing;
    app_state
        .send_mpv_command(vec!["show-text", "Playing intercepted video", "3000"])
        .await?;

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}

// PUT /pause/{pause} (0 = pause, 1 = unpause)
#[utoipa::path(put, path = "/pause/{pause}", params(("pause" = i32, Path, description = "0 = pause, 1 = unpause")), responses((status = 200, description = "Toggle pause", body = ApiResponse)))]
pub async fn pause(
    pause: i32,
    state: Arc<Mutex<AppState>>,
) -> Result<impl warp::Reply, anyhow::Error> {
    let mut app_state = state.lock().await;
    let pause_val = if pause == 0 { "yes" } else { "no" };

    app_state
        .send_mpv_command(vec!["set", "pause", pause_val])
        .await?;
    app_state.player_state = if pause == 0 {
        PlayerState::Paused
    } else {
        PlayerState::Playing
    };

    Ok(warp::reply::json(&ApiResponse { code: Some(0) }))
}
