//! The report: one line per finding for a person, or one JSON document for
//! a script or an agent.

use std::io::{self, Write};
use std::path::PathBuf;

use cargo_playbook_domain::{Finding, Rule};
use serde::Serialize;

use crate::cli::Format;

/// The findings of one file.
#[derive(Debug)]
pub(crate) struct Checked {
    /// The path of the file, relative to the checked root.
    pub(crate) path: PathBuf,
    pub(crate) findings: Vec<Finding>,
}

/// One finding in the JSON report.
#[derive(Debug, Serialize)]
struct JsonFinding<'a> {
    file: String,
    line: usize,
    rule: &'static str,
    message: &'a str,
}

/// The JSON report.
#[derive(Debug, Serialize)]
struct JsonReport<'a> {
    files: usize,
    findings: Vec<JsonFinding<'a>>,
}

fn write_text(out: &mut impl Write, checked: &[Checked]) -> io::Result<()> {
    let lines = checked.iter().flat_map(|file| {
        file.findings.iter().map(|finding| {
            format!(
                "{}:{}: {} [{}]",
                file.path.display(),
                finding.line,
                finding.message,
                finding.rule
            )
        })
    });
    let count = checked
        .iter()
        .map(|file| file.findings.len())
        .sum::<usize>();
    lines
        .chain([format!(
            "cargo playbook: {} files checked, findings: {count}",
            checked.len()
        )])
        .try_for_each(|line| writeln!(out, "{line}"))
}

fn write_json(out: &mut impl Write, checked: &[Checked]) -> io::Result<()> {
    let findings = checked
        .iter()
        .flat_map(|file| {
            file.findings.iter().map(|finding| JsonFinding {
                file: file.path.display().to_string(),
                line: finding.line,
                rule: finding.rule.into(),
                message: &finding.message,
            })
        })
        .collect();
    let report = JsonReport {
        files: checked.len(),
        findings,
    };
    serde_json::to_writer_pretty(&mut *out, &report)?;
    writeln!(out)
}

/// Writes the findings of every checked file in `format`.
pub(crate) fn write(
    out: &mut impl Write,
    format: Format,
    checked: &[Checked],
) -> io::Result<()> {
    match format {
        Format::Text => write_text(out, checked),
        Format::Json => write_json(out, checked),
    }
}

/// Writes every rule with what it asks for and its marker.
pub(crate) fn write_rules(out: &mut impl Write) -> io::Result<()> {
    Rule::ALL.into_iter().try_for_each(|rule| {
        writeln!(out, "{rule}\n    {}", rule.summary())?;
        writeln!(out, "    exempt a file: // {rule}: <reason>")
    })
}
