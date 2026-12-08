// Loading configuration

use log::debug;
use serde::Serialize;
use thiserror::Error;
use toml_edit::{DocumentMut, Item};
use ts_rs::TS;
use utoipa::ToSchema;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parsing error: {0}")]
    Toml(#[from] toml_edit::TomlError),
}

#[derive(Clone, Serialize, ToSchema, TS, Debug)]
pub struct Config {
    pub version: String,
    // 2D array of channels: channels[set_index][channel_index] as (url, name)
    pub channels: Vec<Vec<(String, String)>>,
    // Names of the channel sets (e.g. ["local", "english", "nature"])
    pub channel_set_names: Vec<String>,
}

impl Config {
    pub fn load_sources(source_file: String) -> Self {
        let toml_content = std::fs::read_to_string(source_file)
            .expect("failed to read 'sources.toml' file, trying embedded sources");
        Self::load_sources_from_string(&toml_content)
    }

    pub fn load_sources_from_string(toml_content: &str) -> Self {
        debug!("toml_content: {toml_content}");
        let doc = toml_content.parse::<DocumentMut>().expect("invalid TOML");

        let mut channel_set_names = Vec::new();
        let mut channels = Vec::new();

        // helper closure to clean comment string
        let extract_comment = |s: &str| -> String {
            s.trim()
                .strip_prefix('#')
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };

        for (key, item) in doc.iter() {
            if let Item::Table(table) = item {
                channel_set_names.push(key.to_string());
                let mut group_channels = Vec::new();

                if let Some(urls_item) = table.get("urls") {
                    if let Item::Value(value) = urls_item {
                        if let Some(arr) = value.as_array() {
                            let count = arr.len();

                            for i in 0..count {
                                let val = arr.get(i).unwrap();
                                let url = val.as_str().expect("expected a string URL").to_string();
                                let mut name = String::new();

                                // checking for inline comment (stored as prefix of the next item)
                                if i < count - 1 {
                                    if let Some(next_val) = arr.get(i + 1) {
                                        if let Some(prefix) =
                                            next_val.decor().prefix().and_then(|s| s.as_str())
                                        {
                                            // take the part before the newline
                                            if let Some(inline_part) = prefix.split('\n').next() {
                                                if inline_part.contains('#') {
                                                    name = extract_comment(inline_part);
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    // for the last item, check the array's trailing decor
                                    if let Some(trailing) = arr.trailing().as_str() {
                                        if let Some(inline_part) = trailing.split('\n').next() {
                                            if inline_part.contains('#') {
                                                name = extract_comment(inline_part);
                                            }
                                        }
                                    }
                                }

                                // fallback: checking for prefix comment (line above)
                                if name.is_empty() {
                                    if let Some(prefix) =
                                        val.decor().prefix().and_then(|s| s.as_str())
                                    {
                                        // checking parts after the first newline
                                        for part in prefix.split('\n').skip(1) {
                                            if part.contains('#') {
                                                name = extract_comment(part);
                                                break;
                                            }
                                        }
                                    }
                                }

                                group_channels.push((url, name));
                            }
                        }
                    }
                }
                channels.push(group_channels);
            }
        }

        // dynamically appending the "Video" set for intercepted URLs
        channel_set_names.push("Video".to_string());
        channels.push(Vec::new());

        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            channels,
            channel_set_names,
        }
    }
}

// impl fmt::Debug for Config {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         f.debug_struct("Config")
//             .field("version", &self.version)
//             .field(
//                 "channels",
//                 &format_args!("[[...]] ({} channels)", self.channels.len()),
//             )
//             .field(
//                 "channel_set_names",
//                 &format_args!("[...] ({} channel sets)", self.channel_set_names.len()),
//             )
//             .finish()
//     }
// }
