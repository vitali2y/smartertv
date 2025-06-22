use reqwest::blocking::Client;
use std::{error::Error, fs::File, io::Write, time::Duration};
use url::Url;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <m3u8_url>", args[0]);
        std::process::exit(1);
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()?;

    let playlist_url = Url::parse(&args[1])?;
    let base_url = playlist_url.join("./")?;
    let playlist = client.get(playlist_url.as_str()).send()?.text()?;
    let mut output = File::create("output.mp4")?;

    for (i, line) in playlist.lines().enumerate() {
        if line.starts_with("https://") || line.ends_with(".ts") {
            let segment_url = if line.starts_with("http") {
                line.to_string()
            } else {
                base_url.join(line)?.to_string()
            };

            println!("downloading segment {}: {}", i + 1, segment_url);
            let bytes = client.get(&segment_url).send()?.bytes()?;
            output.write_all(&bytes)?;
        }
    }

    println!("download complete, saved as output.mp4");
    Ok(())
}
