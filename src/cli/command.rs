use clap::Subcommand;

use crate::{
    cli::{
        args::{Cli, CliError},
        display,
    },
    core::{task_id::TaskId, task_metadata::TaskPriority},
    service::task_service::TaskService,
};

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List all tasks
    Init,

    #[command(visible_alias = "ls")]
    List {
        #[arg(short, long)]
        closed: bool,
    },

    Show {
        id: TaskId,
    },

    Add {
        title: String,

        #[arg(short, long, value_enum, default_value = "medium")]
        priority: TaskPriority,
    },

    #[command(visible_alias = "rm")]
    Remove {
        id: TaskId,
    },

    Close {
        id: TaskId,
    },

    #[command(visible_alias = "e")]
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

            Command::List { closed } => {
                let mut tasks = service.list(closed)?;
                tasks.sort();
                println!("{}", display::format_task_list(&tasks));
            }

            Command::Show { id } => {
                let task = service.show(id)?;
                println!("{}", display::format_task(&task));
            }

            Command::Add {
                ref title,
                priority,
            } => {
                let task = service.add(title.clone(), priority)?;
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
