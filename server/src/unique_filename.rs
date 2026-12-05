// Getting unique available file name

use std::path::{Path, PathBuf};

pub fn next_available_filename(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }

    let parent = path.parent().unwrap_or(Path::new("."));
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    for i in 1.. {
        let candidate = if extension.is_empty() {
            parent.join(format!("{stem}{i}"))
        } else {
            parent.join(format!("{stem}{i}.{extension}"))
        };

        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!("infinite iterator exhausted");
}
