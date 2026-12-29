//! Sends books to `KOReader` from the terminal.

mod progress;

use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};

use anyhow::Result;
use clap::{Parser, Subcommand};
use tokio::{select, signal};
use tomacko_engine::{Engine, EngineConfig};
use tomacko_storage::{Location, Settings};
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

    #[arg(long, env = "TOMACKO_PASSWORD", hide_env_values = true)]
    #[arg(help = "Password set in KOReader, instead of the one in the settings")]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_ansi(io::stderr().is_terminal())
        .with_writer(io::stderr)
        .init();
    let outcome = match Cli::parse().command {
        Command::Send(args) => send(args).await,
    };
    outcome.unwrap_or_else(|error| {
        // Its message already includes the cause.
        let _ = writeln!(io::stderr(), "Error: {error}");
        ExitCode::FAILURE
    })
}

/// Succeeds only if every book was delivered.
async fn send(args: SendArgs) -> Result<ExitCode> {
    let saved = Settings::load(&Location::of_current_user()?.settings_file)?;
    let engine = Engine::start(EngineConfig {
        settings: Settings {
            port: args.port.unwrap_or(saved.port),
            // An empty variable is the same as none.
            password: args
                .password
                .filter(|password| !password.is_empty())
                .or(saved.password),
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

    let snapshot = engine.snapshot();
    let items = snapshot.queue.items();
    progress.update_items(items);
    let unsent = unsent_count(items);
    if unsent > 0 {
        print(format_args!("Not sent: {unsent} book(s)."));
    }
    Ok(if is_complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
