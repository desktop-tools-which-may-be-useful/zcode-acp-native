mod acp;
mod config;
mod platform;
mod rpc;
mod server;
mod vql;

use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "zcode-acp-native", version, about)]
struct Cli {
    /// zcode-server data root (default: ~/.zcode/server).
    #[arg(long, global = true)]
    server_root: Option<PathBuf>,

    /// zcode-server executable (default: $ZCODE_SERVER_BIN or PATH).
    #[arg(long, global = true)]
    zcode_server: Option<PathBuf>,

    /// Attach-only unless this flag lets us take over a desktop-managed root.
    #[arg(long, global = true)]
    take_over: bool,

    /// Accepted for resume command compatibility; history is loaded through
    /// ACP session/load, not argv.
    #[arg(long)]
    resume: Option<String>,

    /// Ignore trailing resume-session arguments from the launcher.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    rest: Vec<String>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Detached equivalent of the last-client cleanup (started automatically).
    Reaper,
    /// Sign in a server root through zcode-server's OAuth service.
    Login {
        /// OAuth provider id (zai, zai_cn or bigmodel); prints providers when omitted.
        #[arg(long)]
        provider: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let _ = (&cli.resume, &cli.rest);
    let config = config::resolve(cli.server_root, cli.zcode_server, cli.take_over)?;
    let binary = config::binary_path(&config);

    if matches!(cli.command, Some(Command::Reaper)) {
        return server::run_reaper(&config.root, &binary).await;
    }
    if let Some(Command::Login { provider }) = &cli.command {
        return server::login(&config.root, &binary, provider.as_deref()).await;
    }

    let mut guard = server::ServerGuard::ensure(&config.root, &binary, config.take_over).await?;
    let result = run_bridge(&config.root).await;
    guard.shutdown().await;
    result
}

async fn run_bridge(root: &std::path::Path) -> Result<()> {
    let status = server::read_status(root)
        .ok_or_else(|| anyhow::anyhow!("zcode-server status is missing after startup"))?;
    if !status.is_ready() {
        bail!("zcode-server is not ready (state={})", status.state);
    }
    let token = server::read_token(root)
        .ok_or_else(|| anyhow::anyhow!("zcode-server ingress token is missing"))?;
    let host = if status.host.is_empty() {
        "127.0.0.1"
    } else {
        status.host.as_str()
    };
    let (client, events) = rpc::ZcodeClient::connect(host, status.port, &token).await?;
    acp::run_acp(client, events, root).await
}
