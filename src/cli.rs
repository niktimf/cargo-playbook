//! Command-line arguments.

use std::num::NonZeroUsize;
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
    /// Most code lines in a file; overrides Cargo.toml.
    #[arg(long, value_name = "LINES")]
    pub(crate) max_code_lines: Option<NonZeroUsize>,
    /// Most items a file makes visible outside it; overrides Cargo.toml.
    #[arg(long, value_name = "ITEMS")]
    pub(crate) max_visible_items: Option<NonZeroUsize>,
    /// List the rules and exit without checking.
    #[arg(long)]
    pub(crate) rules: bool,
}

impl Args {
    /// The limits given on the command line.
    pub(crate) const fn settings(&self) -> Settings {
        Settings {
            max_code_lines: self.max_code_lines,
            max_visible_items: self.max_visible_items,
        }
    }
}

/// Cargo runs a subcommand as `cargo-playbook playbook <arguments>`.
#[derive(Debug, Parser)]
#[command(name = "cargo", bin_name = "cargo")]
pub(crate) enum Cargo {
    /// Check the shape of the Rust source files of a workspace.
    Playbook(Args),
}
