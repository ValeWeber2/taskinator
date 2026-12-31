use clap::Subcommand;

use crate::{
    cli::{
        args::{Cli, CliError},
        display,
    }, core::{task_id::TaskId, task_metadata::{TaskPriority, TaskStatus}}, service::task_service::TaskService,
};

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Initialize task repository
    Init,

    /// List all tasks
    #[command(visible_alias = "ls")]
    List {
        /// Also show hidden tasks (e.g. closed ones)
        #[arg(short, long)]
        all: bool,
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

        #[arg(short, long)]
        edit: bool,
    },

    /// Remove task from the repository
    #[command(visible_alias = "rm")]
    Remove {
        /// Id of the requested task
        id: TaskId,
    },

    /// Set a tasks status to (open|closed)
    #[command(flatten)]
    SetStatus(SetStatus),

    /// Set the priority of a task to (low|medium|high)
    SetPriority {
        /// Id of the requested task
        id: TaskId,
        /// New priority
        priority: TaskPriority,
    },

    /// Set or unset a tag from a task.
    Tags {
        #[command(subcommand)]
        command: TagCommand,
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

            Command::List { all } => {
                let mut tasks = service.list(all)?;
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
                edit,
            } => {
                let mut task = service.add(title.clone(), priority)?;

                if edit {
                    service.edit(task.metadata.id)?;
                    task = service.show(task.metadata.id)?;
                }

                println!("{}", display::format_task_list(&[task]));

            }
            Command::Remove { id } => {
                let removed_task = service.remove(id)?;

                println!("Task removed successfully\n");
                println!("{}", display::format_task_list(&[removed_task]));
            }

            Command::SetStatus(set_status) => {
                let (id, new_status) = match set_status {
                    SetStatus::Open { id } => (id, TaskStatus::Open),
                    SetStatus::Close { id } => (id, TaskStatus::Closed),
                };
                service.set_status(id, new_status)?;

                let task = service.show(id)?;
                println!("{}", display::format_task_list(&[task]));
            }
            Command::SetPriority { id, priority } => {
                service.set_priority(id, priority)?;

                let task = service.show(id)?;
                println!("{}", display::format_task_list(&[task]));
            }
            Command::Tags { ref command } => {
                match command {
                    TagCommand::List { id } => {
                        let task = service.show(*id)?;
                        println!("{}", display::format_tags(&task));
                    }
                    TagCommand::Add { id, tag } => {
                        service.tag_add(*id, tag.clone())?;

                        let task = service.show(*id)?;
                        println!("{}", display::format_tags(&task));
                    }
                    TagCommand::Remove { id, tag } => {
                        service.tag_remove(*id, tag.clone())?;

                        let task = service.show(*id)?;
                        println!("{}", display::format_tags(&task));
                    }
                }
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

#[derive(Debug, Clone, Copy, Subcommand)]
pub enum SetStatus {
    /// Set the status of a task to open
    Open {
        /// Id of the requested task
        id: TaskId,
    },
    /// Set the status of a task to closed
    Close {
        /// Id of the requested task
        id: TaskId,
    },
}

#[derive(Debug, Subcommand)]
pub enum TagCommand {
    #[command(alias = "ls")]
    List {
        /// Id of the requested task
        id: TaskId,
    },

    #[command(alias = "a")]
    Add {
        /// Id of the requested task
        id: TaskId,

        /// Tag to add to task
        tag: String
    },

    #[command(alias = "rm")]
    Remove {
        /// Id of the requested task
        id: TaskId,
        
        /// Tag to remove from task
        tag: String
    },
}
