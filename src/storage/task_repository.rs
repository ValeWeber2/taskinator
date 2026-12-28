use std::{fs, io, path::PathBuf};

use crate::{core::task::Task, format::markdown::parse_task};

const DEFAULT_TASK_DIR: &str = "tasks";

type RepositoryError = std::io::Error;

pub struct TaskRepository {
    task_directory: PathBuf,
}

impl Default for TaskRepository {
    fn default() -> Self {
        Self { task_directory: PathBuf::from(DEFAULT_TASK_DIR) }
    }
}

impl TaskRepository {
    pub fn new(task_directory: PathBuf) -> Self {
        Self { task_directory }
    }

    pub fn list(&self) -> Result<Vec<Task>, RepositoryError> {
        let paths: Vec<PathBuf> = self.get_task_paths()?;
        let tasks_files: Vec<(PathBuf, String)> = paths
            .iter()
            .filter_map(|path| {
                let content = fs::read_to_string(path).ok()?;
                Some((path.clone(), content))
            })
            .collect();
        let tasks: Vec<Task> = tasks_files
            .into_iter()
            .filter_map(|(path, content)| parse_task(&content, path).ok())
            .collect();
        Ok(tasks)
    }
    fn get_task_paths(&self) -> std::io::Result<Vec<PathBuf>> {
        fs::read_dir(&self.task_directory)?
            .map(|result| result.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, io::Error>>()
    }
    // pub fn load(&self, id: u64) -> Result<Task, RepositoryError>;
    // pub fn save(&self, task: &Task) -> Result<(), RepositoryError>;
    // pub fn remove(&self, id: u64) -> Result<(), RepositoryError>;
}

