use clap::{Parser, Subcommand};

use crate::services::list::list_service;

pub fn cli() -> Cli {
    Cli::parse()
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List all tasks
    List,
}

impl Cli {
    pub fn run_subcommand(&self) -> Result<(), Box<dyn std::error::Error>> {
        match self.command {
            Command::List => list_service(),
        }
    }
}
