use crate::{core::{task::Task, task_metadata::{TaskId, TaskMetadata, TaskPriority}}, storage::task_repository::TaskRepository};

pub struct TaskService {
    repository: TaskRepository,
}

impl TaskService {
    pub fn new(repository: TaskRepository) -> Self {
        Self { repository }
    }
}

type ServiceError = Box<dyn std::error::Error>;

impl TaskService {
    pub fn list(&self) -> Result<(), ServiceError> {
        let tasks = self.repository.list()?;

        print_tasks(&tasks);

        Ok(())
    }
    pub fn add(&self, title: String) -> Result<(), ServiceError> {
        let tasks = self.repository.list()?;

        let task_id = TaskId(tasks.len() as u64);
        let path = self.repository.task_path_from_id(task_id);

        let metadata = TaskMetadata::new(task_id, title);
        let task = Task::generate_new(metadata, path);

        self.repository.save(&task)
    }
}

fn print_tasks(tasks: &[Task]) {
    const WIDTH_ID: usize = 3; // 3-digit ids
    const WIDTH_PRIORITY: usize = 8; // 'priority'
    const WIDTH_STATUS: usize = 6; // 'closed'
    const MAX_WIDTH_TITLE: usize = 50;

    println!();
    println!(
        "{BOLD}{:>WIDTH_ID$}  {:^WIDTH_PRIORITY$}  {:<WIDTH_STATUS$}  Title{RESET}",
        "ID", "Priority", "Status"
    );
    println!(
        "{:-^WIDTH_ID$}--{:-^WIDTH_PRIORITY$}--{:-<WIDTH_STATUS$}-------{:-^MAX_WIDTH_TITLE$}",
        "--", "--------", "------", "-"
    );

    for task in tasks {
        let priority_color = match task.metadata.priority {
            TaskPriority::Low => "\x1b[38;2;243;139;168m",
            TaskPriority::Medium => "\x1b[38;2;250;179;135m",
            TaskPriority::High => "\x1b[38;2;166;227;161m",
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
const GRAY: &str = "\x1b[90m";
