use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};
use thiserror::Error;
use ts_rs::TS;
use utoipa::ToSchema;

#[derive(Debug, Deserialize)]
struct TomlSources(HashMap<String, TomlGroup>);

#[derive(Debug, Deserialize)]
struct TomlGroup {
    urls: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parsing error: {0}")]
    Toml(#[from] toml::de::Error),
}

#[derive(Debug, Clone, Serialize, ToSchema, TS)]
pub struct Config {
    pub version: String,
    /// 2D array of channels: channels[set_index][channel_index]
    pub channels: Vec<Vec<String>>,
    /// Names of the channel sets (e.g. ["local", "english", "nature"])
    pub channel_set_names: Vec<String>,
}

impl Config {
    pub fn load_sources(source_file: String) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(source_file);
        let toml_content = std::fs::read_to_string(path).expect("failed to read sources file");
        let parsed: TomlSources = toml::from_str(&toml_content).expect("cannot read channels");

        // preserving the order from TOML file naturally
        let mut channel_set_names = Vec::new();
        let mut channels = Vec::new();

        for (name, group) in parsed.0 {
            channel_set_names.push(name);
            channels.push(group.urls);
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
