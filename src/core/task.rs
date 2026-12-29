use std::path::PathBuf;

use thiserror::Error;

use crate::core::task_metadata::{TaskMetadata, TaskStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub metadata: TaskMetadata,
    pub path: PathBuf,
    pub body: String,
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.metadata.id.0.cmp(&other.metadata.id.0)
    }
}

impl Task {
    pub fn new(metadata: TaskMetadata, path: PathBuf, body: String) -> Self {
        Self {
            metadata,
            path,
            body,
        }
    }
    pub fn generate_new(metadata: TaskMetadata, path: PathBuf) -> Self {
        let body = Self::body_from_title(&metadata.title);

        Self {
            metadata,
            path,
            body,
        }
    }

    fn body_from_title(title: &str) -> String {
        format!("# {}\n", title)
    }

    pub fn close(&mut self) -> Result<(), TaskError> {
        match self.metadata.status {
            TaskStatus::Open => {
                self.metadata.status = TaskStatus::Closed;
                Ok(())
            }
            TaskStatus::Closed => Err(TaskError::AlreadyClosed),
        }
    }
}

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("Task is already closed.")]
    AlreadyClosed,
}
