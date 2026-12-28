use std::path::PathBuf;

use crate::core::task::{Task, TaskMetadata};

pub enum ParseError {
    Frontmatter,
    SerdeError,
}

pub fn parse_task(text: &str, path: PathBuf) -> Result<Task, ParseError> {
    let (frontmatter, body) = separate_yaml_from_markdown(text).ok_or(ParseError::Frontmatter)?;

    let metadata = parse_frontmatter(frontmatter)?;

    Ok(Task::new(
        metadata,
        path,
        body.to_string(),
    ))
}

fn separate_yaml_from_markdown(text: &str) -> Option<(&str, &str)> {
    let prefix_stripped = text.strip_prefix("---")?;
    let (frontmatter, body) = prefix_stripped.trim().split_once("---")?;

    Some((frontmatter, body))
}

fn parse_frontmatter(frontmatter: &str) -> Result<TaskMetadata, ParseError> {
    serde_yaml::from_str(frontmatter).map_err(|_| ParseError::SerdeError)
}
