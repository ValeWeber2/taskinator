use thiserror::Error;

use crate::{
    core::{
        task::Task,
        task_id::TaskId,
        task_metadata::{TaskMetadata, TaskStatus},
    },
    storage::task_repository::{RepositoryError, TaskRepository},
};

/// Owns business rules and application workflows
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

    #[error("Task has already been closed")]
    TaskAlreadyClosed,
}

impl TaskService {
    pub fn init(&self) -> Result<(), ServiceError> {
        self.repository.init()?;

        Ok(())
    }
    pub fn list(&self) -> Result<Vec<Task>, ServiceError> {
        let tasks = self.repository.load_all()?;

        Ok(tasks)
    }

    pub fn show(&self, id: TaskId) -> Result<Task, ServiceError> {
        let task = self.repository.load(id)?;

        Ok(task)
    }

    pub fn add(&self, title: String) -> Result<(), ServiceError> {
        let tasks = self.repository.load_all()?;

        let task_id = TaskId(tasks.len() as u64);
        let path = self.repository.task_path_from_id(task_id);

        let metadata = TaskMetadata::new(task_id, title);
        let task = Task::generate_new(metadata, path);

        self.repository.save(&task)?;

        Ok(())
    }

    pub fn remove(&self, id: TaskId) -> Result<Task, ServiceError> {
        let task = self.repository.remove(id)?;

        Ok(task)
    }

    pub fn close(&self, id: TaskId) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;

        match task.metadata.status {
            TaskStatus::Open => {
                task.metadata.status = TaskStatus::Closed;
                self.repository.save(&task)?;
                Ok(())
            }
            TaskStatus::Closed => Err(ServiceError::TaskAlreadyClosed),
        }
    }

    pub fn edit(&self, id: TaskId) -> Result<(), ServiceError> {
        self.repository.edit(id)?;

        Ok(())
    }
}
