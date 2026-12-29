use clap::{Parser, Subcommand};
use thiserror::Error;

use crate::{
    cli::display,
    core::task_id::TaskId,
    service::task_service::{ServiceError, TaskService},
};

#[derive(Debug, Error)]
pub enum CliError {
    #[error("Service Error: {0}")]
    ServiceError(ServiceError),
}

impl From<ServiceError> for CliError {
    fn from(value: ServiceError) -> Self {
        CliError::ServiceError(value)
    }
}

pub fn cli_args() -> Cli {
    Cli::parse()
}

/// Owns command dispatch, user interactions and output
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
    pub fn run_command(&self, task_service: &TaskService) -> Result<(), CliError> {
        self.run_subcommand(task_service)?;

        Ok(())
    }
    pub fn run_subcommand(&self, task_service: &TaskService) -> Result<(), CliError> {
        match self.command {
            Command::Init => {
                task_service.init()?;
                println!("Taskinator repository initalized successfully.");
            }
            Command::List => {
                let mut tasks = task_service.list()?;
                tasks.sort();
                println!("{}", display::format_task_list(&tasks));
            }
            Command::Show { id } => {
                let task = task_service.show(id)?;
                println!("{}", display::format_task(&task));
            }
            Command::Add { ref title } => {
                task_service.add(title.clone())?;
                println!("Taskinator: New Task added: {}", title);
            }
            Command::Remove { id } => {
                let removed_task = task_service.remove(id)?;
                println!(
                    "Taskinator: Removed task {} (id: {})",
                    removed_task.metadata.title, removed_task.metadata.id
                );
            }
            Command::Close { id } => {
                task_service.close(id)?;
                println!("Task with id {} closed successfully", id);
            }
            Command::Edit { id } => {
                task_service.edit(id)?;
                println!("Task with id {} edited successfully", id);
            }
        };

        Ok(())
    }
}
