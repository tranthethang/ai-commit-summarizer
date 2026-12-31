//! ASUM - AI Commit Summarizer
//!
//! This tool automatically generates professional commit messages based on staged changes
//! using configurable LLM providers defined in `asum.json`.

use anyhow::Context;
use arboard::Clipboard;
use asum::config::AsumConfig;
use asum::git::commit_message_via_stdin;
use asum::payload::prepare_payload;
use asum::shell::{escape_posix_single_quoted, should_commit_after_confirm};
use asum::summarizer::get_summarizer;
use clap::{Parser, Subcommand};
use std::io::{self, Write};
use tracing::{error, info, warn};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

/// Command-line arguments for asum.
#[derive(Parser, Debug)]
#[command(
    name = "asum",
    version,
    about = "AI Commit Summarizer - Generate professional commit messages using AI"
)]
pub struct Cli {
    /// Enable verbose output (print prompts and raw API responses)
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// After generating the message, confirm and run `git commit` with it (asum flag; not git --force)
    #[arg(short = 'f', long = "force")]
    pub force: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Available subcommands for asum.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Verify the syntax and completeness of asum.json
    Verify,
}

/// Entry point of the application.
/// Sets up logging and parses command line arguments to run the app.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging directory at ~/.asum/logs
    let mut log_dir = home::home_dir().context("Could not find home directory")?;
    log_dir.push(".asum");
    log_dir.push("logs");
    std::fs::create_dir_all(&log_dir).context("Failed to create log directory")?;

    let file_appender = tracing_appender::rolling::daily(&log_dir, "asum.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with(fmt::layer().with_writer(std::io::stderr).with_target(false))
        .with(fmt::layer().with_writer(non_blocking).with_ansi(false))
        .init();

    let cli = Cli::parse();
    run_app(cli).await
}

/// Core logic for processing command line arguments and executing commands.
pub async fn run_app(cli: Cli) -> anyhow::Result<()> {
    if let Some(Commands::Verify) = cli.command {
        return handle_verify_command();
    }

    // Load configuration (prioritize local ./asum.json, then ~/.asum/asum.json)
    let (config, config_path) = AsumConfig::load().context("Failed to load configuration")?;
    info!("Loaded config: {}", config_path.display());

    let payload = prepare_payload(&config)?;
    if payload.is_empty() {
        warn!("No staged changes found.");
        return Ok(());
    }

    info!("AI is analyzing your changes...");

    let summarizer = get_summarizer(config, cli.verbose)
        .await
        .context("Failed to get summarizer")?;

    match summarizer.summarize(&payload).await {
        Ok(final_msg) => {
            println!("{}", final_msg);
            if cli.force {
                handle_force_commit(&final_msg)?;
            } else {
                handle_clipboard_output(&final_msg);
            }
        }
        Err(e) => {
            error!("Summarization failed: {:#}", e);
            return Err(e);
        }
    }

    Ok(())
}

fn handle_verify_command() -> anyhow::Result<()> {
    match AsumConfig::load() {
        Ok((_config, path)) => {
            println!("[OK] {} is valid.", path.display());
            Ok(())
        }
        Err(e) => {
            error!("{:#}", e);
            Err(e)
        }
    }
}

fn handle_clipboard_output(final_msg: &str) {
    let escaped = escape_posix_single_quoted(final_msg);
    if let Ok(mut clipboard) = Clipboard::new() {
        if let Err(e) = clipboard.set_text(escaped) {
            error!("Could not copy to clipboard: {}", e);
        } else {
            info!("Shell-safe message copied to clipboard. Paste after: git commit -m ");
        }
    }
}

fn handle_force_commit(final_msg: &str) -> anyhow::Result<()> {
    eprint!("Commit with this message? [Y/n] ");
    let _ = io::stderr().flush();

    let mut answer = String::new();
    let bytes_read = io::stdin()
        .read_line(&mut answer)
        .context("Failed to read confirm response")?;

    if !should_commit_after_confirm(&answer, bytes_read) {
        anyhow::bail!("Commit aborted.");
    }

    commit_message_via_stdin(final_msg).context("Failed to create git commit")?;
    info!("Commit created successfully.");
    Ok(())
}
