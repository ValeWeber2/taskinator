use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TaskId(pub u64);

impl std::fmt::Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, PartialEq)]
pub struct Task {
    pub metadata: TaskMetadata,
    pub path: PathBuf,
    pub description: String,
}

impl Task {
    pub fn new(metadata: TaskMetadata, path: PathBuf, description: String) -> Self {
        Self {
            metadata,
            path,
            description,
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskMetadata {
    pub id: TaskId,
    // pub status: TaskStatus,
    // pub priority: TaskPriority,
    // pub tags: Vec<String>,
    // pub reference: PathBuf,
}

impl TaskMetadata {
    pub fn new(id: TaskId) -> Self {
        Self { id }
    }
}

pub enum TaskStatus {
    Open,
    Closed,
}

pub enum TaskPriority {
    Low,
    Medium,
    High,
}
