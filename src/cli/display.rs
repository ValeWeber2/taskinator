use crate::{
    cli::display::ansi_format::*,
    core::{
        task::Task,
        task_metadata::{TaskPriority, TaskStatus},
    },
};
use std::{fmt::Write, io::IsTerminal};

const WIDTH_ID: usize = 3; // 3-digit ids
const WIDTH_PRIORITY: usize = 8; // 'priority'
const WIDTH_STATUS: usize = 6; // 'closed'
const MAX_WIDTH_TITLE: usize = 50;

fn use_color() -> bool {
    std::io::stdout().is_terminal()
    && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

pub fn format_task(task: &Task) -> String {
    let use_color = use_color();

    let mut output = String::new();

    if use_color {
        write!(
            output,
            "{overview_header}\n\
                {task_overview}\n\
                {overview_footer}\n\
                {BOLD}{PEACH}{title}{RESET}\n    \
                Path:  {TEXT_DIM}{path}{RESET}\n    \
                Tags:  {TEXT_DIM}{tags}{RESET}\n\n\
                {body}\n",
            overview_header = task_list_header(),
            overview_footer = task_list_footer(),
            task_overview = format_task_list_entry(task, use_color),
            title = task.metadata.title,
            path = task.path.display(),
            tags = format_tags(task),
            body = task.body.trim(),
        )
            .unwrap();
    } else {
        write!(
            output,
            "{overview_header}\n\
                {task_overview}\n\
                {overview_footer}\n\
                {title}\n    \
                Path:  {path}\n    \
                Tags:  {tags}\n\n\
                {body}\n",
            overview_header = task_list_header(),
            overview_footer = task_list_footer(),
            task_overview = format_task_list_entry(task, use_color),
            title = task.metadata.title,
            path = task.path.display(),
            tags = task.metadata.tags.join(", "),
            body = task.body.trim(),
        )
            .unwrap();
    }

    output
}

pub fn format_task_list(tasks: &[Task]) -> String {
    let use_color = use_color();

    let mut output = String::new();

    writeln!(output, "{}", task_list_header()).unwrap();

    for task in tasks {
        writeln!(output, "{}", format_task_list_entry(task, use_color)).unwrap();
    }

    writeln!(output, "{}", task_list_footer()).unwrap();

    output
}

fn task_list_header() -> String {
    let divider = "─".repeat(78);

    format!(
        "{:>WIDTH_ID$}  {:^WIDTH_PRIORITY$}  {:<WIDTH_STATUS$}  Title\n{}",
        "ID", "Priority", "Status", divider
    )
}

fn task_list_footer() -> String {
    let divider = "─".repeat(78);

    format!("{}\n", divider)
}

fn format_task_list_entry(task: &Task, use_color: bool) -> String {
    let priority_color = task.metadata.priority.color();
    let status_color = task.metadata.status.color();

    if use_color {
        format!(
            "{BLUE}{: >WIDTH_ID$}{RESET}  \
                {priority_color}{:^WIDTH_PRIORITY$}{RESET}  \
                {status_color}{:^WIDTH_STATUS$}{RESET}  \
                {ITALIC}{TEXT_NORMAL}{:.MAX_WIDTH_TITLE$}{RESET}",
            task.metadata.id.0,
            "⬤",
            task.metadata.status.to_string(),
            task.metadata.title,
        )
    } else {
        format!(
            "{: >WIDTH_ID$}  \
                {:^WIDTH_PRIORITY$}  \
                {:^WIDTH_STATUS$}  \
                {:.MAX_WIDTH_TITLE$}",
            task.metadata.id.0,
            task.metadata.priority.to_string(),
            task.metadata.status.to_string(),
            task.metadata.title,
        )
    }
}

pub fn format_tags(task: &Task) -> String {
    format!("{}", task.metadata.tags.join(", "))
}

trait AnsiColor {
    fn color(&self) -> &'static str;
}

impl AnsiColor for TaskPriority {
    fn color(&self) -> &'static str {
        match self {
            TaskPriority::Low => ansi_format::GREEN,
            TaskPriority::Medium => ansi_format::PEACH,
            TaskPriority::High => ansi_format::RED,
        }
    }
}

impl AnsiColor for TaskStatus {
    fn color(&self) -> &'static str {
        match self {
            TaskStatus::Open => ansi_format::YELLOW,
            TaskStatus::Closed => ansi_format::TEXT_DIM,
        }
    }
}

mod ansi_format {
    #![allow(dead_code)]

    pub const RESET: &str = "\x1b[0m";
    pub const ITALIC: &str = "\x1b[3m";
    pub const BOLD: &str = "\x1b[1m";

    macro_rules! ansi_rgb {
        ($r:literal, $g:literal, $b:literal) => {
            concat!(
                "\x1b[38;2;",
                stringify!($r),
                ";",
                stringify!($g),
                ";",
                stringify!($b),
                "m"
            )
        };
    }

    pub const PINK: &str = ansi_rgb!(245, 194, 231);
    pub const MAUVE: &str = ansi_rgb!(203, 166, 247);
    pub const RED: &str = ansi_rgb!(243, 139, 168);
    pub const PEACH: &str = ansi_rgb!(250, 179, 135);
    pub const YELLOW: &str = ansi_rgb!(249, 226, 175);
    pub const GREEN: &str = ansi_rgb!(166, 227, 161);
    pub const BLUE: &str = ansi_rgb!(137, 180, 250);
    pub const TEXT_NORMAL: &str = ansi_rgb!(166, 173, 200);
    pub const TEXT_DIM: &str = ansi_rgb!(147, 153, 178);
    pub const GRAY: &str = ansi_rgb!(88, 91, 112);
}
