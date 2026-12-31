use std::path::PathBuf;

use thiserror::Error;

use crate::core::task_metadata::{TaskMetadata, TaskPriority, TaskStatus};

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

    pub fn set_status(&mut self, status: TaskStatus) -> Result<(), TaskError> {
        if self.metadata.status == status {
            return Err(TaskError::StatusAlreadySet { status });
        }

        self.metadata.status = status;
        Ok(())
    }

    pub fn set_priority(&mut self, priority: TaskPriority) -> Result<(), TaskError> {
        if self.metadata.priority == priority {
            return Err(TaskError::PriorityAlreadySet { priority });
        }

        self.metadata.priority = priority;
        Ok(())
    }

    pub fn tag_add(&mut self, tag: String) -> Result<(), TaskError> {
        if self.metadata.tags.contains(&tag) {
            return Err(TaskError::TagAlreadySet { tag: tag.clone() });
        }

        self.metadata.tags.push(tag);
        Ok(())
    }

    pub fn tag_remove(&mut self, tag: String) -> Result<(), TaskError> {
        self.metadata.tags.iter()
            .position(|x| x == &tag)
            .map(|index| self.metadata.tags.remove(index))
            .ok_or(TaskError::TagNotFound { tag: tag.clone() })?;

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("Task status is already {status}.")]
    StatusAlreadySet { status: TaskStatus },

    #[error("Task priority is already {priority}.")]
    PriorityAlreadySet { priority: TaskPriority },

    #[error("Tag {tag} is already set for task.")]
    TagAlreadySet { tag: String },

    #[error("Tag {tag} not found for task.")]
    TagNotFound { tag: String },
}
