use thiserror::Error;

use crate::{
    core::{
        task::Task,
        task_id::TaskId,
        task_metadata::{TaskMetadata, TaskPriority, TaskStatus},
    },
    storage::task_repository::{RepositoryError, TaskRepository},
};

pub struct TaskService {
    repository: TaskRepository,
}

impl TaskService {
    pub fn new(repository: TaskRepository) -> Self {
        Self { repository }
    }
}

impl From<RepositoryError> for ServiceError {
    fn from(value: RepositoryError) -> Self {
        ServiceError::Repository(value)
    }
}

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("Service Error: {0}")]
    Repository(RepositoryError),
}

impl TaskService {
    pub fn init(&self) -> Result<(), ServiceError> {
        self.repository.init()?;
        println!("Successfully set up Taskinator");

        Ok(())
    }
    pub fn list(&self) -> Result<(), ServiceError> {
        let tasks = self.repository.load_all()?;

        println!("Printing {} tasks...", tasks.len());
        print_tasks(tasks.clone());

        Ok(())
    }

    pub fn show(&self, id: TaskId) -> Result<(), ServiceError> {
        let task = self.repository.load(id)?;

        println!("Printing task with id {}...", id);
        print_task(&task);

        Ok(())
    }

    pub fn add(&self, title: String) -> Result<(), ServiceError> {
        let tasks = self.repository.load_all()?;

        let task_id = TaskId(tasks.len() as u64);
        let path = self.repository.task_path_from_id(task_id);

        let metadata = TaskMetadata::new(task_id, title);
        let task = Task::generate_new(metadata, path);

        let result = self.repository.save(&task);
        if result.is_ok() {
            println!(
                "Successfully added task \"{}\" (id: {})",
                task.metadata.title, task_id,
            );
        }

        Ok(result?)
    }

    pub fn remove(&self, id: TaskId) -> Result<(), ServiceError> {
        let task = self.repository.remove(id)?;
        println!("Successfully removed task \"{}\"", task.metadata.title);

        Ok(())
    }

    pub fn close(&self, id: TaskId) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;

        match task.metadata.status {
            TaskStatus::Open => {
                task.metadata.status = TaskStatus::Closed;
                let result = self.repository.save(&task);
                if result.is_ok() {
                    println!(
                        "Successfully modified task \"{}\" (id: {}) >>> Closed",
                        task.metadata.title, id,
                    );
                }
            }
            TaskStatus::Closed => {
                println!("Task already closed");
            }
        }

        Ok(())
    }

    pub fn edit(&self, id: TaskId) -> Result<(), ServiceError> {
        Ok(self.repository.edit(id)?)
    }
}

fn print_task(task: &Task) {
    println!(
        "{BOLD}Task:      {YELLOW}{} - {}{RESET}",
        task.metadata.id, task.metadata.title
    );
    println!("{:-<50}", "-");
    println!("Priority:  {}", task.metadata.priority);
    println!("Status:    {}", task.metadata.status);
    println!("Task Id:   {}", task.metadata.id);
    println!("Path:      {}", task.path.to_string_lossy());
    println!("{:-<50}", "-");
    println!("{}", task.body);
}

fn print_tasks(mut tasks: Vec<Task>) {
    const WIDTH_ID: usize = 3; // 3-digit ids
    const WIDTH_PRIORITY: usize = 8; // 'priority'
    const WIDTH_STATUS: usize = 6; // 'closed'
    const MAX_WIDTH_TITLE: usize = 50;

    println!(
        "{BOLD}{:>WIDTH_ID$}  {:^WIDTH_PRIORITY$}  {:<WIDTH_STATUS$}  Title{RESET}",
        "ID", "Priority", "Status"
    );
    println!(
        "{:-^WIDTH_ID$}--{:-^WIDTH_PRIORITY$}--{:-<WIDTH_STATUS$}-------{:-^MAX_WIDTH_TITLE$}",
        "--", "--------", "------", "-"
    );

    tasks.sort();

    for task in tasks {
        let priority_color = match task.metadata.priority {
            TaskPriority::Low => "\x1b[38;2;166;227;161m",
            TaskPriority::Medium => "\x1b[38;2;250;179;135m",
            TaskPriority::High => "\x1b[38;2;243;139;168m",
        };

        println!(
            "{YELLOW}{: >WIDTH_ID$}{RESET}  \
             {priority_color}{:^WIDTH_PRIORITY$}{RESET}  \
             {:^WIDTH_STATUS$}  \
             {ITALIC}{:.MAX_WIDTH_TITLE$}{RESET}",
            task.metadata.id.0,
            "⬤",
            task.metadata.status.to_string(),
            task.metadata.title,
        );
    }
}

const RESET: &str = "\x1b[0m";
const ITALIC: &str = "\x1b[3m";
const BOLD: &str = "\x1b[1m";
const YELLOW: &str = "\x1b[33m";
