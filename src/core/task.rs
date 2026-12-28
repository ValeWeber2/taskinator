use std::path::PathBuf;

#[derive(Default)]
pub struct TaskId(pub u64);

impl std::fmt::Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub struct Task {
    pub id: TaskId,
    pub path: PathBuf,
    // pub status: TaskStatus,
    // pub priority: TaskPriority,
    // pub tags: Vec<String>,
    // pub reference: PathBuf,
    pub description: String,
}

impl Task {
    pub fn new(id: TaskId, path: PathBuf, description: String) -> Self {
        Self {
            id,
            path,
            description,
        }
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
