//! The checks of `cargo playbook`: pure functions from the text of one Rust
//! source file to the places where it breaks a rule and the rules it could
//! not be checked against. Finding the files,
//! reading them, the configuration and the report belong to the binary.

mod check;
mod rule;
mod rules;
mod source;

pub use check::{FileReport, Limits, check};
pub use rule::{Finding, Rule};
pub use rules::{Description, describe};
