mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = presentation::run() {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
