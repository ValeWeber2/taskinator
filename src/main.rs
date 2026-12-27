use crate::arguments::cli;

pub mod arguments;
pub mod services;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = cli();

    if cli.debug {
        println!("Running {:?}", cli);
    }

    cli.run_subcommand()?;

    println!("Hello, world!");

    Ok(())
}
