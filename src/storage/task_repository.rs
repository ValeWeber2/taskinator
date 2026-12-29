use std::{
    fs,
    path::{Path, PathBuf},
};

use thiserror::Error;

use crate::{
    core::{task::Task, task_id::TaskId},
    format::markdown::{ParseError, parse_task, serialize_task},
};

const DEFAULT_TASK_DIR: &str = ".tasks";
const DEFAULT_TASK_FILE_NAME: &str = "Task";
const DEFAULT_TASK_FILE_ENDING: &str = ".md";

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parsing Error: {0}")]
    Parsing(#[from] ParseError),

    #[error("The Taskinator Repository was not initialized, please run `taskinator init`")]
    NotInitialized,
}

/// Owns persistence: reading, writing, deleting.
pub struct TaskRepository {
    task_directory: PathBuf,
}

impl Default for TaskRepository {
    fn default() -> Self {
        Self {
            task_directory: PathBuf::from(DEFAULT_TASK_DIR),
        }
    }
}

impl TaskRepository {
    pub fn new(task_directory: PathBuf) -> Self {
        Self { task_directory }
    }

    pub fn task_path_from_id(&self, id: TaskId) -> PathBuf {
        let mut path = self.task_directory.clone();
        path.push(format!(
            "{DEFAULT_TASK_FILE_NAME}{:0>2}{DEFAULT_TASK_FILE_ENDING}",
            id.0
        ));
        path
    }

    pub fn init(&self) -> Result<(), RepositoryError> {
        fs::create_dir(&self.task_directory).map_err(RepositoryError::Io)?;

        Ok(())
    }

    fn init_check(&self) -> Result<(), RepositoryError> {
        if !&self.task_directory.exists() {
            return Err(RepositoryError::NotInitialized);
        }
        Ok(())
    }

    fn list(&self) -> Result<Vec<PathBuf>, RepositoryError> {
        self.init_check()?;

        fs::read_dir(&self.task_directory)?
            .map(|result| match result {
                Ok(entry) => Ok(entry.path()),
                Err(error) => Err(RepositoryError::Io(error)),
            })
            .collect::<Result<Vec<_>, RepositoryError>>()
    }

    pub fn load(&self, id: TaskId) -> Result<Task, RepositoryError> {
        let path = self.task_path_from_id(id);
        self.load_by_path(&path)
    }

    fn load_by_path(&self, path: &Path) -> Result<Task, RepositoryError> {
        self.init_check()?;

        let content = fs::read_to_string(path).map_err(RepositoryError::Io)?;
        let task = parse_task(&content, path.to_path_buf()).map_err(RepositoryError::Parsing)?;

        Ok(task)
    }

    pub fn load_all(&self) -> Result<Vec<Task>, RepositoryError> {
        self.list()?
            .iter()
            .filter(|path| self.is_task_file(path))
            .map(|path| self.load_by_path(path))
            .collect()
    }

    fn is_task_file(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return false;
        };

        name.strip_prefix(DEFAULT_TASK_FILE_NAME)
            .and_then(|s| s.strip_suffix(DEFAULT_TASK_FILE_ENDING))
            .is_some_and(|id| id.parse::<TaskId>().is_ok())
    }

    pub fn save(&self, task: &Task) -> Result<(), RepositoryError> {
        self.init_check()?;

        let serialized = serialize_task(task).map_err(RepositoryError::Parsing)?;

        fs::write(&task.path, serialized).map_err(RepositoryError::Io)?;

        Ok(())
    }

    pub fn remove(&self, id: TaskId) -> Result<Task, RepositoryError> {
        self.init_check()?;

        let task = self.load(id)?;

        fs::remove_file(&task.path).map_err(RepositoryError::Io)?;
        Ok(task)
    }
}
