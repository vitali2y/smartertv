// AppState manages state

use std::path::Path;
use tokio::{net::UnixStream, time::Duration};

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
}

impl AppState {
    pub fn new(config: Config, cover: String, mpv_socket: String) -> Self {
        let cover_path = cover.clone();
        let socket_path = mpv_socket.clone();

        let app_state = Self {
            config,
            cover_path: cover,
            mpv_socket,
            volume: 50,
            set_index: 0,
            channel_index: 0,
            player_state: PlayerState::Stopped,
        };

        // spawning a background task to listen for MPV errors and restore cover
        tokio::spawn(async move {
            // wait a bit for MPV to create the socket
            tokio::time::sleep(Duration::from_secs(3)).await;
            if let Ok(mut stream) = UnixStream::connect(&socket_path).await {
                use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

                // enable idle events so MPV sends us "end-file" events
                let enable_cmd =
                    "{\"command\": [\"observe_property\", 1, \"idle-active\"]}\n".to_string();
                let _ = stream.write_all(enable_cmd.as_bytes()).await;

                let (reader, mut writer) = stream.split();
                let mut lines = BufReader::new(reader).lines();

                // listen for end-file error events
                while let Ok(Some(line)) = lines.next_line().await {
                    if line.contains("\"event\":\"end-file\"")
                        && line.contains("\"reason\":\"error\"")
                    {
                        log::warn!("MPV playback failed, restoring cover image...");
                        let cover_cmd = format!(
                            "{{\"command\": [\"loadfile\", \"{}\", \"replace\"]}}\n",
                            cover_path
                        );
                        let _ = writer.write_all(cover_cmd.as_bytes()).await;
                        let _ = writer.flush().await;
                    }
                }
            }
        });

        app_state
    }

    // helper to send commands to MPV via IPC
    pub async fn send_mpv_command(&self, command: Vec<&str>) -> anyhow::Result<()> {
        let socket = Path::new(&self.mpv_socket);
        if !socket.exists() {
            anyhow::bail!("MPV IPC Socket not found");
        }
        let mut stream = UnixStream::connect(socket).await?;
        let cmd_json = serde_json::json!({
            "command": command
        })
        .to_string()
            + "\n";
        tokio::io::AsyncWriteExt::write_all(&mut stream, cmd_json.as_bytes()).await?;
        Ok(())
    }
}
