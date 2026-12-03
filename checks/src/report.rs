//! What a check reports: the findings and the unchecked rules of each file.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use proc_macro2::LineColumn;

use crate::rule::Rule;

/// One place where a file breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The line the finding points at, counted from 1.
    pub line: NonZeroUsize,
    /// The rule the file breaks.
    pub rule: Rule,
    /// What is wrong, for a person.
    pub message: String,
}

impl Finding {
    /// The line a finding about the whole file points at: the first one.
    const WHOLE_FILE_LINE: NonZeroUsize = NonZeroUsize::MIN;

    /// A finding about the whole file, such as its size.
    pub(crate) const fn whole_file(rule: Rule, message: String) -> Self {
        let line = Self::WHOLE_FILE_LINE;
        Self {
            line,
            rule,
            message,
        }
    }

    /// The finding for a file that does not parse.
    pub(crate) fn syntax(error: &syn::Error) -> Self {
        let line = Self::line_at(error.span().start());
        let rule = Rule::Syntax;
        let message = error.to_string();
        Self {
            line,
            rule,
            message,
        }
    }

    /// The line of a finding at `position`. proc-macro2 counts lines from 1;
    /// a position without a line points at the first line, as a finding
    /// about the whole file does.
    pub(crate) fn line_at(position: LineColumn) -> NonZeroUsize {
        NonZeroUsize::new(position.line).unwrap_or(Self::WHOLE_FILE_LINE)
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
    /// The path of the file, as the check got it.
    pub path: PathBuf,
    /// The places where the file breaks a rule.
    pub findings: Vec<Finding>,
    /// The rules that could not run because the file does not parse. A
    /// rule the file exempts with its marker is not listed.
    pub unchecked: Vec<Rule>,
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
}

/// What the check of every file found, in the order of the files it got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The report of each file.
    pub files: Vec<FileReport>,
}

impl Report {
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
