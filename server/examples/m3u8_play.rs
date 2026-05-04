//
// Util for playing .m3u8
//

use std::{
    error::Error,
    process::{Command, exit},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <m3u8_url>", args[0]);
        exit(1);
    }

    Command::new("mpv")
        .args(&[
            "--fs",                        // fullscreen
            "--cache=yes",                 // enable cache
            "--cache-secs=30",             // buffer 30 seconds
            "--demuxer-max-bytes=20M",     // larger memory buffer
            "--demuxer-readahead-secs=60", // extended pre-fetch
            "--vd-lavc-threads=4",         // parallel decoding
            "--hwdec=auto-safe",           // safe hardware acceleration
            "--no-correct-pts",            // better HLS compatibility
            &args[1],                      // M3U8 URL
        ])
        .status()?;

    Ok(())
}
