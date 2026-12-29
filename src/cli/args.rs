use clap::{Parser, Subcommand};
use thiserror::Error;

use crate::{
    core::task_id::TaskId,
    service::task_service::{ServiceError, TaskService},
    storage::task_repository::TaskRepository,
};

#[derive(Debug, Error)]
pub enum CliError {
    #[error("Service Error: {0}")]
    ServiceError(ServiceError),
}

pub fn cli_args() -> Cli {
    Cli::parse()
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long, default_value_t = true)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List all tasks
    Init,
    List,
    Show {
        id: TaskId,
    },
    Add {
        title: String,
    },
    Remove {
        id: TaskId,
    },
    Close {
        id: TaskId,
    },
    Edit {
        id: TaskId,
    },
}

impl Cli {
    pub fn run_command(&self) -> Result<(), CliError> {
        let task_service = TaskService::new(TaskRepository::default());

        self.run_subcommand(task_service)?;

        Ok(())
    }
    pub fn run_subcommand(&self, task_service: TaskService) -> Result<(), CliError> {
        let result = match self.command {
            Command::Init => task_service.init(),
            Command::List => task_service.list(),
            Command::Show { id } => task_service.show(id),
            Command::Add { ref title } => task_service.add(title.clone()),
            Command::Remove { id } => task_service.remove(id),
            Command::Close { id } => task_service.close(id),
            Command::Edit { id } => task_service.edit(id),
        };

        result.map_err(CliError::ServiceError)
    }
}
