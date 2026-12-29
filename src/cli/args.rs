use clap::Parser;
use thiserror::Error;

use crate::{
    cli::command::Command,
    service::task_service::{ServiceError, TaskService},
};

#[derive(Debug, Error)]
pub enum CliError {
    #[error(transparent)]
    ServiceError(#[from] ServiceError),
}

pub fn cli_args() -> Cli {
    Cli::parse()
}

/// A simple task-tracking CLI that writes tasks as Markdown files into your repository.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    pub fn run_command(&self, task_service: &TaskService) -> Result<(), CliError> {
        self.run_subcommand(task_service)?;

        Ok(())
    }
}
