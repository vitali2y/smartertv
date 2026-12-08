// Dedicated route composition and filtering

use log::debug;
use std::{convert::Infallible, sync::Arc};
use tokio::sync::Mutex;
use warp::{
    Filter, cors,
    http::{Method, StatusCode},
    path,
    reply::{json, with_status},
};

use super::{
    AnyhowRejection, anyhow_to_rejection, change_channel, change_set, download, get_config, pause,
    play, seek, set_volume,
};
use crate::openapi;
use crate::state::AppState;

/// building and composing all available warp routes
pub fn routes(
    state: Arc<Mutex<AppState>>,
) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    // CORS configuration to allow web app on different port to access API
    let cors = cors()
        .allow_any_origin()
        .allow_methods(vec![
            Method::GET,
            Method::PUT,
            Method::POST,
            Method::OPTIONS,
        ])
        .allow_headers(vec!["Content-Type", "Authorization"])
        .max_age(3600);

    let config_route = path("config")
        .and(warp::get())
        .and(with_state(state.clone()))
        .and_then(|state| async move { get_config(state).await.map_err(anyhow_to_rejection) });

    let play_route = warp::path("play")
        .and(warp::path::param::<String>())
        .and(warp::put())
        .and(warp::query::<crate::openapi::PlayParams>())
        .and(with_state(state.clone()))
        .and_then(|url, query, state| async move {
            play(url, query, state).await.map_err(anyhow_to_rejection)
        });

    let download_route = warp::path("download")
        .and(warp::path::param::<String>())
        .and(warp::put())
        .and(warp::query::<crate::openapi::DownloadParams>())
        .and(with_state(state.clone()))
        .and_then(|url, query, state| async move {
            download(url, query, state)
                .await
                .map_err(anyhow_to_rejection)
        });

    let pause_route = path("pause")
        .and(path::param::<i32>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(
            |val: i32, state| async move { pause(val, state).await.map_err(anyhow_to_rejection) },
        );

    let volume_route = path("volume")
        .and(path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|volume, state| async move {
            set_volume(volume, state).await.map_err(anyhow_to_rejection)
        });

    let seek_route = path("seek")
        .and(path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(
            |val: u8, state| async move { seek(val, state).await.map_err(anyhow_to_rejection) },
        );

    let set_route = path("set")
        .and(path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|direction, state| async move {
            change_set(direction, state)
                .await
                .map_err(anyhow_to_rejection)
        });

    let navigation_route = path("channel")
        .and(path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|direction, state| async move {
            change_channel(direction, state)
                .await
                .map_err(anyhow_to_rejection)
        });

    let api = config_route
        .or(play_route)
        .or(download_route)
        .or(pause_route)
        .or(volume_route)
        .or(seek_route)
        .or(set_route)
        .or(navigation_route);

    api.recover(handle_rejection).with(cors).boxed()
}

fn with_state(
    state: Arc<Mutex<AppState>>,
) -> impl Filter<Extract = (Arc<Mutex<AppState>>,), Error = Infallible> + Clone {
    warp::any().map(move || state.clone())
}

async fn handle_rejection(err: warp::Rejection) -> Result<impl warp::Reply, Infallible> {
    if err.is_not_found() {
        let json = json(&openapi::ApiResponse { code: Some(404) });
        return Ok(with_status(json, StatusCode::NOT_FOUND));
    }

    if let Some(e) = err.find::<AnyhowRejection>() {
        debug!("internal server error: {:?}", e);
        let json = json(&openapi::ApiResponse { code: Some(500) });
        return Ok(with_status(json, StatusCode::INTERNAL_SERVER_ERROR));
    }

    debug!("unhandled rejection: {:?}", err);
    let json = json(&openapi::ApiResponse { code: Some(500) });
    Ok(with_status(json, StatusCode::INTERNAL_SERVER_ERROR))
}
