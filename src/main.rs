mod cli;
mod core;
mod models;

use anyhow::Result;
use clap::Parser;
use cli::{commands::CommandHandler, display::Display, Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut handler = CommandHandler::new()?;

    match cli.command {
        Some(Commands::Learn { chapter }) => {
            if let Some(ch) = chapter {
                Display::info(&format!("Starting with chapter: {}", ch));
            }
            handler.interactive_learning()?;
        }
        Some(Commands::List { detailed }) => {
            handler.list_chapters(detailed)?;
        }
        Some(Commands::Lesson { lesson_id }) => {
            handler.view_lesson(&lesson_id)?;
        }
        Some(Commands::Exercise { id }) => {
            Display::info(&format!("Exercise feature coming soon for: {}", id));
        }
        Some(Commands::Quiz { id }) => {
            Display::info(&format!("Quiz feature coming soon for: {}", id));
        }
        Some(Commands::Progress { detailed }) => {
            handler.show_progress(detailed)?;
        }
        Some(Commands::Reset { yes }) => {
            handler.reset_progress(yes)?;
        }
        Some(Commands::Search { query }) => {
            Display::info(&format!("Search feature coming soon for: {}", query));
        }
        None => {
            // No command provided, start interactive mode
            handler.interactive_learning()?;
        }
    }

    Ok(())
}
