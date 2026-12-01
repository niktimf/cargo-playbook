//! `cargo playbook`: checks the shape of the Rust source files of a
//! workspace.

mod app;
mod cli;
mod config;
mod report;
mod sources;

use std::process::ExitCode;

fn main() -> ExitCode {
    app::run()
}
