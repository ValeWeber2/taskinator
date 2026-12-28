use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskMetadata {
    pub id: TaskId,
    pub title: String,
    // pub status: TaskStatus,
    // pub priority: TaskPriority,
    // pub tags: Vec<String>,
    // pub reference: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskId(pub u64);

impl std::fmt::Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TaskMetadata {
    pub fn new(id: TaskId, title: String) -> Self {
        Self { id, title }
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
