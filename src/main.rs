use argh::FromArgs;
use http::StatusCode;
use libmpv::*;
use std::{collections::HashMap, net::IpAddr};
use tokio::sync::mpsc;
use warp::{http, Filter};

use smartertv::handlers::get_config;

#[derive(FromArgs)]
/// Smarter TV, makes any non smart TV smarter
struct Args {
    #[argh(option)]
    /// IP address
    addr: String,

    #[argh(option)]
    /// IP port
    port: u16,
}

fn main() {
    let args: Args = argh::from_env();

    let ip_addr: IpAddr = args.addr.parse().expect("unable to parse socket address");
    let ip_port = args.port;

    let mpv = Mpv::new().expect("cannot init mpv");
    mpv.set_property("volume", 80).expect("cannot set volume");
    mpv.set_property("fullscreen", true)
        .expect("cannot set fullscreen");
    let ev_ctx = mpv.create_event_context();
    ev_ctx.disable_deprecated_events().expect("mpv failed");
    ev_ctx
        .observe_property("volume", Format::Int64, 0)
        .expect("mpv failed");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(start_media_server(ip_addr, ip_port, mpv));
}

async fn start_media_server(ip_addr: IpAddr, ip_port: u16, mpv: Mpv) {
    let (_signal_tx, mut signal_rx) = mpsc::channel::<String>(1);
    let (data_tx, mut data_rx) = mpsc::channel::<HashMap<String, String>>(1);

    let with_data = warp::any().map(move || data_tx.clone());

    let options = warp::options()
        .and(warp::header::<String>("origin"))
        .map(move |_origin| {
            let builder = http::response::Response::builder()
                .status(StatusCode::OK)
                .header("access-control-allow-methods", "GET, POST, PUT, PATCH")
                .header(
                    "access-control-allow-headers",
                    "Origin, X-Requested-With, Content-Type, Accept",
                );
            builder.body("".to_string()).unwrap()
        });

    let cors = warp::cors()
        .allow_any_origin()
        .allow_methods(vec!["GET", "POST", "PUT", "PATCH", "OPTIONS"])
        .allow_headers(vec![
            "Content-Type",
            "Authorization",
            "Accept",
            "Accept-Encoding",
            "Accept-Language",
        ]);

    pub fn config() -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
        warp::path!("config").and(warp::get()).and_then(get_config)
    }

    let play = warp::any()
        .and(warp::path("play"))
        .and(warp::query::<HashMap<String, String>>())
        .and(with_data)
        .and_then(
            move |p: HashMap<String, String>, dx: mpsc::Sender<HashMap<String, String>>| async move {
                println!("play: p: {p:?}");
                dx.clone().send(p.clone()).await.ok();
                Ok::<_, warp::reject::Rejection>(warp::reply::json(&"{ code: 0 }"))
            },
        );

    let routes = play.or(config()).or(options).with(cors);

    let (_addr, server) = warp::serve(routes)
        .tls()
        .cert_path("./cert.pem")
        .key_path("./key.pem")
        .bind_with_graceful_shutdown((ip_addr, ip_port), async move {
            signal_rx.recv().await;
        });

    async {
        tokio::task::spawn(server);
        loop {
            let msg = data_rx.recv().await;
            {
                println!("msg: {:?}", msg);
                let mut url;
                for (cmd, param) in &msg.unwrap() {
                    println!("{cmd}: \"{param}\"");
                    match &cmd[..] {
                        "url" => {
                            url = param.to_string();
                            println!("url: {}", url);
                            let _ = mpv.playlist_remove_current();
                            mpv.playlist_load_files(&[(&url, FileState::AppendPlay, None)])
                                .unwrap();
                        }
                        "volume" => {
                            let _ = mpv.set_property("volume", param.to_string());
                        }
                        "pause" => {
                            if param == "on" {
                                let _ = mpv.pause();
                                println!("time-pos: {:?}", mpv.get_property::<f64>("time-pos"));
                            // TODO: to return current position to client
                            } else {
                                if param == "off" {
                                    let _ = mpv.unpause();
                                }
                            }
                        }
                        "seek" => {
                            if param.chars().nth(0).unwrap() == '-' {
                                let seek_secs: String =
                                    param.chars().skip(1).take(param.len()).collect();
                                println!("seek backward {} secs", seek_secs);
                                let neg_secs =
                                    format!("{}.0", seek_secs).parse::<f32>().unwrap() as f64;
                                mpv.seek_backward(neg_secs).unwrap();
                            } else {
                                println!("seek forward {} secs", param);
                                mpv.seek_forward(
                                    format!("{}.0", param).parse::<f32>().unwrap() as f64
                                )
                                .unwrap();
                            }
                            // TODO: to return current position to client
                        }
                        _ => {
                            println!("wrong command")
                        }
                    }
                }
            }
        }
    }
    .await;
}
