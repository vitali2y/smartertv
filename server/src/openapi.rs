// utoipa::OpenApi definition (ApiDoc) registering all paths, param/schema structs,
// info, and default server URL

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::{IntoParams, OpenApi, ToSchema};

use crate::config::Config;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::get_config,
        crate::handlers::play,
        crate::handlers::download,
        crate::handlers::pause,
        crate::handlers::set_volume,
        crate::handlers::seek,
        crate::handlers::change_set,
        crate::handlers::change_channel
    ),
    components(schemas(
        Config,
        PlayParams,
        DownloadParams,
        PauseParams,
        VolumeParams,
        SeekParams,
        SetParams,
        NavigationParams,
        ApiResponse,
    )),
    info(
        title = env!("CARGO_PKG_NAME").to_string(),
        description = env!("CARGO_PKG_DESCRIPTION").to_string(),
        version = env!("CARGO_PKG_VERSION").to_string(),
        contact(name = "Vi+", email = "vitaliyy@gmail.com")
    ),
    servers((url = "http://192.168.10.10:55025", description = "Local SmarterTV server"))
)]
pub struct ApiDoc;

/// Parameters for /play endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct PlayParams {
    /// Optional file name to display on the screen while playing
    #[param(example = "tututu.mpeg")]
    pub file_name: Option<String>,
}

/// Parameters for /download endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct DownloadParams {
    /// Optional file name (w/o extension) for the downloaded video
    #[param(example = "tututu")]
    pub file_name: Option<String>,
}

/// Parameters for /pause endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct PauseParams {
    /// Pause state: 0 to pause, 1 to unpause
    #[param(example = 0)]
    pub pause: Option<i32>,
}

/// Parameters for /volume endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct VolumeParams {
    /// Volume direction (1 = +10, 0 = -10)
    #[param(example = 1)]
    pub volume: Option<i32>,
}

/// Parameters for /seek endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct SeekParams {
    /// Seek direction (1 = +10s, 0 = -10s)
    #[param(example = 1)]
    pub seek: Option<i32>,
}

/// Parameters for /set endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct SetParams {
    /// Channel set navigation direction (1 = next channel set, 0 = prev channel set)
    #[param(example = 1)]
    pub direction: Option<i32>,
}

/// Parameters for /navigation endpoint
#[derive(Serialize, Deserialize, IntoParams, ToSchema, TS)]
#[into_params(parameter_in = Query)]
pub struct NavigationParams {
    /// Channel navigation direction (1 = next channel, 0 = prev channel)
    #[param(example = 1)]
    pub direction: Option<i32>,
}

/// Standard API response
#[derive(Serialize, Deserialize, ToSchema)]
pub struct ApiResponse {
    /// Response code (0 = success)
    #[schema(example = 0)]
    pub code: Option<i32>,
}
