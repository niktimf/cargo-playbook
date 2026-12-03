//! Tests of the crate through its public API: `check` and `describe`.

mod item_order;
mod item_order_properties;
mod limit_properties;
mod rules;
mod size;
mod syntax;
mod text_properties;

use std::path::PathBuf;

use cargo_playbook_checks::{FileReport, Limits, SourceText, check};

/// The report of `text` checked as the only file of a workspace.
#[expect(
    clippy::expect_used,
    reason = "check returns one report for each file it gets, so one file \
              gives one report"
)]
fn check_one(text: &str, limits: Limits) -> FileReport {
    let source = SourceText {
        path: PathBuf::from("src/lib.rs"),
        text: text.to_owned(),
    };
    let report = check(&[source], limits);
    report
        .files()
        .first()
        .cloned()
        .expect("check reports every file it gets")
}
