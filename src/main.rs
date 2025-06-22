// First console:
// ➜  smartertv git:(master) ✗ mold -run cargo r -- --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --port 8081
// ~...~
// Running `target/debug/smartertv --addr 192.168.1.138 --port 8081`
// msg: Some({"url": "http://iptv.prosto.tv:7000/ch1/video.m3u8"})
// url: "http://iptv.prosto.tv:7000/ch1/video.m3u8"
// url: http://iptv.prosto.tv:7000/ch1/video.m3u8
// msg: Some({"url": "http://iptv.prosto.tv:7000/ch3/video.m3u8"})
// url: "http://iptv.prosto.tv:7000/ch3/video.m3u8"
// url: http://iptv.prosto.tv:7000/ch3/video.m3u8
// msg: Some({"pause": "on"})
// pause: "on"
// time-pos: Ok(24.236977777777778)
// msg: Some({"pause": "off"})
// pause: "off"
// ^C
// ➜  smartertv git:(master) ✗
//
// Second console:
// ➜  smartertv git:(master) ✗ curl "http://192.168.1.138:8081/play?url=http://iptv.prosto.tv:7000/ch1/video.m3u8"; echo $?
// BODY0
// ➜  smartertv git:(master) ✗ curl "http://192.168.1.138:8081/play?url=http://iptv.prosto.tv:7000/ch3/video.m3u8"; echo $?
// BODY0
// ➜  smartertv git:(master) ✗ curl "http://192.168.1.138:8081/play?pause=on"; echo $?
// BODY0
// ➜  smartertv git:(master) ✗ curl "http://192.168.1.138:8081/play?pause=off"; echo $?
// BODY0
// ➜  smartertv git:(master) ✗

// export DISPLAY=:0; ./target/debug/stv --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --port 8081
// mold -run cargo run -- --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --port 8081
// mold -run cargo run -- --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk -F'[/ ]+' '{print $3}') --port 8081
// mold -run cargo run -- --addr $(/sbin/ip -4 route get 8.8.8.8 | awk {'print $7'} | tr -d '\n') --port 8081

// hostname -I | awk '{ print $1 }'
// ip route get 8.8.8.8 | sed -n '/src/{s/.*src *\([^ ]*\).*/\1/p;q}'
// ip route get 8.8.8.8 | awk '{gsub(".*src",""); print $1; exit}'
// ip route get 8.8.8.8 | awk '{ print $7; exit }'
// hostname --all-ip-addresses | awk '{print $1}'
// ip route | grep src | awk '{print $9; exit}'
// ip route get 1 | awk '{print $7;exit}'

// curl "http://192.168.1.182:8081/play?url=http://streamvideol1.luxnet.ua/news24/smil:news24.stream.smil/playlist.m3u8"
// curl "http://192.168.1.181:8081/play?url=http://commondatastorage.googleapis.com/gtv-videos-bucket/sample/BigBuckBunny.mp4"
// curl "http://192.168.1.152:8081/play?url=https://live-hls-v3-aje.getaj.net/AJE-V3/index.m3u8"    # Al Jazeera English (1080p)
// curl "http://192.168.1.152:8081/play?pause=on"
// curl "http://192.168.1.152:8081/play?pause=off"
// curl "http://192.168.1.152:8081/play?seek=180"
// curl "http://192.168.1.152:8081/play?seek=-30"   # 30 secs seek backward
// curl "http://192.168.1.152:8081/play?volume=0"   # mute

// https://github.com/ParadoxSpiral/libmpv-rs/pull/22#issuecomment-904529956
// https://unix.stackexchange.com/questions/119269/how-to-get-ip-address-using-shell-script

// Examples of execution:
//   export DISPLAY=:0;
//   cargo r -- --addr $(ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --port 8081
//   ./target/debug/smartertv --addr $(hostname -I | awk '{ print $1 }') --port 8081
//   ./target/debug/smartertv --addr $(ip route | grep src | awk '{print $9; exit}') --port 8081
//   cargo r -- --addr $(ip -4 route get 8.8.8.8 | awk {'print $7'} | tr -d '\n') --port 8081
//   cargo r -- --addr $(ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --port 8081
//   cargo r -- --addr $(ip route get 8.8.8.8 | sed -n '/src/{s/.*src *\([^ ]*\).*/\1/p;q}') --port 8081
//   cargo r -- --addr $(ip addr | grep 'state UP' -A2 | tail -n1 | awk -F'[/ ]+' '{print $3}') --port 8081

use http::StatusCode;
use libmpv::*;
use std::{collections::HashMap, net::IpAddr};
use tokio::sync::mpsc;
use warp::{http, Filter};

use smartertv::{handlers::get_config, CliArgs};

pub static APP_NAME: &str = env!("CARGO_PKG_NAME");
pub static APP_VER: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: CliArgs = argh::from_env();
    if args.version {
        println!(env!("CARGO_PKG_VERSION"));
    } else {
        println!("{APP_NAME} v{APP_VER} is running...");

        let ip_addr: IpAddr = args.addr.parse().expect("unable to parse socket address");
        let ip_port = args.port;

        let mpv = Mpv::new().expect("cannot init mpv");

        // setting the audio output driver (mpv and libmpv uses PipeWire lib by default) to PulseAudio
        // (in order to prevent "[pw.conf] can't load default config client.conf" issue)
        // TODO: --alsa | --pulse CLI args
        mpv.set_property("ao", "alsa")
            // mpv.set_property("ao", "pulse")
            .expect("failed to set audio output to PulseAudio");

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
}

async fn start_media_server(ip_addr: IpAddr, ip_port: u16, mpv: Mpv) {
    let (_signal_tx, mut signal_rx) = mpsc::channel::<String>(1);
    let (data_tx, mut data_rx) = mpsc::channel::<HashMap<String, String>>(1);

    let with_data = warp::any().map(move || data_tx.clone());

    let options = warp::options()
        .and(warp::header::<String>("origin"))
        .map(move |origin| {
            // TODO: only local net calls
            println!("origin: {origin}");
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

        // displaying cover image
        mpv.set_property("vo", "gpu").expect("gpu failed"); // GPU-based rendering
        mpv.set_property("loop", "inf").expect("inf failed"); // loop indefinitely
        mpv.set_property("image-display-duration", "inf")
            .expect("duration failed"); // keep image visible

        // loading the image
        mpv.command("loadfile", &[&"./cover.webp"])
            .expect("load failed");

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
                            println!("wrong command");
                        }
                    }
                }
            }
        }
    }
    .await;
}
