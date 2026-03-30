use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::io::{self, Write};

mod api;
mod config;
mod tui;

use config::{ConfigManager, Session};

#[derive(Parser)]
#[command(name = "leetcode-tui")]
#[command(about = "A terminal-based LeetCode client")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Authenticate with LeetCode (set session cookie and CSRF token)
    Auth,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config_manager = ConfigManager::new().context("Failed to initialize config manager")?;

    match cli.command {
        Some(Commands::Auth) => {
            run_auth_command(&config_manager)?;
        }
        None => {
            // Check if authenticated before starting TUI
            let session = config_manager
                .load_session()
                .context("Failed to load session")?;

            if !session.is_authenticated() {
                eprintln!("Not authenticated. Please run: leetcode-tui auth");
                std::process::exit(1);
            }

            let mut app = tui::TuiApp::new().context("Failed to initialize TUI")?;
            app.run().await?;
        }
    }

    Ok(())
}

fn run_auth_command(config_manager: &ConfigManager) -> Result<()> {
    println!("LeetCode Authentication");
    println!("========================\n");
    println!("Please obtain your credentials from LeetCode:");
    println!("1. Log in to https://leetcode.com in your browser");
    println!("2. Open DevTools (F12) → Application/Storage → Cookies");
    println!("3. Copy the 'LEETCODE_SESSION' cookie value");
    println!("4. Copy the 'csrftoken' cookie value\n");

    let session_cookie = prompt("Enter LEETCODE_SESSION cookie: ")?;
    let csrf_token = prompt("Enter csrftoken: ")?;

    let session = Session {
        session_cookie: Some(session_cookie),
        csrf_token: Some(csrf_token),
    };

    config_manager
        .save_session(&session)
        .context("Failed to save session")?;

    println!("\nAuthentication credentials saved successfully!");
    println!("You can now run `leetcode-tui` to start the TUI.");

    Ok(())
}

fn prompt(message: &str) -> Result<String> {
    print!("{}", message);
    io::stdout().flush().context("Failed to flush stdout")?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context("Failed to read input")?;

    Ok(input.trim().to_string())
}
