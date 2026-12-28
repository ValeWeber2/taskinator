use crate::{core::{task::Task, task_metadata::{TaskId, TaskMetadata}}, storage::task_repository::TaskRepository};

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
            println!(
                "[{}] {}: {}",
                task.metadata.id,
                task.path.to_string_lossy(),
                task.metadata.title,
            );
        }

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
