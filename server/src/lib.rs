use log::debug;
use std::{env, fs, net::IpAddr, time::Duration};

use crate::{config::Config, state::AppState};

#[cfg(feature = "android")]
pub mod android;
pub mod config;
pub mod download;
pub mod handlers;
pub mod openapi;
pub mod scanner;
pub mod state;
pub mod unique_filename;

/// SmarterTV makes any non smart TV smarter
#[derive(argh::FromArgs, Clone, Debug)]
pub struct CliArgs {
    /// show version
    #[argh(switch, short = 'V')]
    pub version: bool,

    /// IP address (optional; if omitted, auto‑detected)
    #[argh(option)]
    pub addr: Option<String>,

    /// IP port (default: 55025)
    #[argh(option, default = "55025")]
    pub port: u16,

    /// path to cover image (optional; if omitted, embedded default is used)
    #[argh(option)]
    pub cover: Option<String>,

    /// path to .m3u8 channels list file (optional; if omitted, embedded default is used)
    #[argh(option)]
    pub channels: Option<String>,

    /// path to the mpv ipc socket (default: /tmp/smartertv.sock)
    #[argh(option, default = "\"/tmp/smartertv.sock\".to_string()")]
    pub socket: String,

    /// local directory path for video files (default: empty)
    #[argh(option, default = "\"\".to_string()")]
    pub local: String,
}

#[derive(Debug, ts_rs::TS)]
pub struct Resolution {
    width: u32,
    height: u32,
}

#[cfg(not(feature = "android"))]
pub fn get_resolution() -> Result<Resolution, Box<dyn std::error::Error>> {
    let output = std::process::Command::new("xrandr").output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    debug!("get_resolution: {stdout}");

    let mut res = Resolution {
        width: 1920,
        height: 1080,
    };

    for line in stdout.lines() {
        if line.contains(" connected") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            for part in &parts {
                if let Some(_res_pos) = part.find('x') {
                    let res_str = if let Some(plus_pos) = part.find('+') {
                        &part[..plus_pos]
                    } else {
                        part
                    };

                    if let Some((w_str, h_str)) = res_str.split_once('x') {
                        if let (Ok(width), Ok(height)) = (w_str.parse(), h_str.parse()) {
                            res = Resolution { width, height };
                            break;
                        }
                    }
                }
            }
        }
    }

    Ok(res)
}

// embedded default channel list (TOML), compiled into the binary
const DEFAULT_SOURCES: &str = include_str!("../sources.toml");
// embedded default cover image (PNG), compiled into the binary
const DEFAULT_COVER: &[u8] = include_bytes!("../assets/smartertv_512.png");

// returns reference to embedded TOML string
fn default_sources() -> &'static str {
    DEFAULT_SOURCES
}

// returns reference to the embedded PNG bytes
fn default_cover() -> &'static [u8] {
    DEFAULT_COVER
}

// try to determine the default IP address
// (on non‑Android targets we reuse the shell command;
// on Android we fall back to localhost - Java side can
// override this if it wishes to pass an explicit address)
fn default_addr() -> Option<String> {
    #[cfg(not(feature = "android"))]
    {
        let output = std::process::Command::new("sh")
            .arg("-c")
            .arg("ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1 -d'/'")
            .output()
            .ok()?;
        let addr = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if addr.is_empty() { None } else { Some(addr) }
    }
    #[cfg(feature = "android")]
    {
        // on Android we have no reliable `ip addr` from the native side
        Some("192.168.10.10".to_string())
    }
}

pub async fn run_server(args: CliArgs) {
    debug!("run_server: args: {:?}", args);
    debug!(
        "run_server: starting SmarterTV v{}",
        env!("CARGO_PKG_VERSION")
    );

    // resolving channel list
    let mut config = match &args.channels {
        Some(path) => Config::load_sources(path.clone()),
        None => Config::load_sources_from_string(default_sources()),
    };
    debug!("loaded {} channel sets", config.channel_set_names.len());

    // resolving cover image
    // (we need a real file for MPV (and for the HTTP handler that serves it);
    // if the user supplied a path we use it, otherwise we write the embedded
    // PNG to a temporary file that lives for the duration of the process)
    let cover_path = if let Some(ref p) = args.cover {
        // user provided path
        p.clone()
    } else {
        // create a temp file for the embedded cover in the OS temp directory
        let mut temp_path = std::env::temp_dir();
        temp_path.push("smartertv_cover.png");
        std::fs::write(&temp_path, default_cover())
            .expect("failed to write embedded cover to temp file");
        temp_path.to_string_lossy().into_owned()
    };

    // resolve listen address
    let addr_str = args
        .addr
        .clone()
        .or_else(|| default_addr())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    if !args.local.is_empty() {
        let video_files = crate::scanner::scan_for_video_files(&args.local);
        if !video_files.is_empty() {
            if let Some(video_set_index) =
                config.channel_set_names.iter().position(|n| n == "Video")
            {
                config.channels[video_set_index].extend(video_files);
                debug!(
                    "added {} local video files to \"Video\" channel set",
                    config.channels[video_set_index].len()
                );
            }
        } else {
            debug!("no video files found in specified local directory");
        }
    }
    debug!("run_server: config: {config:?}");

    // build application state
    let state = ::std::sync::Arc::new(tokio::sync::Mutex::new(AppState::new(
        config.clone(),
        // for HTTP handler we store the path to the cover file
        // (MPV already receives it via the command line; the HTTP endpoint
        // serves the same file)
        cover_path.clone(),
        args.socket.clone(),
        args.local.clone(),
    )));

    // Android-specific initialisation: playback lives in the Java Activity
    // (VideoView + MediaPlayer), not in MPV - so instead of spawning mpv we
    // show the splash title and start playing the first channel
    #[cfg(feature = "android")]
    {
        // expose failed_urls to the JNI reporter so Java-side playback
        // failures (VideoView/mpv) are skipped by channel navigation
        {
            let st = state.lock().await;
            crate::android::register_failed_urls(st.failed_urls.clone());
        }

        // initialize volume from the system music stream
        if let Ok(vol) = crate::android::get_volume_percent().await {
            let mut st = state.lock().await;
            st.volume = vol.clamp(0, 100) as u8;
            debug!(
                "initialized Android volume from system stream: {}",
                st.volume
            );
        }

        // show splash text with app name and version
        let splash_msg = format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        {
            let mut st = state.lock().await;
            let _ = st
                .send_mpv_command(vec!["show-text", &splash_msg, "2000"])
                .await;
        }

        // wait for version message to finish before showing Control Panel hint
        tokio::time::sleep(Duration::from_millis(2200)).await;

        // additional hint directing users to Control Panel web UI
        let control_panel_msg = format!("Please use SmarterTV Control Panel now...");
        {
            let mut st = state.lock().await;
            let _ = st
                .send_mpv_command(vec!["show-text", &control_panel_msg, "5000"])
                .await;
        }

        // auto-play the first channel of first set -
        // the Android equivalent of what mpv does on desktop
        if let Some((url, name)) = config.channels.first().and_then(|set| set.first()).cloned() {
            debug!("auto-playing first channel on Android: {name}");
            play_channel(&state, 0, 0).await;
        } else {
            debug!("no channels found in config: nothing to auto-play on Android");
        }
    }

    // desktop/SBC-specific initialisation
    #[cfg(not(feature = "android"))]
    {
        // clean old socket, launch MPV
        let _ = fs::remove_file(&args.socket);
        debug!("resolution: {:?}", get_resolution().unwrap());
        debug!("starting mpv");

        let mut mpv_cmd = tokio::process::Command::new("mpv");
        mpv_cmd.args([
            "--idle=yes",
            "--no-stop-screensaver",
            &format!("--input-ipc-server={}", args.socket),
            "--force-window",
            "--fullscreen",
            "--keep-open=always",
            // cover is a 1-frame "video": never let it EOF-pause
            "--image-display-duration=inf",
            &cover_path, // start with cover image as splash
        ]);

        mpv_cmd.spawn().expect("cannot start mpv");

        // show version splash on cover, then Control Panel hint, then auto-play
        let state_for_startup = state.clone();
        tokio::spawn(async move {
            // wait for MPV IPC socket to be ready (up to 5 seconds)
            let mpv_socket = {
                let st = state_for_startup.lock().await;
                st.mpv_socket.clone()
            };
            let mut ready = false;
            for _ in 0..50 {
                if std::path::Path::new(&mpv_socket).exists() {
                    ready = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }

            if !ready {
                debug!("mpv socket not ready after 5s, skipping startup sequence");
                return;
            }

            // version splash on cover
            {
                let mut st = state_for_startup.lock().await;
                let splash_msg =
                    format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                let _ = st
                    .send_mpv_command(vec!["show-text", &splash_msg, "2000"])
                    .await;
            }

            tokio::time::sleep(Duration::from_millis(2200)).await;

            // Control Panel hint
            {
                let mut st = state_for_startup.lock().await;
                let control_panel_msg = "Please use SmarterTV Control Panel now...";
                let _ = st
                    .send_mpv_command(vec!["show-text", control_panel_msg, "5000"])
                    .await;
            }

            // auto-play first channel after splash sequence (replaces cover image)
            tokio::time::sleep(Duration::from_secs(1)).await;
            {
                let mut st = state_for_startup.lock().await;
                if !st.config.channels.is_empty() && !st.config.channels[0].is_empty() {
                    let (url, name) = st.config.channels[0][0].clone();
                    st.play_file_name = name.clone();
                    let _ = st.send_mpv_command(vec!["loadfile", &url, "replace"]).await;
                    let _ = st.send_mpv_command(vec!["set", "pause", "no"]).await;
                    debug!("auto-playing first channel on Desktop: {name}");
                } else {
                    debug!("no channels found in config: nothing to auto-play on Desktop");
                }
            }
        });
    }

    // start HTTP server
    let routes = handlers::routes::routes(state);
    let ip_addr: IpAddr = addr_str.parse().expect("failed to parse listen address");
    debug!("web server is listening on {}:{}", ip_addr, args.port);
    warp::serve(routes).run((ip_addr, args.port)).await;
}

// plays the channel at `set_index`/`channel_index` and updates `AppState`
// accordingly; used by Android startup path, where MPV is absent and
// actual playback is delegated to Java `VideoView`
#[cfg(feature = "android")]
async fn play_channel(
    state: &std::sync::Arc<tokio::sync::Mutex<AppState>>,
    set_index: usize,
    channel_index: usize,
) {
    let (url, name) = {
        let mut app_state = state.lock().await;

        let Some(channel) = app_state
            .config
            .channels
            .get(set_index)
            .and_then(|set| set.get(channel_index))
            .cloned()
        else {
            app_state.player_state = crate::state::PlayerState::Stopped;
            debug!("play_channel: no channel at set {set_index}, index {channel_index}");
            return;
        };

        // indexes and file name must be set before the "loadfile" command,
        // so the Android backend can resolve the channel title
        app_state.set_index = set_index;
        app_state.channel_index = channel_index;
        app_state.play_file_name = channel.1.clone();
        channel
    };

    // loadfile also bumps skip_pause_until and sets PlayerState::Playing
    if let Err(e) = state
        .lock()
        .await
        .send_mpv_command(vec!["loadfile", &url, "replace"])
        .await
    {
        log::error!("play_channel: failed to start playback of {url}: {e}");
        return;
    }

    debug!("play_channel: playing {name} (set {set_index}, index {channel_index})");
}
