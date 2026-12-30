// Managing shared runtime states + MPV IPC command sending

use log::{debug, error, warn};
use std::{
    collections::HashMap,
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Instant,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    {net::UnixStream, time::Duration},
};

#[cfg(feature = "android")]
use crate::android::get_volume_percent;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub enum PlayerState {
    Playing,
    Paused,
    Stopped,
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub config: Config,
    pub cover_path: String,
    pub mpv_socket: String,
    pub volume: u8,
    pub set_index: usize,
    pub channel_index: usize,
    pub player_state: PlayerState,
    pub download_dir: String,
    pub skip_pause_until: Option<Instant>,
    pub play_file_name: String,
    pub download_file_name: String,
    pub playback_positions: HashMap<String, u64>,
    pub current_playing_url: Arc<Mutex<Option<String>>>,
    pub current_playing_name: Arc<Mutex<Option<String>>>,
    pub failed_urls: Arc<Mutex<HashSet<String>>>,
}

#[cfg(not(feature = "android"))]
impl AppState {
    pub fn new(config: Config, cover: String, mpv_socket: String, local_dir: String) -> Self {
        let download_dir = if local_dir.is_empty() {
            ".".to_string() // default download and local video files dir
        } else {
            local_dir
        };

        let socket_path = mpv_socket.clone();
        let cover_path = cover.clone();

        let app_state = Self {
            config,
            cover_path: cover_path.clone(),
            mpv_socket,
            volume: 50,
            set_index: 0,
            channel_index: 0,
            player_state: PlayerState::Stopped,
            download_dir,
            skip_pause_until: None,
            play_file_name: String::new(),
            download_file_name: String::new(),
            playback_positions: HashMap::new(),
            current_playing_url: Arc::new(Mutex::new(None)),
            current_playing_name: Arc::new(Mutex::new(None)),
            failed_urls: Arc::new(Mutex::new(HashSet::new())),
        };

        let cover_path_clone = cover_path.clone();
        let socket_path_clone = socket_path.clone();
        let current_playing_url_clone = app_state.current_playing_url.clone();
        let current_playing_name_clone = app_state.current_playing_name.clone();
        let failed_urls_clone = app_state.failed_urls.clone();
        tokio::spawn(async move {
            // wait for mpv IPC socket (up to 5s), retrying instead of one-shot
            let mut connected = None;
            for _ in 0..50 {
                if let Ok(s) = UnixStream::connect(&socket_path_clone).await {
                    connected = Some(s);
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if let Some(mut stream) = connected {
                use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

                let enable_cmd =
                    serde_json::json!({ "command": ["observe_property", 1, "idle-active"] })
                        .to_string()
                        + "\n";

                let _ = stream.write_all(enable_cmd.as_bytes()).await;
                let _ = stream.flush().await;

                let (reader, mut writer) = stream.into_split();
                let mut lines = BufReader::new(reader).lines();

                while let Ok(Some(line)) = lines.next_line().await {
                    if line.contains("\"event\":\"end-file\"")
                        && line.contains("\"reason\":\"error\"")
                    {
                        error!("mpv playback failed, restoring cover image");

                        // track failed URL so it gets ignored until server restart
                        let current_url = {
                            let guard = current_playing_url_clone.lock().unwrap();
                            guard.clone()
                        };
                        let current_name = {
                            let guard = current_playing_name_clone.lock().unwrap();
                            guard.clone()
                        };
                        if let Some(failed_url) = &current_url {
                            let mut failed_urls_guard = failed_urls_clone.lock().unwrap();
                            failed_urls_guard.insert(failed_url.clone());
                            error!(
                                "added {failed_url} to failed URLs - ignored until server restart"
                            );
                        }

                        let cover_cmd = serde_json::json!({
                            "command": ["loadfile", cover_path_clone, "replace"]
                        })
                        .to_string()
                            + "\n";

                        let _ = writer.write_all(cover_cmd.as_bytes()).await;
                        let _ = writer.flush().await;

                        // one-shot failure OSD over the restored cover: channel name
                        // if known, otherwise URL
                        let display = current_name
                            .or(current_url)
                            .unwrap_or_else(|| "stream".to_string());
                        let fail_msg =
                            format!("Failed to play {display} - ignored until server restart");
                        let text_cmd = serde_json::json!({
                            "command": ["show-text", fail_msg, "5000"]
                        })
                        .to_string()
                            + "\n";

                        let _ = writer.write_all(text_cmd.as_bytes()).await;
                        let _ = writer.flush().await;
                    }
                }
            }
        });

        app_state
    }

    async fn get_mpv_position_ms(&self) -> anyhow::Result<u64> {
        let socket = std::path::Path::new(&self.mpv_socket);
        if !socket.exists() {
            anyhow::bail!("mpv IPC socket not found");
        }
        let mut stream = UnixStream::connect(socket).await?;
        let cmd = "{\"command\":[\"get_property\",\"time-pos\"]}\n";
        stream.write_all(cmd.as_bytes()).await?;
        stream.flush().await?;
        let (reader, _) = stream.into_split();
        let mut lines = BufReader::new(reader).lines();
        if let Ok(Some(line)) = lines.next_line().await {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(data) = val.get("data").and_then(|d| d.as_f64()) {
                    return Ok(data as u64);
                }
            }
        }
        Ok(0)
    }

    pub async fn send_mpv_command(&mut self, command: Vec<&str>) -> anyhow::Result<()> {
        debug!(
            "send_mpv_command: skip_pause_until: skip_pause_until: {:?}, failed_urls: {:?}, current_playing_url: {:?}",
            self.skip_pause_until, self.failed_urls, self.current_playing_url,
        );

        // position tracking: save/restore only for "Video" channel set
        // (set_index == 2, local files); skip online streams in other sets
        if let ["loadfile", url, ..] = command.clone().as_slice() {
            let is_video_set = self.set_index == 2;

            // save position of currently playing video before switching
            if is_video_set {
                let prev_url = {
                    let guard = self.current_playing_url.lock().unwrap();
                    guard.clone()
                };
                if let Some(prev_url) = prev_url {
                    if let Ok(pos_ms) = self.get_mpv_position_ms().await {
                        self.playback_positions.insert(prev_url.clone(), pos_ms);
                        debug!("saved position {}ms for {}", pos_ms, prev_url);
                    }
                }
            }

            *self.current_playing_url.lock().unwrap() = Some(url.to_string());
            *self.current_playing_name.lock().unwrap() = (!self.play_file_name.trim().is_empty())
                .then(|| self.play_file_name.trim().to_string());
            let restore_pos = if is_video_set {
                self.playback_positions.get(*url).copied()
            } else {
                None
            };

            self.skip_pause_until = Some(Instant::now() + Duration::from_secs(3));
            self.player_state = PlayerState::Playing;

            let socket = std::path::Path::new(&self.mpv_socket);
            if !socket.exists() {
                anyhow::bail!("mpv IPC socket not found");
            }

            use tokio::io::AsyncWriteExt;
            let mut stream = UnixStream::connect(socket).await?;

            // send loadfile normally (MPV IPC doesn't accept an options object as
            // the 4th argument: only url + flags string like "replace")
            let cmd_json = serde_json::json!({ "command": command }).to_string() + "\n";
            stream.write_all(cmd_json.as_bytes()).await?;
            stream.flush().await?;

            // restore saved position: wait briefly for MPV to start loading the
            // new file, then seek to the saved position; separate seek command
            // sent immediately after loadfile arrives before MPV is ready and is lost
            if let Some(pos_ms) = restore_pos {
                tokio::time::sleep(Duration::from_millis(300)).await;
                let seek_cmd = serde_json::json!({ "command": ["seek", pos_ms, "absolute"] })
                    .to_string()
                    + "\n";
                if let Ok(mut seek_stream) = UnixStream::connect(socket).await {
                    use tokio::io::AsyncWriteExt;
                    let _ = seek_stream.write_all(seek_cmd.as_bytes()).await;
                    let _ = seek_stream.flush().await;
                }
                debug!("restored position {}ms for {}", pos_ms, url);
            }

            return Ok(());
        }

        if let ["set", "pause", pause_value] = command.as_slice() {
            // grace period only suppresses *pauses*; an explicit resume must
            // always pass (it was swallowing the startup auto-play "pause no")
            if *pause_value == "yes" {
                if let Some(until) = self.skip_pause_until {
                    if Instant::now() < until {
                        debug!("ignoring pause command during channel-switch grace period");
                        return Ok(());
                    }
                }
            }

            self.player_state = if *pause_value == "yes" {
                PlayerState::Paused
            } else {
                PlayerState::Playing
            };
        }

        // OK-button toggle: mpv flips its own state via `cycle pause`,
        // we mirror it here; falls through to the generic send below
        if let ["cycle", "pause"] = command.as_slice() {
            self.player_state = match self.player_state {
                PlayerState::Playing => PlayerState::Paused,
                _ => PlayerState::Playing,
            };
        }

        let socket = std::path::Path::new(&self.mpv_socket);
        if !socket.exists() {
            anyhow::bail!("mpv IPC socket not found");
        }

        use tokio::io::AsyncWriteExt;

        let mut stream = UnixStream::connect(socket).await?;
        let cmd_json = serde_json::json!({ "command": command }).to_string() + "\n";
        stream.write_all(cmd_json.as_bytes()).await?;
        stream.flush().await?;

        Ok(())
    }
}

#[cfg(feature = "android")]
impl AppState {
    pub fn new(config: Config, cover: String, mpv_socket: String, local_dir: String) -> Self {
        let download_dir = if local_dir.is_empty() {
            "/sdcard/Movies".to_string() // default download directory
        } else {
            local_dir
        };

        Self {
            config,
            cover_path: cover,
            mpv_socket,
            volume: 50,
            set_index: 0,
            channel_index: 0,
            player_state: PlayerState::Stopped,
            download_dir,
            skip_pause_until: None,
            play_file_name: String::new(), // TODO: deprecated?
            download_file_name: String::new(),
            playback_positions: HashMap::new(),
            current_playing_url: Arc::new(Mutex::new(None)),
            current_playing_name: Arc::new(Mutex::new(None)),
            failed_urls: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub async fn send_mpv_command(&mut self, command: Vec<&str>) -> anyhow::Result<()> {
        debug!(
            "send_mpv_command: skip_pause_until: {:?}",
            self.skip_pause_until
        );
        debug!("send_android_command: command: {:?}", command);

        match command.as_slice() {
            ["loadfile", url, ..] => {
                self.skip_pause_until = Some(Instant::now() + Duration::from_secs(3));
                self.player_state = PlayerState::Playing;

                let is_video_set = self.set_index == 2;

                // save position of currently playing video before switching
                if is_video_set {
                    let prev_url = {
                        let guard = self.current_playing_url.lock().unwrap();
                        guard.clone()
                    };
                    if let Some(prev_url) = prev_url {
                        match crate::android::get_position().await {
                            Ok(pos_ms) => {
                                self.playback_positions.insert(prev_url.clone(), pos_ms);
                                debug!("saved position {}ms for {}", pos_ms, prev_url);
                            }
                            Err(e) => debug!("failed to get current position: {e}"),
                        }
                    }
                }

                *self.current_playing_url.lock().unwrap() = Some(url.to_string());
                let restore_pos = if is_video_set {
                    self.playback_positions.get(*url).copied()
                } else {
                    None
                };

                let title = if self.play_file_name.trim().is_empty() {
                    self.config
                        .channels
                        .get(self.set_index)
                        .and_then(|set| set.get(self.channel_index))
                        .map(|(_, name)| name.trim())
                        .filter(|name| !name.is_empty())
                } else {
                    Some(self.play_file_name.trim())
                };

                crate::android::am_start_url_with_title(url, title).await?;

                // restore saved position for this URL (best-effort; VideoView applies
                // seekTo once the media is prepared)
                if let Some(pos_ms) = restore_pos {
                    let _ = crate::android::seek_to(pos_ms).await;
                    debug!("restored position {}ms for {}", pos_ms, url);
                }

                Ok(())
            }

            ["set", "pause", pause_value] => {
                // grace period only suppresses *pauses*, never an explicit resume
                if *pause_value == "yes" {
                    if let Some(until) = self.skip_pause_until {
                        if Instant::now() < until {
                            debug!("ignoring pause command during channel-switch grace period");
                            return Ok(());
                        }
                    }
                }

                match *pause_value {
                    "yes" => {
                        self.player_state = PlayerState::Paused;
                        crate::android::set_pause(true).await?;
                    }
                    "no" => {
                        self.player_state = PlayerState::Playing;
                        crate::android::set_pause(false).await?;
                    }
                    other => {
                        warn!("unsupported pause value on Android: {}", other);
                    }
                }
                Ok(())
            }

            ["cycle", "pause"] => {
                let paused = self.player_state == PlayerState::Playing;
                self.player_state = if paused {
                    PlayerState::Paused
                } else {
                    PlayerState::Playing
                };
                crate::android::set_pause(paused).await?;
                Ok(())
            }

            ["seek", amount, "relative"] => {
                let seconds = amount.parse::<i32>().unwrap_or(0);
                crate::android::seek_relative(seconds).await?;
                Ok(())
            }

            ["set", "volume", val_str] => {
                let target: u8 = val_str.parse().unwrap_or(self.volume).min(100);
                self.volume = target;
                crate::android::set_volume_percent(self.volume as i32).await?;
                Ok(())
            }

            ["show-text", text, duration] => {
                debug!(
                    "send_android_command: show-text: text={:?}, duration={:?}",
                    text, duration
                );
                let duration_ms: i32 = duration.parse().unwrap_or(0);
                crate::android::show_text(text, duration_ms).await?;
                Ok(())
            }

            _ => {
                warn!("unsupported Android command: {:?}", command);
                Ok(())
            }
        }
    }
}
