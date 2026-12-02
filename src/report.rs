//! The report: one line per finding for a person, or one JSON document for
//! a script or an agent.

use std::io::{self, Write};
use std::path::PathBuf;

use cargo_playbook_domain::{Description, FileReport, describe};
use serde::Serialize;

use crate::cli::Format;

/// What the check of one file found.
#[derive(Debug)]
pub(crate) struct Checked {
    /// The path of the file, relative to the checked root.
    pub(crate) path: PathBuf,
    pub(crate) report: FileReport,
}

impl Checked {
    /// The lines of the text report for the file: one per finding, and one
    /// for the rules that could not run.
    fn text_lines(&self) -> impl Iterator<Item = String> + '_ {
        let path = &self.path;
        let findings = self.report.findings.iter().map(move |finding| {
            format!(
                "{}:{}: {} [{}]",
                path.display(),
                finding.line,
                finding.message,
                finding.rule
            )
        });
        let unchecked = (!self.report.unchecked.is_empty()).then(|| {
            let rules = self
                .report
                .unchecked
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{}: {rules} not checked: the file does not parse",
                path.display()
            )
        });
        findings.chain(unchecked)
    }
}

/// One finding in the JSON report.
#[derive(Debug, Serialize)]
struct JsonFinding<'a> {
    file: String,
    line: usize,
    rule: &'static str,
    message: &'a str,
}

/// The rules of one file that could not run, in the JSON report.
#[derive(Debug, Serialize)]
struct JsonUnchecked {
    file: String,
    rules: Vec<&'static str>,
}

/// The JSON report.
#[derive(Debug, Serialize)]
struct JsonReport<'a> {
    files: usize,
    findings: Vec<JsonFinding<'a>>,
    unchecked: Vec<JsonUnchecked>,
}

fn write_text(out: &mut impl Write, checked: &[Checked]) -> io::Result<()> {
    let lines = checked.iter().flat_map(Checked::text_lines);
    let findings = checked
        .iter()
        .map(|file| file.report.findings.len())
        .sum::<usize>();
    let unchecked = checked
        .iter()
        .map(|file| file.report.unchecked.len())
        .sum::<usize>();
    let summary = format!(
        "cargo playbook: {} files checked, findings: {findings}, \
         unchecked rules: {unchecked}",
        checked.len()
    );
    lines
        .chain([summary])
        .try_for_each(|line| writeln!(out, "{line}"))
}

fn write_json(out: &mut impl Write, checked: &[Checked]) -> io::Result<()> {
    let findings = checked
        .iter()
        .flat_map(|file| {
            file.report.findings.iter().map(|finding| JsonFinding {
                file: file.path.display().to_string(),
                line: finding.line,
                rule: finding.rule.into(),
                message: &finding.message,
            })
        })
        .collect();
    let unchecked = checked
        .iter()
        .filter(|file| !file.report.unchecked.is_empty())
        .map(|file| {
            let rules = file
                .report
                .unchecked
                .iter()
                .map(|&rule| rule.into())
                .collect();
            JsonUnchecked {
                file: file.path.display().to_string(),
                rules,
            }
        })
        .collect();
    let report = JsonReport {
        files: checked.len(),
        findings,
        unchecked,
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
    describe()
        .into_iter()
        .try_for_each(|Description { rule, summary }| {
            writeln!(out, "{rule}\n    {summary}")?;
            writeln!(out, "    exempt a file: // {rule}: <reason>")
        })
}
