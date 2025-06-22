use argh::FromArgs;

#[derive(FromArgs)]
/// Smarter TV, makes any non smart TV smarter
pub struct CliArgs {
    /// show version
    #[argh(switch, short = 'v')]
    pub version: bool,

    #[argh(option, default = "String::from(\"192.168.1.183\")")]
    /// IP address (default: 192.168.1.183)
    pub addr: String,

    #[argh(option, default = "8081")]
    /// IP port (default: 8081)
    pub port: u16,
}

pub mod handlers;
