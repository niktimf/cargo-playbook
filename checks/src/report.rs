//! What a check reports: the findings and the unchecked rules of each file.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use proc_macro2::LineColumn;

use crate::rule::Rule;

/// One place where a file breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    line: NonZeroUsize,
    rule: Rule,
    message: String,
}

impl Finding {
    /// The line a finding about the whole file points at: the first one.
    const WHOLE_FILE_LINE: NonZeroUsize = NonZeroUsize::MIN;

    /// A finding of `rule` at `line`.
    pub(crate) const fn new(
        line: NonZeroUsize,
        rule: Rule,
        message: String,
    ) -> Self {
        Self {
            line,
            rule,
            message,
        }
    }

    /// A finding about the whole file, such as its size.
    pub(crate) const fn whole_file(rule: Rule, message: String) -> Self {
        Self::new(Self::WHOLE_FILE_LINE, rule, message)
    }

    /// The finding for a file that does not parse.
    pub(crate) fn syntax(error: &syn::Error) -> Self {
        let line = Self::line_at(error.span().start());
        let message = error.to_string();
        Self::new(line, Rule::Syntax, message)
    }

    /// The line of a finding at `position`. proc-macro2 counts lines from 1;
    /// a position without a line points at the first line, as a finding
    /// about the whole file does.
    pub(crate) fn line_at(position: LineColumn) -> NonZeroUsize {
        NonZeroUsize::new(position.line).unwrap_or(Self::WHOLE_FILE_LINE)
    }

    /// The line the finding points at, counted from 1.
    pub const fn line(&self) -> NonZeroUsize {
        self.line
    }

    /// The rule the file breaks.
    pub const fn rule(&self) -> Rule {
        self.rule
    }

    /// What is wrong, for a person.
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// What one rule gives for a file.
#[derive(Debug)]
pub(crate) enum Verdict {
    /// The rule ran: the places where the file breaks it.
    Ran(Vec<Finding>),
    /// The rule needs a syntax tree, and the file does not parse.
    NotRun(Rule),
}

/// What the check of one file found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    path: PathBuf,
    findings: Vec<Finding>,
    unchecked: Vec<Rule>,
}

impl FileReport {
    /// The report of the file at `path` before any rule ran.
    pub(crate) const fn new(path: PathBuf) -> Self {
        Self {
            path,
            findings: Vec::new(),
            unchecked: Vec::new(),
        }
    }

    /// This report with what one more rule gave.
    pub(crate) fn with(mut self, verdict: Verdict) -> Self {
        match verdict {
            Verdict::Ran(findings) => self.findings.extend(findings),
            Verdict::NotRun(rule) => self.unchecked.push(rule),
        }
        self
    }

    /// The path of the file, as the check got it.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The places where the file breaks a rule, in the order of the rules.
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// The rules that could not run because the file does not parse. A
    /// rule the file exempts with its marker is not listed.
    pub fn unchecked(&self) -> &[Rule] {
        &self.unchecked
    }
}

/// What the check of every file found, in the order of the files it got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    files: Vec<FileReport>,
}

impl Report {
    /// The report of the checked files, in the order the check got them.
    pub(crate) const fn new(files: Vec<FileReport>) -> Self {
        Self { files }
    }

    /// The report of each file.
    pub fn files(&self) -> &[FileReport] {
        &self.files
    }

    /// Whether no file breaks a rule. A rule that could not run is not a
    /// finding.
    pub fn is_clean(&self) -> bool {
        self.files.iter().all(|file| file.findings.is_empty())
    }

    /// The number of findings in every file.
    pub fn finding_count(&self) -> usize {
        self.files.iter().map(|file| file.findings.len()).sum()
    }

    /// The number of rules that could not run, over every file.
    pub fn unchecked_count(&self) -> usize {
        self.files.iter().map(|file| file.unchecked.len()).sum()
    }
}
