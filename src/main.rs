fn main() {
    if let Err(error) = taskinator::cli::cli_main::run() {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    }
}
