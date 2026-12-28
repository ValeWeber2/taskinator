use crate::storage::task_repository::TaskRepository;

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
}
