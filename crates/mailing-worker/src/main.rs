mod protocol;
mod render;
mod server;
mod smtp;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "mailing-worker", about = "Campaign render + SMTP hot-path worker")]
struct Args {
    /// Listen address. Use `host:port` for TCP or `unix:/path/to.sock` for Unix socket.
    #[arg(long, default_value = "127.0.0.1:9070")]
    listen: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let args = Args::parse();
    if let Some(path) = args.listen.strip_prefix("unix:") {
        #[cfg(unix)]
        {
            return server::serve_unix(path).await;
        }
        #[cfg(not(unix))]
        {
            anyhow::bail!("unix sockets are not supported on this platform");
        }
    }

    server::serve_tcp(&args.listen).await
}
