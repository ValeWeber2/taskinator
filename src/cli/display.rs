use crate::core::{task::Task, task_metadata::TaskPriority};
use std::fmt::Write;

const WIDTH_ID: usize = 3; // 3-digit ids
const WIDTH_PRIORITY: usize = 8; // 'priority'
const WIDTH_STATUS: usize = 6; // 'closed'
const MAX_WIDTH_TITLE: usize = 50;

pub fn format_task(task: &Task) -> String {
    let mut output = String::new();
    let divider = "─".repeat(50);

    write!(
        output,
        "{BOLD}{YELLOW}#{id} - {title}{RESET}\n\
            {divider}\n\
            Priority  {priority}\n\
            Status    {status}\n\
            Path      {path}\n\
            {divider}\n\n\
            {body}\n",
        id = task.metadata.id,
        title = task.metadata.title,
        priority = task.metadata.priority,
        status = task.metadata.status,
        path = task.path.display(),
        body = task.body.trim(),
    )
    .unwrap();

    output
}

pub fn format_task_list(tasks: &[Task]) -> String {
    let mut output = String::new();
    let divider = "─".repeat(78);

    writeln!(
        output,
        "{BOLD}{:>WIDTH_ID$}  {:^WIDTH_PRIORITY$}  {:<WIDTH_STATUS$}  Title{RESET}",
        "ID", "Priority", "Status"
    )
    .unwrap();
    writeln!(output, "{}", divider).unwrap();

    for task in tasks {
        writeln!(output, "{}", format_task_list_entry(task)).unwrap();
    }

    output
}

fn format_task_list_entry(task: &Task) -> String {
    let priority_color = priority_color(task.metadata.priority);

    format!(
        "{YELLOW}{: >WIDTH_ID$}{RESET}  \
            {priority_color}{:^WIDTH_PRIORITY$}{RESET}  \
            {:^WIDTH_STATUS$}  \
            {ITALIC}{:.MAX_WIDTH_TITLE$}{RESET}",
        task.metadata.id.0,
        "⬤",
        task.metadata.status.to_string(),
        task.metadata.title,
    )
}

fn priority_color(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::Low => "\x1b[38;2;166;227;161m",
        TaskPriority::Medium => "\x1b[38;2;250;179;135m",
        TaskPriority::High => "\x1b[38;2;243;139;168m",
    }
}

const RESET: &str = "\x1b[0m";
const ITALIC: &str = "\x1b[3m";
const BOLD: &str = "\x1b[1m";
const YELLOW: &str = "\x1b[33m";
