mod cli;
mod tui;

use std::process::ExitCode;

fn main() -> ExitCode {
    let project = cli::parse_args().unwrap_or_else(|error| error.exit());
    match cli::run(project) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
