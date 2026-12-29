use clap::Subcommand;

use crate::{
    cli::{
        args::{Cli, CliError},
        display,
    },
    core::task_id::TaskId,
    service::task_service::TaskService,
};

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
    pub fn run_subcommand(&self, service: &TaskService) -> Result<(), CliError> {
        match self.command {
            Command::Init => {
                service.init()?;
                println!("Taskinator repository initalized successfully.");
            }

            Command::List => {
                let mut tasks = service.list()?;
                tasks.sort();
                println!("{}", display::format_task_list(&tasks));
            }

            Command::Show { id } => {
                let task = service.show(id)?;
                println!("{}", display::format_task(&task));
            }

            Command::Add { ref title } => {
                let task = service.add(title.clone())?;
                println!("{}", display::format_task_list(&[task]));
            }

            Command::Remove { id } => {
                let removed_task = service.remove(id)?;
                println!(
                    "Removed task {} (id: {})",
                    removed_task.metadata.title, removed_task.metadata.id
                );
            }
            Command::Close { id } => {
                service.close(id)?;
                println!("Closed Task #{}", id);
            }
            Command::Edit { id } => {
                service.edit(id)?;
                println!("Task with id {} edited successfully", id);
            }
        };

        Ok(())
    }
}
