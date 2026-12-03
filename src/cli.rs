//! Command-line arguments.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::config::Settings;

/// How the report is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Format {
    /// One line per finding, for a person.
    Text,
    /// One JSON document, for a script or an agent.
    Json,
}

/// Arguments of `cargo playbook`.
#[derive(Debug, clap::Args)]
#[command(version, about)]
pub(crate) struct Args {
    /// Directory to check; the limits in its Cargo.toml apply.
    #[arg(long, default_value = ".")]
    pub(crate) root: PathBuf,
    /// How to report.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub(crate) format: Format,
    #[command(flatten)]
    pub(crate) settings: Settings,
    /// List the rules and exit without checking; takes no other option.
    #[arg(
        long,
        conflicts_with_all = [
            "root",
            "format",
            "max_code_lines",
            "max_visible_items",
        ]
    )]
    pub(crate) rules: bool,
}

/// Cargo runs a subcommand as `cargo-playbook playbook <arguments>`.
#[derive(Debug, Parser)]
#[command(name = "cargo", bin_name = "cargo")]
pub(crate) enum Cargo {
    /// Check the shape of the Rust source files of a workspace.
    Playbook(Args),
}
