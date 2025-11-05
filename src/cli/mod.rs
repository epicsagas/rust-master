pub mod commands;
pub mod display;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rust-master")]
#[command(author = "Rust Master Learning System")]
#[command(version = "0.1.0")]
#[command(about = "A comprehensive interactive learning system for mastering Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start learning with interactive mode
    Learn {
        /// Specific chapter to start with
        #[arg(short, long)]
        chapter: Option<String>,
    },

    /// List all available chapters and lessons
    List {
        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// View a specific lesson
    Lesson {
        /// Lesson ID (e.g., ch01_01)
        lesson_id: String,
    },

    /// Practice with exercises
    Exercise {
        /// Exercise ID or lesson ID
        id: String,
    },

    /// Take a quiz
    Quiz {
        /// Quiz ID or lesson ID
        id: String,
    },

    /// View your progress
    Progress {
        /// Show detailed statistics
        #[arg(short, long)]
        detailed: bool,
    },

    /// Reset your progress
    Reset {
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Search for topics
    Search {
        /// Search query
        query: String,
    },
}
