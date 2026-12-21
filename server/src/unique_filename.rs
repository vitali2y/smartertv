// Getting unique available file name

use std::path::{Path, PathBuf};

/// sanitizes filename by keeping only alphanumeric chars,
/// replacing spaces and special symbols with single hyphens,
/// and trimming edges
pub fn sanitize_filename(name: &str) -> String {
    let mut sanitized = String::new();
    let mut last_was_hyphen = false;

    for c in name.chars() {
        if c.is_alphanumeric() {
            sanitized.push(c);
            last_was_hyphen = false;
        } else if c.is_whitespace() || c == '-' || c == '_' {
            if !last_was_hyphen && !sanitized.is_empty() {
                sanitized.push('-');
                last_was_hyphen = true;
            }
        }
        // ignore other special characters (e.g., ':', '(', ')', etc)
    }

    let result = sanitized.trim_end_matches('-').to_string();
    if result.is_empty() {
        "output".to_string()
    } else {
        result
    }
}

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
            parent.join(format!("{stem}-{i}"))
        } else {
            parent.join(format!("{stem}-{i}.{extension}"))
        };
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!("infinite iterator exhausted");
}
