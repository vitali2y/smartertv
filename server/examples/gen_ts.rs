//
// Generates bindings/types.d.ts file for further usage on the client-side
//
// cargo r --example gen_ts
//

use std::{fs::File, io::Write};
use ts_rs::TS;

// Excluding get_resolution() bindings when feature `android` is active
use smartertv::{
    config::Config,
    openapi::{
        DownloadParams, NavigationParams, PauseParams, PlayParams, SeekParams, SetParams,
        VolumeParams,
    },
};

#[cfg(not(feature = "android"))]
use smartertv::Resolution;

fn main() {
    let tgt = "../common/bindings/types.d.ts";
    let mut file = File::create(tgt).expect("failed to create types file");
    let cfg = ts_rs::Config::default();

    #[cfg(not(feature = "android"))]
    writeln!(file, "{}\n", Resolution::decl(&cfg)).expect("failed to write Resolution");

    writeln!(file, "{}\n", Config::decl(&cfg)).expect("failed to write Config");
    writeln!(file, "{}\n", NavigationParams::decl(&cfg)).expect("failed to write NavigationParams");
    writeln!(file, "{}\n", SetParams::decl(&cfg)).expect("failed to write SetParams");
    writeln!(file, "{}\n", PauseParams::decl(&cfg)).expect("failed to write PauseParams");
    writeln!(file, "{}\n", PlayParams::decl(&cfg)).expect("failed to write PlayParams");
    writeln!(file, "{}\n", DownloadParams::decl(&cfg)).expect("failed to write DownloadParams");
    writeln!(file, "{}\n", SeekParams::decl(&cfg)).expect("failed to write SeekParams");
    writeln!(file, "{}\n", VolumeParams::decl(&cfg)).expect("failed to write VolumeParams");

    println!("TypeScript definitions {tgt} file is generated");
}
