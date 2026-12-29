//! Sends books to `KOReader` from the terminal.

mod progress;

use std::{
    io::{self, IsTerminal},
    path::PathBuf,
    process::ExitCode,
};

use anyhow::Result;
use clap::{Parser, Subcommand};
use inkferry_engine::{Engine, EngineConfig};
use inkferry_storage::{Location, Settings};
use tokio::{select, signal};
use tracing_subscriber::EnvFilter;

use progress::{Progress, print, unsent_count};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Wait for a device to connect, send it the books and exit
    Send(SendArgs),
}

#[derive(clap::Args)]
struct SendArgs {
    /// Books, or folders with books
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// First TCP port to try, instead of the one in the settings
    #[arg(long)]
    port: Option<u16>,

    /// Password set in `KOReader`, instead of the one in the settings
    #[arg(long, env = "INKFERRY_PASSWORD", hide_env_values = true)]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_ansi(io::stderr().is_terminal())
        .with_writer(io::stderr)
        .init();
    match Cli::parse().command {
        Command::Send(args) => send(args).await,
    }
}

/// Succeeds only if every book was delivered.
async fn send(args: SendArgs) -> Result<ExitCode> {
    let saved = Settings::load(&Location::of_current_user()?.settings_file)?;
    let engine = Engine::start(EngineConfig {
        settings: Settings {
            port: args.port.unwrap_or(saved.port),
            password: args.password.or(saved.password),
        },
        queue_file: None,
    })
    .await?;

    let mut progress = Progress::new();
    let is_complete = select! {
        is_complete = progress.follow(engine.subscribe(), engine.add(args.paths)) => is_complete,
        interruption = signal::ctrl_c() => interruption.map(|()| false)?,
    };
    let shutdown = engine.shutdown();
    if progress.is_sending() {
        print("Finishing the current book. Press Ctrl-C again to stop now.");
    }
    select! {
        () = shutdown => {}
        interruption = signal::ctrl_c() => interruption?,
    }

    let unsent = unsent_count(engine.snapshot().queue.items());
    if unsent > 0 {
        print(format_args!("Not sent: {unsent} book(s)."));
    }
    Ok(if is_complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
