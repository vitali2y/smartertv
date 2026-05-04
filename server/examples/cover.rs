// cargo r --example cover

use libmpv::Mpv;
use std::{env::temp_dir, process::Command, sync::OnceLock};

static SUB_FILE: OnceLock<std::path::PathBuf> = OnceLock::new();

#[derive(Debug)]
struct Resolution {
    width: u32,
    height: u32,
}

pub struct Cover {
    mpv: Mpv,
    w: u32,
    h: u32,
}

impl Cover {
    /// creating a full-screen cover window
    pub fn new(mpv: Mpv, bg_path: &str) -> Result<Self, libmpv::Error> {
        let r = get_resolution().unwrap();
        let (w, h) = (r.width, r.height);

        mpv.set_property("vo", "gpu")?;
        mpv.set_property("keep-open", "yes")?;
        mpv.set_property("loop-file", "inf")?;
        mpv.set_property("pause", false)?;
        mpv.set_property("force-window", "immediate")?;
        mpv.set_property("geometry", format!("{w}x{h}+0+0"))?; // exact size, no flash
        // mpv.set_property("geometry", "100%:100%")?; // open as fullscreen

        // let pic_h = h * 2 / 3;
        let pic_h = h * 4 / 7;
        let filter = format!(
            "scale=-2:{pic_h}:flags=lanczos,\
             pad={w}:{h}:(ow-iw)/2:0:color=#ffd380"
        );
        mpv.set_property("vf", filter)?;

        mpv.command("loadfile", &[bg_path])?;
        std::thread::sleep(std::time::Duration::from_millis(200));

        Ok(Cover { mpv, w, h })
    }

    pub fn draw_text(&self, text: &str) -> Result<(), libmpv::Error> {
        let path = SUB_FILE.get_or_init(|| temp_dir().join("stv.ass"));

        std::fs::write(
            path,
            format!(
                "[Script Info]
    Title: stv
    ScriptType: v4.00+
    PlayResX: {}
    PlayResY: {}
    [V4+ Styles]
    Format: Name,Fontname,Fontsize,PrimaryColour,Alignment,MarginL,MarginR,MarginV
    Style: Default,Arial,64,&H00000000,2,0,0,400
    [Events]
    Format: Layer,Start,End,Style,Text
    Dialogue: 0,0:00:00.00,9:59:59.99,Default,{text}\n",
                self.w, self.h
            ),
        )
        .unwrap();

        let _ = self.mpv.command("sub-remove", &[]);
        self.mpv.set_property("sub-visibility", true)?;
        self.mpv.command("sub-add", &[path.to_str().unwrap()])?;
        Ok(())
    }
}

fn get_resolution() -> Result<Resolution, Box<dyn std::error::Error>> {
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
                    // check if there's a '+' after (indicating position info)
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mpv = Mpv::new()?;
    let cover = Cover::new(mpv, "./assets/smartertv_512.png")?;
    cover.draw_text("Writing...")?;
    std::thread::park();
    Ok(())
}
