//! `cargo das hear games/lowlight/client/sounds/lowlight.sounds [name ...]`

use std::process::ExitCode;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match das_hear::hear(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("FAILED {problem}");
            ExitCode::FAILURE
        }
    }
}
