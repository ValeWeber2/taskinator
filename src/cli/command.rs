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
    /// Initialize task repository
    Init,

    /// List all tasks
    #[command(visible_alias = "ls")]
    List {
        /// Un-hide closed tasks
        #[arg(short, long)]
        closed: bool,
    },

    /// Display task of the given id
    Show {
        /// Id of the requested task
        id: TaskId,
    },

    /// Add a new task to the repository
    Add {
        /// Title of the new task
        title: String,

        /// Priority of the new task
        #[arg(short, long, value_enum, default_value = "medium")]
        priority: TaskPriority,
    },

    /// Remove task from the repository
    #[command(visible_alias = "rm")]
    Remove {
        /// Id of the requested task
        id: TaskId,
    },

    /// Set a tasks status to closed
    Close {
        /// Id of the requested task
        id: TaskId,
    },

    /// Edit a task in the system's `$EDITOR`
    #[command(visible_alias = "e")]
    Edit {
        /// Id of the requested task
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

                println!("Task removed successfully\n");
                println!("{}", display::format_task_list(&[removed_task]));
            }
            Command::Close { id } => {
                service.close(id)?;
                let task = service.show(id)?;

                println!("{}", display::format_task_list(&[task]));
            }
            Command::Edit { id } => {
                service.edit(id)?;
                let task = service.show(id)?;

                println!("Task with id {} edited successfully\n", id);
                println!("{}", display::format_task_list(&[task]));
            }
        };

        Ok(())
    }
}
