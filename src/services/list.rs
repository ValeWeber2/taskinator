use std::{fs, io, path::PathBuf};

const DIRNAME: &str = "tasks";

pub fn list_service() -> Result<(), Box<dyn std::error::Error>> {
    list_tasks()?.iter().for_each(|task| println!("{:?}", task));
    Ok(())
}

pub fn list_tasks() -> std::io::Result<Vec<PathBuf>> {
    fs::read_dir(format!("./{}", DIRNAME))?
        .map(|result| result.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, io::Error>>()
}
