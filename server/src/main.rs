//
// SmarterTV server
//

/*
RUST_LOG=debug cargo r -- --channels ./sources.toml \
  --cover ./assets/smartertv_512.png \
  --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | \
  awk '{print $2}' | cut -f1  -d'/') --port 55025
*/

use log::{debug, info};
use std::{fs, net::IpAddr, process, sync::Arc, time::Duration};
use tokio::sync::Mutex;
use warp::Filter;

use smartertv::{CliArgs, config::Config, get_resolution, handlers, openapi, state::AppState};

#[tokio::main]
async fn main() {
    env_logger::init();
    let args: CliArgs = argh::from_env();

    if args.version {
        println!(env!("CARGO_PKG_VERSION"));
        process::exit(1);
    }

    // deleting stale socket file before starting mpv
    let _ = fs::remove_file(&args.socket);
    debug!("resolution: {:?}", get_resolution().unwrap());

    debug!("starting mpv...");
    let mut mpv_cmd = tokio::process::Command::new("mpv");
    mpv_cmd.args([
        "--idle=yes",
        "--no-stop-screensaver",
        &format!("--input-ipc-server={}", args.socket),
        "--force-window",
        "--fullscreen",
        "--keep-open=always",
    ]);

    let config = Config::load_sources(args.channels.clone());
    let state = Arc::new(Mutex::new(AppState::new(
        config.clone(),
        args.cover.clone(),
        args.socket.clone(),
    )));

    // if we have channels, start playing the first one of default channel set immediately on startup
    if !config.channels.is_empty() && !config.channels[0].is_empty() {
        mpv_cmd.arg(&config.channels[0][0]);
    } else {
        mpv_cmd.arg(&args.cover);
    }

    // starting mpv in the background
    mpv_cmd.spawn().expect("cannot start mpv");

    // waiting briefly for mpv to boot and create its IPC socket
    tokio::time::sleep(Duration::from_secs(2)).await;

    // displaying cover page at startup
    if let Ok(mut stream) = tokio::net::UnixStream::connect(&args.socket).await {
        let splash_msg = format!(
            "{{ \"command\": [\"show-text\", \"{} v{}\", \"3000\"] }}\n",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        );
        let _ = tokio::io::AsyncWriteExt::write_all(&mut stream, splash_msg.as_bytes()).await;
    }

    // defining API routes
    let config_route = warp::path("config").and(warp::get()).and_then(|| async {
        handlers::get_config()
            .await
            .map_err(handlers::anyhow_to_rejection)
    });

    let play_route = warp::path("play")
        .and(warp::path::param::<String>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|url, state| async move {
            handlers::play(url, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let pause_route = warp::path("pause")
        .and(warp::path::param::<i32>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|pause, state| async move {
            handlers::pause(pause, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let volume_route = warp::path("volume")
        .and(warp::path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|volume, state| async move {
            handlers::set_volume(volume, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let seek_route = warp::path("seek")
        .and(warp::path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|seek, state| async move {
            handlers::seek(seek, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let set_route = warp::path("set")
        .and(warp::path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|direction, state| async move {
            handlers::change_set(direction, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let navigation_route = warp::path("channel")
        .and(warp::path::param::<u8>())
        .and(warp::put())
        .and(with_state(state.clone()))
        .and_then(|direction, state| async move {
            handlers::change_channel(direction, state)
                .await
                .map_err(handlers::anyhow_to_rejection)
        });

    let api = config_route
        .or(play_route)
        .or(pause_route)
        .or(volume_route)
        .or(seek_route)
        .or(set_route)
        .or(navigation_route);

    let routes = api.recover(handle_rejection).boxed();
    let ip_addr: IpAddr = args.addr.parse().expect("unable to parse socket address");
    let ip_port = args.port;

    info!(
        "{} v{} is starting...",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    warp::serve(routes).run((ip_addr, ip_port)).await;
}

// simplified state extractor
fn with_state(
    state: Arc<Mutex<AppState>>,
) -> impl Filter<Extract = (Arc<Mutex<AppState>>,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || state.clone())
}

// rejection handler
async fn handle_rejection(
    err: warp::Rejection,
) -> Result<impl warp::Reply, std::convert::Infallible> {
    // checks for our custom AnyhowRejection
    if err.is_not_found() {
        let json = warp::reply::json(&openapi::ApiResponse { code: Some(404) });
        return Ok(warp::reply::with_status(
            json,
            warp::http::StatusCode::NOT_FOUND,
        ));
    }

    // extracting Anyhow error if it exists
    if let Some(e) = err.find::<handlers::AnyhowRejection>() {
        debug!("Internal server error: {:?}", e);
        let json = warp::reply::json(&openapi::ApiResponse { code: Some(500) });
        return Ok(warp::reply::with_status(
            json,
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        ));
    }

    debug!("Unhandled rejection: {:?}", err);
    let json = warp::reply::json(&openapi::ApiResponse { code: Some(500) });
    Ok(warp::reply::with_status(
        json,
        warp::http::StatusCode::INTERNAL_SERVER_ERROR,
    ))
}
