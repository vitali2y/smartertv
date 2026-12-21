//
// SmarterTV server
//
use smartertv::{CliArgs, run_server};

#[tokio::main]
async fn main() {
    // initializing logging for Linux Desktop/SBC;
    // Android initialized separately inside JNI hook
    // (defaults to "info", but respects `RUST_LOG=debug` env var)
    #[cfg(not(feature = "android"))]
    {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    }

    let args: CliArgs = argh::from_env();
    if args.version {
        println!("{}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    // delegate logic further
    run_server(args).await;
}
