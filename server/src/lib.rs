use std::process::Command;
use ts_rs::TS;

#[derive(argh::FromArgs)]
/// SmarterTV makes any non smart TV smarter
pub struct CliArgs {
    /// show version
    #[argh(switch, short = 'V')]
    pub version: bool,

    /// IP address (default: 192.168.10.10)
    #[argh(option, default = "\"192.168.10.10\".to_string()")]
    pub addr: String,

    /// IP port (default: 55025)
    #[argh(option, default = "55025")]
    pub port: u16,

    /// path to cover image (default: ./assets/smartertv_512.png)
    #[argh(option, default = "\"./assets/smartertv_512.png\".to_string()")]
    pub cover: String,

    /// path to .m3u8 channels list file (default: sources.toml)
    #[argh(option, default = "\"sources.toml\".to_string()")]
    pub channels: String,

    /// path to the mpv ipc socket (default: /tmp/smartertv.sock)
    #[argh(option, default = "\"/tmp/smartertv.sock\".to_string()")]
    pub socket: String,
}

#[derive(Debug, TS)]
#[ts(export)]
pub struct Resolution {
    width: u32,
    height: u32,
}

pub fn get_resolution() -> Result<Resolution, Box<dyn std::error::Error>> {
    let output = Command::new("xrandr").output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    let mut res = Resolution {
        width: 1920,
        height: 1080,
    };

    for line in stdout.lines() {
        if line.contains(" connected") {
            let parts: Vec<&str> = line.split_whitespace().collect();

            // finding the part with resolution (format: WIDTHxHEIGHT+X+Y)
            for part in &parts {
                if let Some(_res_pos) = part.find('x') {
                    // checking if there's a '+' after (indicating position info)
                    let res_str = if let Some(plus_pos) = part.find('+') {
                        &part[..plus_pos]
                    } else {
                        part
                    };

                    // parse width and height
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

pub mod config;
pub mod handlers;
pub mod openapi;
pub mod state;
