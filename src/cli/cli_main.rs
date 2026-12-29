use crate::{
    cli::args::{Cli, CliError, cli_args},
    service::task_service::TaskService,
    storage::task_repository::TaskRepository,
};

type CliRuntimeError = CliError;

/// Parse Arguments
/// Execute Command
/// Error Handling
pub fn run() -> Result<(), CliRuntimeError> {
    let cli: Cli = cli_args();
    let task_service = TaskService::new(TaskRepository::default());

    if cli.debug {
        println!("Running {:?}\n", cli);
    }

    cli.run_command(&task_service)?;

    Ok(())
}
