use std::path::PathBuf;

use thiserror::Error;

use crate::{
    core::{
        task::{Task, TaskError},
        task_id::TaskId,
        task_metadata::{TaskMetadata, TaskPriority, TaskStatus},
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

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error(transparent)]
    Task(#[from] TaskError),

    #[error("Editing the file was unsuccessful.")]
    EditorUnsuccessful,
}

impl TaskService {
    pub fn init(&self) -> Result<(), ServiceError> {
        self.repository.init()?;

        Ok(())
    }
    pub fn list(&self, show_hidden: bool) -> Result<Vec<Task>, ServiceError> {
        let mut tasks = self.repository.load_all()?;

        if !show_hidden {
            tasks.retain(|task| task.metadata.status == TaskStatus::Open);
        }

        Ok(tasks)
    }

    pub fn show(&self, id: TaskId) -> Result<Task, ServiceError> {
        let task = self.repository.load(id)?;

        Ok(task)
    }

    pub fn add(&self, title: String, priority: TaskPriority) -> Result<Task, ServiceError> {
        let tasks = self.repository.load_all()?;

        let task_id = next_task_id(&tasks);
        let path = self.repository.task_path_from_id(task_id);

        let metadata = TaskMetadata::new(task_id, title, priority);
        let task = Task::generate_new(metadata, path);

        self.repository.save(&task)?;

        Ok(task)
    }

    pub fn remove(&self, id: TaskId) -> Result<Task, ServiceError> {
        let task = self.repository.remove(id)?;

        Ok(task)
    }

    pub fn set_status(&self, id: TaskId, status: TaskStatus) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;
        task.set_status(status)?;

        self.repository.save(&task)?;

        Ok(())
    }

    pub fn set_priority(&self, id: TaskId, priority: TaskPriority) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;
        task.set_priority(priority)?;

        self.repository.save(&task)?;

        Ok(())
    }

    pub fn tag_add(&self, id: TaskId, tag: String) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;
        task.tag_add(tag)?;

        self.repository.save(&task)?;

        Ok(())
    }

    pub fn tag_remove(&self, id: TaskId, tag: String) -> Result<(), ServiceError> {
        let mut task = self.repository.load(id)?;
        task.tag_remove(tag)?;

        self.repository.save(&task)?;

        Ok(())
    }

    pub fn edit(&self, id: TaskId) -> Result<(), ServiceError> {
        let path = self.repository.task_path_from_id(id);
        open_editor(path)?;

        Ok(())
    }
}

fn next_task_id(tasks: &[Task]) -> TaskId {
    let next_id = tasks
        .iter()
        .map(|task| task.metadata.id.0)
        .max()
        .map_or(0, |id| id + 1);

    TaskId(next_id)
}

fn open_editor(path: PathBuf) -> Result<std::process::ExitStatus, ServiceError> {
    let editor = std::env::var_os("EDITOR").unwrap_or("vi".into());
    let status = std::process::Command::new(editor)
        .arg(path)
        .status()
        .map_err(RepositoryError::Io)?;

    if !status.success() {
        return Err(ServiceError::EditorUnsuccessful);
    }

    Ok(status)
}
