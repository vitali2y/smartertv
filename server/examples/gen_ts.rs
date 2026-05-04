//
// Generates bindings/types.d.ts file for further usage on the client-side
//
// cargo r --example gen_ts
//

use std::{fs::File, io::Write};
use ts_rs::TS;

use smartertv::{
    Resolution,
    config::Config,
    openapi::{NavigationParams, PauseParams, PlayParams, SeekParams, SetParams, VolumeParams},
};

fn main() {
    let mut file = File::create("bindings/types.d.ts").expect("failed to create types file");
    let cfg = ts_rs::Config::default();

    writeln!(file, "{}\n", Config::decl(&cfg)).expect("failed to write Config");
    writeln!(file, "{}\n", NavigationParams::decl(&cfg)).expect("failed to write NavigationParams");
    writeln!(file, "{}\n", SetParams::decl(&cfg)).expect("failed to write SetParams"); // Added
    writeln!(file, "{}\n", PauseParams::decl(&cfg)).expect("failed to write PauseParams");
    writeln!(file, "{}\n", PlayParams::decl(&cfg)).expect("failed to write PlayParams");
    writeln!(file, "{}\n", SeekParams::decl(&cfg)).expect("failed to write SeekParams");
    writeln!(file, "{}\n", VolumeParams::decl(&cfg)).expect("failed to write VolumeParams");
    writeln!(file, "{}\n", Resolution::decl(&cfg)).expect("failed to write Resolution");

    println!("TypeScript definitions generated in bindings/types.d.ts");
}
