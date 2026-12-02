//! The checks of `cargo playbook`: pure functions from the text of one Rust
//! source file to the places where it breaks a rule and the rules it could
//! not be checked against. Finding the files,
//! reading them, the configuration and the report belong to the binary.

mod check;
mod item_order;
mod rule;
mod size;
mod source;
mod tokens;

pub use check::{FileReport, Limits, check};
pub use rule::{Finding, Rule};
