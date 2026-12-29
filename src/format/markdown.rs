use thiserror::Error;

use std::path::PathBuf;

use crate::core::{task::Task, task_metadata::TaskMetadata};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Invalid frontmatter")]
    Frontmatter,
    #[error("Could not deserialize")]
    Deserialization,
    #[error("Could not serialize")]
    Serialization,
}

pub fn parse_task(text: &str, path: PathBuf) -> Result<Task, ParseError> {
    let (frontmatter, body) = separate_yaml_from_markdown(text).ok_or(ParseError::Frontmatter)?;

    let metadata = parse_frontmatter(frontmatter)?;

    Ok(Task::new(metadata, path, body.trim().to_string()))
}

pub fn serialize_task(task: &Task) -> Result<String, ParseError> {
    let frontmatter =
        serde_yaml::to_string(&task.metadata).map_err(|_| ParseError::Serialization)?;

    let markdown = format!("---\n{}---\n{}", frontmatter, task.body);

    Ok(markdown)
}

fn separate_yaml_from_markdown(text: &str) -> Option<(&str, &str)> {
    let prefix_stripped = text.strip_prefix("---")?;
    let (frontmatter, body) = prefix_stripped.trim().split_once("---")?;

    Some((frontmatter, body))
}

fn parse_frontmatter(frontmatter: &str) -> Result<TaskMetadata, ParseError> {
    serde_yaml::from_str(frontmatter).map_err(|_| ParseError::Deserialization)
}

#[cfg(test)]
mod test {
    use std::path::PathBuf;

    use crate::{
        core::{
            task::Task,
            task_id::TaskId,
            task_metadata::{TaskMetadata, TaskPriority, TaskStatus},
        },
        format::markdown::{parse_task, serialize_task},
    };

    #[test]
    fn markdown() {
        let path = PathBuf::from("tasks/Task123.md");
        let metadata = TaskMetadata {
            id: TaskId(123),
            priority: TaskPriority::Medium,
            status: TaskStatus::Open,
            tags: Vec::new(),
            title: String::from("Fix Bugs"),
        };
        let task = Task {
            metadata,
            path: path.clone(),
            body: String::from("# Fix Bugs\n Bugs have been reported. They need to be fixed"),
        };

        let serialized: String = serialize_task(&task).unwrap();
        let parsed: Task = parse_task(&serialized, path).unwrap();

        assert_eq!(task, parsed);
    }
}
