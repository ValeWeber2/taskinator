use crate::cli::args::{Cli, cli_args};

type CliRuntimeError = Box<dyn std::error::Error>;

/// Parse Arguments
/// Execute Command
/// Error Handling
pub fn run() -> Result<(), CliRuntimeError> {
    let cli: Cli = cli_args();

    if cli.debug {
        println!("Running {:?}", cli);
    }

    cli.run_command()?;

    println!("Hello, world!");

    Ok(())
}
