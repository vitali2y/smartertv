//
// SmarterTV server
//

use smartertv::{CliArgs, run_server};

#[tokio::main]
async fn main() {
    // initializing logging for Linux Desktop/SBC;
    // Android initialized separately inside JNI hook
    #[cfg(not(feature = "android"))]
    {
        let _ = simplelog::TermLogger::init(
            simplelog::LevelFilter::Debug,
            simplelog::Config::default(),
            simplelog::TerminalMode::Mixed,
            simplelog::ColorChoice::Auto,
        );
    }

    let args: CliArgs = argh::from_env();

    if args.version {
        println!(env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }

    // delegate logic further
    run_server(args).await;
}
