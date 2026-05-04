// Minimal Rust example — control mpv via its IPC socket

// This spawns mpv with an IPC socket and sends JSON commands to play, pause, seek, and query time. It works on Unix-like systems
// with a Unix domain socket; on Windows use a named pipe variant.

// mpv accepts commands like ["loadfile", PATH], ["cycle", "pause"], ["seek", N, "relative"], ["get_property","time-pos"].
// Replace Unix domain socket usage with a Windows named pipe client if on Windows.
// This requires the mpv binary; mpv itself uses ffmpeg/libav internally.

use serde_json::json;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::{Child, Command};
use std::thread;
use std::time::Duration;

fn spawn_mpv_with_ipc(socket_path: &str, file: &str) -> Child {
    Command::new("mpv")
        .arg("--idle=yes")
        .arg(format!("--input-ipc-server={}", socket_path))
        .arg(file)
        .spawn()
        .expect("failed to spawn mpv")
}

fn send_command(mut stream: &UnixStream, cmd: serde_json::Value) {
    let s = cmd.to_string() + "\n";
    stream.write_all(s.as_bytes()).expect("write failed");
}

fn recv_one(mut stream: &UnixStream) -> String {
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok();
    buf
}

fn main() {
    let socket = "/tmp/mpv-ipc.sock";
    let file = "/path/to/video.mp4";

    // 1) spawn mpv
    let _child = spawn_mpv_with_ipc(socket, file);

    // 2) wait for mpv to create the socket
    thread::sleep(Duration::from_millis(200));

    // 3) connect to IPC socket
    let stream = UnixStream::connect(socket).expect("connect failed");

    // Play (loadfile)
    send_command(&stream, json!({"command": ["loadfile", file]}));

    // Pause toggle
    send_command(&stream, json!({"command": ["cycle", "pause"]}));

    // Seek +10 seconds
    send_command(&stream, json!({"command": ["seek", 10, "relative"]}));

    // Seek -5 seconds
    send_command(&stream, json!({"command": ["seek", -5, "relative"]}));

    // Query current playback position (time-pos)
    send_command(&stream, json!({"command": ["get_property", "time-pos"]}));

    // Read response(s) (simple)
    thread::sleep(Duration::from_millis(100));
    let reply = recv_one(&stream);
    println!("mpv reply: {}", reply);
}
