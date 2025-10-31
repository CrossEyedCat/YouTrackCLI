use clap::{Parser, Subcommand};
use anyhow::Result;

mod api;
mod config;
mod cli;

use api::YouTrackClient;
use config::Config;
use cli::*;

#[derive(Parser)]
#[command(name = "youtrack")]
#[command(about = "CLI tool for interacting with YouTrack API", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// YouTrack instance URL
    #[arg(short, long, global = true, env = "YOUTRACK_URL")]
    url: Option<String>,

    /// Personal access token
    #[arg(short, long, global = true, env = "YOUTRACK_TOKEN")]
    token: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Configure YouTrack connection
    Config {
        /// YouTrack instance URL
        #[arg(short, long)]
        url: Option<String>,
        /// Personal access token
        #[arg(short, long)]
        token: Option<String>,
    },
    /// Work with issues
    Issue {
        #[command(subcommand)]
        command: IssueCommands,
    },
    /// Work with projects
    Project {
        #[command(subcommand)]
        command: ProjectCommands,
    },
    /// Get current user information
    Me,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Load config
    let mut config = Config::load()?;

    // Apply CLI arguments
    if let Some(url) = cli.url {
        config.url = Some(url);
    }
    if let Some(token) = cli.token {
        config.token = Some(token);
    }

    match cli.command {
        Commands::Config { url, token } => {
            handle_config(&mut config, url, token)?;
        }
        Commands::Issue { command } => {
            let client = YouTrackClient::new(&config)?;
            handle_issue_command(&client, command)?;
        }
        Commands::Project { command } => {
            let client = YouTrackClient::new(&config)?;
            handle_project_command(&client, command)?;
        }
        Commands::Me => {
            let client = YouTrackClient::new(&config)?;
            handle_me(&client)?;
        }
    }

    Ok(())
}

