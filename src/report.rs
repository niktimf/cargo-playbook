//! The report: one line per finding for a person, or one JSON document for
//! a script or an agent.

use std::io::{self, Write};

use cargo_playbook_checks::{Description, FileReport, Report, describe};
use serde::Serialize;

use crate::cli::Format;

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

/// The lines of the text report for one file: one per finding, and one for
/// the rules that could not run.
fn text_lines(file: &FileReport) -> impl Iterator<Item = String> + '_ {
    let path = &file.path;
    let findings = file.findings.iter().map(move |finding| {
        format!(
            "{}:{}: {} [{}]",
            path.display(),
            finding.line,
            finding.message,
            finding.rule
        )
    });
    let unchecked = (!file.unchecked.is_empty()).then(|| {
        let rules = file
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

fn write_text(out: &mut impl Write, report: &Report) -> io::Result<()> {
    let lines = report.files.iter().flat_map(text_lines);
    let findings = report
        .files
        .iter()
        .map(|file| file.findings.len())
        .sum::<usize>();
    let unchecked = report
        .files
        .iter()
        .map(|file| file.unchecked.len())
        .sum::<usize>();
    let summary = format!(
        "cargo playbook: {} files checked, findings: {findings}, \
         unchecked rules: {unchecked}",
        report.files.len()
    );
    lines
        .chain([summary])
        .try_for_each(|line| writeln!(out, "{line}"))
}

fn write_json(out: &mut impl Write, report: &Report) -> io::Result<()> {
    let findings = report
        .files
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
    let unchecked = report
        .files
        .iter()
        .filter(|file| !file.unchecked.is_empty())
        .map(|file| {
            let rules =
                file.unchecked.iter().map(|&rule| rule.into()).collect();
            JsonUnchecked {
                file: file.path.display().to_string(),
                rules,
            }
        })
        .collect();
    let json = JsonReport {
        files: report.files.len(),
        findings,
        unchecked,
    };
    serde_json::to_writer_pretty(&mut *out, &json)?;
    writeln!(out)
}

/// Writes the findings of every checked file in `format`.
pub(crate) fn write(
    out: &mut impl Write,
    format: Format,
    report: &Report,
) -> io::Result<()> {
    match format {
        Format::Text => write_text(out, report),
        Format::Json => write_json(out, report),
    }
}

/// Writes every rule with what it asks for and its marker.
pub(crate) fn write_rules(out: &mut impl Write) -> io::Result<()> {
    describe()
        .into_iter()
        .try_for_each(|Description { rule, summary }| {
            writeln!(out, "{rule}\n    {summary}")?;
            writeln!(out, "    exempt a file: {}<reason>", rule.marker())
        })
}
