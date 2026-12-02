//! The checks of `cargo playbook`: pure functions from the texts of the
//! Rust source files of a workspace to the places where they break a rule
//! and the rules a file could not be checked against. Finding the files,
//! reading them, the configuration and the report belong to the binary.

mod check;
mod report;
mod rule;
mod rules;
mod source;

pub use check::{Limits, check};
pub use report::{FileReport, Finding, Report};
pub use rule::Rule;
pub use rules::{Description, describe};
pub use source::SourceText;
