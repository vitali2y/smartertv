// ➜  smartertv git:(main) ✗ cargo r --example playlist
// ~...~
//      Running `target/debug/examples/playlist`
// Using playlist file at: /home/vit/.config/my_app/playlist.json
// Server listening on http://127.0.0.1:8081

// curl -X GET http://127.0.0.1:8081/playlist

use serde_json::Value;
use std::{convert::Infallible, net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::fs;
use warp::{Filter, Rejection, Reply, body, http::StatusCode};

/// default content for playlist.json
const DEFAULT_PLAYLIST_CONTENT: &str = r#"
{
  "local": [
    {
      "url": "https://streamvideol1.luxnet.ua/news24/livenews_720p/index.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch1/video.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch3/video.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch59/video.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch67/video.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch91/video.m3u8",
      "name": ""
    },
    {
      "url": "http://iptv.prosto.tv:7000/ch103/video.m3u8",
      "name": ""
    },
    {
      "url": "https://ext.cdn.nashnet.tv/228.0.0.71/index.m3u8",
      "name": ""
    },
    {
      "url": "https://ext.cdn.nashnet.tv/228.0.0.141/index.m3u8",
      "name": ""
    },
    {
      "url": "http://cdn10.live-tv.od.ua:8081/itvrv/abr/playlist.m3u8",
      "name": ""
    },
    {
      "url": "https://kie2.cdn.i-ua.tv/hlsme/iuatv.m3u8",
      "name": ""
    },
    {
      "url": "http://stream.ntktv.ua/s/ntk/ntk.m3u8",
      "name": ""
    },
    {
      "url": "https://streamvideol1.luxnet.ua/news24/smil:news24.stream.smil/playlist.m3u8",
      "name": ""
    },
    {
      "url": "http://live.m2.tv/hls3/stream.m3u8",
      "name": ""
    },
    {
      "url": "https://stream.ztv.zp.ua/hls/live.m3u8",
      "name": ""
    },
    {
      "url": "http://ftp.orbita.dn.ua/hls/orbita.m3u8",
      "name": ""
    },
    {
      "url": "http://91.194.79.46:8081/stream1/channel1/playlist.m3u8",
      "name": ""
    },
    {
      "url": "http://cdn10.live-tv.od.ua:8081/sk1zt/sk1zt-abr/playlist.m3u8",
      "name": ""
    },
    {
      "url": "https://avers.pp.ua/hls/efir.m3u8",
      "name": ""
    },
    {
      "url": "https://cdn10.live-tv.cloud/hrpl/hrpl-abr/playlist.m3u8",
      "name": ""
    },
    {
      "url": "https://stream.uagit.tv/gittv.m3u8",
      "name": ""
    }
  ],
  "english": [
    {
      "url": "https://d1cy85syyhvqz5.cloudfront.net/v1/master/7b67fbda7ab859400a821e9aa0deda20ab7ca3d2/aljazeeraLive/AJE/index.m3u8",
      "name": "AlJazeeraEnglish.qa"
    },
    {
      "url": "https://123tv-mx1.flex-cdn.net/index.m3u8",
      "name": "123tv.de"
    },
    {
      "url": "https://stream.4fun.tv:8888/hls/4f_high/index.m3u8",
      "name": "4FunTV.pl"
    },
    {
      "url": "https://585b674743bbb.streamlock.net/9050/9050/playlist.m3u8",
      "name": "7080TV.it"
    },
    {
      "url": "https://video1.getstreamhosting.com:1936/8420/8420/playlist.m3u8",
      "name": "A12TV.fr"
    },
    {
      "url": "https://edge17.vedge.infomaniak.com/livecast/ik:africa24sport/manifest.m3u8",
      "name": "Africa24English.fr"
    }
  ]
}
"#;

/// Gets the cross-platform path to the config file.
/// Creates the directory and a default file if they don't exist.
async fn get_or_create_config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let config_dir = dirs::config_dir()
        .ok_or("Could not find config directory")?
        .join("my_app");

    // Ensure the config directory exists.
    fs::create_dir_all(&config_dir).await?;

    let playlist_path = config_dir.join("playlist.json");

    // If the playlist file doesn't exist, create it with default content.
    if !playlist_path.exists() {
        fs::write(&playlist_path, DEFAULT_PLAYLIST_CONTENT).await?;
    }

    Ok(playlist_path)
}

/// Handler for `GET /playlist`. Reads the playlist file and returns it as JSON.
async fn get_playlist_handler(path: Arc<PathBuf>) -> Result<impl Reply, Rejection> {
    let content = fs::read_to_string(path.as_path()).await.map_err(|e| {
        eprintln!("Error reading playlist file: {}", e);
        warp::reject::custom(InternalServerError)
    })?;

    let json_value: Value = serde_json::from_str(&content).map_err(|e| {
        eprintln!("Error parsing playlist JSON: {}", e);
        warp::reject::custom(InternalServerError)
    })?;

    Ok(warp::reply::json(&json_value))
}

/// Handler for `POST /playlist`. Receives a JSON body and saves it to the file.
async fn update_playlist_handler(
    path: Arc<PathBuf>,
    new_playlist: Value,
) -> Result<impl Reply, Rejection> {
    let content = serde_json::to_string_pretty(&new_playlist).map_err(|e| {
        eprintln!("Error serializing new playlist: {}", e);
        warp::reject::custom(InternalServerError)
    })?;

    fs::write(path.as_path(), content).await.map_err(|e| {
        eprintln!("Error writing to playlist file: {}", e);
        warp::reject::custom(InternalServerError)
    })?;

    Ok(StatusCode::OK)
}

// Custom rejection for internal errors.
#[derive(Debug)]
struct InternalServerError;
impl warp::reject::Reject for InternalServerError {}

/// Handles rejections and converts them into appropriate HTTP responses.
async fn handle_rejection(err: Rejection) -> Result<impl Reply, Infallible> {
    let code;
    let message;

    if err.is_not_found() {
        code = StatusCode::NOT_FOUND;
        message = "NOT_FOUND";
    } else if err
        .find::<body::BodyDeserializeError>()
        // .find::<warp::reject::body::BodyDeserializeError>()
        .is_some()
    {
        code = StatusCode::BAD_REQUEST;
        message = "BAD_REQUEST: Invalid JSON body";
    } else if err.find::<InternalServerError>().is_some() {
        code = StatusCode::INTERNAL_SERVER_ERROR;
        message = "INTERNAL_SERVER_ERROR";
    } else {
        eprintln!("Unhandled rejection: {:?}", err);
        code = StatusCode::INTERNAL_SERVER_ERROR;
        message = "INTERNAL_SERVER_ERROR";
    }

    Ok(warp::reply::with_status(message, code))
}

#[tokio::main]
async fn main() {
    // Initialize the config path at startup.
    let playlist_path = match get_or_create_config_path().await {
        Ok(path) => {
            println!("Using playlist file at: {}", path.display());
            Arc::new(path)
        }
        Err(e) => {
            eprintln!("Fatal: Could not initialize config path: {}", e);
            std::process::exit(1);
        }
    };

    // A filter to inject the config path into handlers.
    let with_path = warp::any().map(move || Arc::clone(&playlist_path));

    // GET /playlist
    let get_route = warp::get()
        .and(warp::path("playlist"))
        .and(warp::path::end())
        .and(with_path.clone())
        .and_then(get_playlist_handler);

    // POST /playlist
    let post_route = warp::post()
        .and(warp::path("playlist"))
        .and(warp::path::end())
        .and(with_path.clone())
        .and(warp::body::json::<Value>()) // Accepts any valid JSON
        .and_then(update_playlist_handler);

    let routes = get_route.or(post_route).recover(handle_rejection);

    let addr: SocketAddr = ([127, 0, 0, 1], 8081).into();
    println!("Server listening on http://{}", addr);

    warp::serve(routes).run(addr).await;
}
