# Taskinator

A simple task-system. File-based and in the terminal, written in Rust.

Taskinator is inspired by [tatr](https://github.com/tsoding/tatr), with a simplified features set to fit my personal needs.

Tasks are stored as Markdown files in your repository, which makes them human-readable, human-editable, and fits into version-control workflows.

## Installation

### From source

**Requirement**:  [Cargo](https://www.rust-lang.org/tools/install).

```bash
git clone https://github.com/ValeWeber2/taskinator.git
cd taskinator

cargo install --path .
# OR using Just
just install
```

## Getting started

```bash
# First step: Initializing the repository
taskinator init

# Add a new task
taskinator add "My first task"

# See a list of your tasks
taskinator ls

# See details on a task of a given id
taskinator show 0

# For all the rest...
taskinator --help
```

## Task storage

Tasks are stored as markdown files in the repository (`.tasks/`).

Each task contains a YAML Frontmatter with task metadata (e.g. status, priority).

```md
---
id: <id>
title: <title>
status: (Open|Closed)
tags: <yaml-list-of-tags>
priority: (Low|Medium|High)
---
# <title>
<body>
```

### Version control
Tasks are stored in the `.tasks/` directory, which will be tracked by git unless added to `.gitignore`.

> [!WARNING]
> Currently, the ID system is naively implemented, which means that git branches may end up with Tasks of the same Ids. This will be fixed in the future.

## Project status

Taskinator is work in progress and as such there might be bugs, file formats may change, and new features might be added in the future. Use at your own risk, but don't forget to have fun.

### Known Issues
- Naive ID system. Diverging git branches may get Tasks with the same id.
