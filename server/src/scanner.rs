// Recursive scanning directories for local video files used by "Video" channel set

use std::fs;

// recursively scans `dir` for video files and returns `(path, name)` pairs
// (name is the file stem (without extension), used as channel label in "Video" channel set)
pub fn scan_for_video_files(dir: &str) -> Vec<(String, String)> {
    let mut video_files = Vec::new();
    let video_extensions = ["mp4", "mkv", "avi", "mov", "webm", "mpeg"];

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let mut path = entry.path();

            // symlinks
            if path.is_symlink() {
                if let Ok(target) = fs::read_link(&path) {
                    if let Some(ext) = target.extension().and_then(|s| s.to_str()) {
                        if video_extensions.contains(&ext.to_lowercase().as_str()) {
                            let name = target
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("unknown")
                                .to_string();
                            path = fs::canonicalize(path.clone()).unwrap_or_else(|_| path);
                            video_files.push((path.to_string_lossy().into_owned(), name));
                        }
                    }
                }
            }
            // regular files
            else if path.is_file() {
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if video_extensions.contains(&ext.to_lowercase().as_str()) {
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown")
                            .to_string();
                        video_files.push((path.to_string_lossy().into_owned(), name));
                    }
                }
            }
            // recurse into directories
            else if path.is_dir() {
                video_files.extend(scan_for_video_files(&path.to_string_lossy().into_owned()));
            }
        }
    }

    video_files
}
