mod config;
mod proxy;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

/// Monrustic zone forwarder — transparent TCP relay for microsegmented networks.
///
/// Agents in a network zone connect to the forwarder instead of the server directly.
/// The forwarder relays connections to the upstream Monrustic server. The Noise
/// protocol handshake is end-to-end between each agent and the server: the
/// forwarder moves raw bytes and cannot decrypt agent traffic.
///
/// Agent configuration when using a zone forwarder:
///   server: "<forwarder host>:7071"      # point agents here
///   server_public_key: "<server key>"    # the REAL server's key (unchanged)
///   private_key: "<agent key>"           # unchanged
#[derive(Parser)]
#[command(name = "monrustic-zone-forwarder", version)]
struct Cli {
    /// Path to the YAML configuration file.
    #[arg(short, long)]
    config: Option<PathBuf>,
}

async fn wait_for_shutdown() -> Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut term = signal(SignalKind::terminate())?;
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await?;
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let path = cli.config.unwrap_or_else(config::default_config_path);
    let cfg = config::Config::load(&path)?;

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&cfg.logging.level));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
        .with_writer(std::io::stderr)
        .init();

    tracing::info!(
        "Monrustic zone forwarder {} starting, upstream {}",
        env!("CARGO_PKG_VERSION"),
        cfg.upstream
    );

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async {
            tokio::select! {
                r = proxy::run(cfg) => r,
                r = wait_for_shutdown() => {
                    tracing::info!("shutting down");
                    r
                }
            }
        })
}
