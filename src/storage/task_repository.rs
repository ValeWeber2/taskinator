use std::{fs, io, path::PathBuf};

use crate::{
    core::{task::Task, task_id::TaskId},
    format::markdown::{parse_task, serialize_task},
};

const DEFAULT_TASK_DIR: &str = ".tasks";
const DEFAULT_TASK_FILENAME: &str = "Task";
const DEFAULT_TASK_FILE_ENDING: &str = ".md";

pub type RepositoryError = Box<dyn std::error::Error>;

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
            "{DEFAULT_TASK_FILENAME}{:0>2}{DEFAULT_TASK_FILE_ENDING}",
            id.0
        ));
        path
    }

    pub fn init(&self) -> Result<(), RepositoryError> {
        std::fs::create_dir(self.task_directory.clone())?;

        Ok(())
    }

    pub fn load(&self, id: TaskId) -> Result<Task, RepositoryError> {
        let path = self.task_path_from_id(id);
        self.load_by_path(&path)
    }

    fn load_by_path(&self, path: &PathBuf) -> Result<Task, RepositoryError> {
        let content = fs::read_to_string(path)?;
        let task = parse_task(&content, path.clone())?;

        Ok(task)
    }

    pub fn load_all(&self) -> Result<Vec<Task>, RepositoryError> {
        let paths: Vec<PathBuf> = self.list()?;
        let tasks: Vec<Task> = paths
            .iter()
            .filter_map(|path| self.load_by_path(path).ok())
            .collect();

        Ok(tasks)
    }

    fn list(&self) -> std::io::Result<Vec<PathBuf>> {
        fs::read_dir(&self.task_directory)?
            .map(|result| result.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, io::Error>>()
    }

    pub fn save(&self, task: &Task) -> Result<(), RepositoryError> {
        let serialized = serialize_task(task)?;

        fs::write(task.path.clone(), serialized)?;
        Ok(())
    }

    pub fn remove(&self, id: TaskId) -> Result<Task, RepositoryError> {
        let task = self.load(id)?;

        fs::remove_file(task.path.clone())?;
        Ok(task)
    }

    pub fn edit(&self, id: TaskId) -> Result<(), RepositoryError> {
        let path = self.task_path_from_id(id);

        open_editor(path)?;

        Ok(())
    }
}

fn open_editor(path: PathBuf) -> Result<std::process::ExitStatus, RepositoryError> {
    let editor = std::env::var_os("EDITOR").unwrap_or("vi".into());
    let status = std::process::Command::new(editor).arg(path).status()?;

    if !status.success() {
        return Err(Box::new(std::io::Error::other(
            "Editor exited unsuccessfully",
        )));
    }

    Ok(status)
}
