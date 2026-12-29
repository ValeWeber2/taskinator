use crate::cli::args::{Cli, CliError, cli_args};

type CliRuntimeError = CliError;

/// Parse Arguments
/// Execute Command
/// Error Handling
pub fn run() -> Result<(), CliRuntimeError> {
    let cli: Cli = cli_args();

    if cli.debug {
        println!("Running {:?}\n", cli);
    }

    cli.run_command()?;

    Ok(())
}
