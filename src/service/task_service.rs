use crate::{core::task::{Task, TaskId, TaskMetadata}, storage::task_repository::TaskRepository};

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

        for task in tasks {
            println!("[{}] {}: {}", task.metadata.id, task.path.to_string_lossy(), task.description);
        }

        Ok(())
    }
    pub fn add(&self, title: String) -> Result<(), ServiceError> {
        let tasks = self.repository.list()?;

        let task_id = TaskId(tasks.len() as u64);
        let path = self.repository.task_path_from_id(task_id);

        let metadata = TaskMetadata::new(task_id);
        let task = Task::new(
            metadata,
            path,
            title,
        );

        self.repository.save(&task)
    }
}
