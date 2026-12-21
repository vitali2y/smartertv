// HLS/m3u8 downloader
// (fetches segments concurrently, merges them, sniffs the container format, and
// saves to a non-colliding file name)

use anyhow::Result;
use futures::stream::{self, StreamExt};
use log::debug;
use reqwest::Client;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use tempfile::tempdir;
use tokio::sync::Semaphore;

use crate::unique_filename::next_available_filename;

async fn download_segment(
    client: Arc<Client>,
    semaphore: Arc<Semaphore>,
    base_url: &str,
    segment: &str,
) -> Result<Vec<u8>> {
    let _permit = semaphore.acquire().await?;
    let url = if segment.starts_with("http") {
        segment.to_string()
    } else {
        format!("{}{}", base_url, segment)
    };

    let bytes = client.get(&url).send().await?.bytes().await?.to_vec();
    Ok(bytes)
}

fn detect_video_format(file_path: &Path) -> Result<&'static str> {
    let mut file = File::open(file_path)?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header)?;

    if header.starts_with(b"\x00\x00\x00\x20ftyp") || header[4..12] == *b"ftypavc1" {
        Ok("mp4")
    } else if header.starts_with(b"RIFF") && &header[8..12] == b"AVI " {
        Ok("avi")
    } else if header.starts_with(b"\x1a\x45\xdf\xa3") {
        Ok("webm")
    } else if header.starts_with(b"\x47\x40") {
        Ok("mpeg")
    } else {
        Ok("ts")
    }
}

pub async fn download_m3u8(
    m3u8_url: &str,
    output_dir: &str,
    concurrency: usize,
    file_name: Option<&str>,
) -> anyhow::Result<std::path::PathBuf> {
    let client = Arc::new(Client::new());
    let semaphore = Arc::new(Semaphore::new(concurrency));

    let m3u8_content = client.get(m3u8_url).send().await?.text().await?;
    let base_url = m3u8_url.rsplit('/').skip(1).collect::<Vec<_>>().join("/") + "/";

    let segments: Vec<String> = m3u8_content
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(String::from)
        .collect();

    let temp_dir = tempdir()?;
    let temp_path = temp_dir.path().to_path_buf();

    debug!("found {} segments, downloading...", segments.len());

    let segment_futures = segments.into_iter().enumerate().map(|(i, segment)| {
        let client = Arc::clone(&client);
        let semaphore = Arc::clone(&semaphore);
        let base_url = base_url.clone();
        let filename = temp_path.join(format!("segment_{:05}.ts", i));

        async move {
            let bytes =
                download_segment_with_retry(client, semaphore, &base_url, &segment, 3).await?;
            let mut file = File::create(&filename)?;
            file.write_all(&bytes)?;
            Ok::<_, anyhow::Error>((i, filename))
        }
    });

    let mut stream = stream::iter(segment_futures).buffer_unordered(concurrency);

    let mut segment_files = BTreeMap::new();
    while let Some(result) = stream.next().await {
        let (i, filename) = result?;
        segment_files.insert(i, filename);
    }

    debug!("all segments downloaded, merging...");
    let merged_ts = temp_path.join("merged.ts");
    let mut output_file = File::create(&merged_ts)?;
    for (_, filename) in segment_files {
        let content = fs::read(filename)?;
        output_file.write_all(&content)?;
    }

    let format = detect_video_format(&merged_ts)?;
    let raw_base_name = file_name.unwrap_or("output");

    // sanitize filename to avoid spaces and special symbols
    let safe_base_name = crate::unique_filename::sanitize_filename(raw_base_name);

    let initial_output_filename =
        PathBuf::from(output_dir).join(format!("{safe_base_name}.{format}"));
    let output_filename = next_available_filename(&initial_output_filename);

    fs::copy(&merged_ts, &output_filename)?;
    debug!("saved to {}", output_filename.display());
    Ok(output_filename)
}

async fn download_segment_with_retry(
    client: Arc<Client>,
    semaphore: Arc<Semaphore>,
    base_url: &str,
    segment: &str,
    retries: usize,
) -> Result<Vec<u8>> {
    for attempt in 0..=retries {
        match download_segment(
            Arc::clone(&client),
            Arc::clone(&semaphore),
            base_url,
            segment,
        )
        .await
        {
            Ok(bytes) => return Ok(bytes),
            Err(e) if attempt == retries => {
                eprintln!("failed after {} retries: {}", retries, e);
                return Err(e);
            }
            Err(e) => {
                eprintln!("attempt {}/{} failed: {}", attempt + 1, retries, e);
                tokio::time::sleep(std::time::Duration::from_secs(1 << attempt)).await;
            }
        }
    }

    unreachable!()
}
