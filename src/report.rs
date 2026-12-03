//! The report: one line per finding for a person, or one JSON document for
//! a script or an agent.

use std::fmt;
use std::io::{self, Write};
use std::num::NonZeroUsize;

use cargo_playbook_checks::{FileReport, Finding, Report, describe};
use serde::Serialize;

use crate::cli::Format;

/// One finding in the JSON report.
#[derive(Debug, Serialize)]
struct JsonFinding<'a> {
    file: String,
    line: NonZeroUsize,
    rule: &'static str,
    message: &'a str,
}

impl<'a> JsonFinding<'a> {
    /// `finding` of the file at `path`.
    fn new(path: String, finding: &'a Finding) -> Self {
        let rule = finding.rule().into();
        Self {
            file: path,
            line: finding.line(),
            rule,
            message: finding.message(),
        }
    }

    /// The findings of `file`.
    fn of_file(file: &'a FileReport) -> impl Iterator<Item = Self> {
        let path = file.path().display().to_string();
        file.findings()
            .iter()
            .map(move |finding| Self::new(path.clone(), finding))
    }
}

/// The rules of one file that could not run, in the JSON report.
#[derive(Debug, Serialize)]
struct JsonUnchecked {
    file: String,
    rules: Vec<&'static str>,
}

impl JsonUnchecked {
    /// The rules that could not run on `file`; none for a file where every
    /// rule ran.
    fn of_file(file: &FileReport) -> Option<Self> {
        if file.unchecked().is_empty() {
            return None;
        }
        let path = file.path().display().to_string();
        let rules = file.unchecked().iter().map(|&rule| rule.into()).collect();
        Some(Self { file: path, rules })
    }
}

/// The JSON report.
#[derive(Debug, Serialize)]
struct JsonReport<'a> {
    files: usize,
    findings: Vec<JsonFinding<'a>>,
    unchecked: Vec<JsonUnchecked>,
}

impl<'a> From<&'a Report> for JsonReport<'a> {
    fn from(report: &'a Report) -> Self {
        let files = report.files().len();
        let findings = report
            .files()
            .iter()
            .flat_map(JsonFinding::of_file)
            .collect();
        let unchecked = report
            .files()
            .iter()
            .filter_map(JsonUnchecked::of_file)
            .collect();
        Self {
            files,
            findings,
            unchecked,
        }
    }
}

/// The text report: one line per finding, one for the rules of a file
/// that could not run, and a summary.
struct TextReport<'a>(&'a Report);

impl TextReport<'_> {
    /// Writes the lines of `file`.
    fn write_file(
        f: &mut fmt::Formatter<'_>,
        file: &FileReport,
    ) -> fmt::Result {
        let path = file.path().display();
        file.findings().iter().try_for_each(|finding| {
            let line = finding.line();
            let message = finding.message();
            let rule = finding.rule();
            writeln!(f, "{path}:{line}: {message} [{rule}]")
        })?;
        if file.unchecked().is_empty() {
            return Ok(());
        }
        let rules = file
            .unchecked()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(f, "{path}: {rules} not checked: the file does not parse")
    }
}

impl fmt::Display for TextReport<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(report) = self;
        report
            .files()
            .iter()
            .try_for_each(|file| Self::write_file(f, file))?;
        let files = report.files().len();
        let findings = report.finding_count();
        let unchecked = report.unchecked_count();
        writeln!(
            f,
            "cargo playbook: {files} files checked, findings: {findings}, \
             unchecked rules: {unchecked}"
        )
    }
}

/// Writes the findings of every checked file in `format`.
pub(crate) fn write(
    out: &mut impl Write,
    format: Format,
    report: &Report,
) -> io::Result<()> {
    match format {
        Format::Text => write!(out, "{}", TextReport(report)),
        Format::Json => {
            let json = JsonReport::from(report);
            serde_json::to_writer_pretty(&mut *out, &json)?;
            writeln!(out)
        }
    }
}

/// Writes every rule with what it asks for and its marker.
pub(crate) fn write_rules(out: &mut impl Write) -> io::Result<()> {
    describe().into_iter().try_for_each(|description| {
        let rule = description.rule();
        let summary = description.summary();
        writeln!(out, "{rule}\n    {summary}")?;
        writeln!(out, "    exempt a file: {}<reason>", rule.marker())
    })
}
