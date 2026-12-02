//! The files of a workspace checked against every rule.

use std::num::NonZeroUsize;
use std::path::Path;

use crate::report::{FileReport, Finding, Report, Verdict};
use crate::rule::{FileRule, Rule};
use crate::rules;
use crate::source::{Markers, SourceFile, SourceText};

/// The limits of the `file-size` and `file-api` rules.
///
/// A limit is at least 1: with 0 lines only a file without code passes, and
/// with 0 items only a crate of one file, since an item another file uses
/// is visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    code_lines: NonZeroUsize,
    visible_items: NonZeroUsize,
}

impl Limits {
    /// The limits `cargo playbook` applies unless a project sets its own.
    pub const DEFAULT: Self = Self {
        code_lines: NonZeroUsize::new(250).unwrap(),
        visible_items: NonZeroUsize::new(5).unwrap(),
    };

    /// Limits of `code_lines` per file and `visible_items` per file.
    pub const fn new(
        code_lines: NonZeroUsize,
        visible_items: NonZeroUsize,
    ) -> Self {
        Self {
            code_lines,
            visible_items,
        }
    }

    /// The most code lines a file may hold.
    pub const fn code_lines(self) -> NonZeroUsize {
        self.code_lines
    }

    /// The most top-level items a file may make visible outside it.
    pub const fn visible_items(self) -> NonZeroUsize {
        self.visible_items
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One file as the rules see it: its path, its markers and its syntax
/// tree, or the error that stopped the parser.
struct FileCheck<'a> {
    path: &'a Path,
    markers: Markers,
    parsed: Result<SourceFile, syn::Error>,
}

impl<'a> FileCheck<'a> {
    fn new(source: &'a SourceText) -> Self {
        let markers = Markers::read(&source.text);
        let parsed = SourceFile::parse(&source.text);
        Self {
            path: &source.path,
            markers,
            parsed,
        }
    }

    /// Whether the file carries the marker of `rule`.
    fn exempts(&self, rule: Rule) -> bool {
        self.markers.exempts(rule)
    }

    /// What the `syntax` rule gives for the file.
    fn syntax(&self) -> Verdict {
        match &self.parsed {
            Ok(_) => Verdict::Ran(Vec::new()),
            Err(error) => Verdict::Ran(vec![Finding::syntax(error)]),
        }
    }

    /// What `rule` gives for the file: its findings, or nothing when the
    /// file has no syntax tree to read.
    fn verdict(&self, rule: &dyn FileRule) -> Verdict {
        self.parsed
            .as_ref()
            .map(|file| rule.check(file))
            .map_or_else(|_| Verdict::NotRun(rule.rule()), Verdict::Ran)
    }

    /// The report of the file: the `syntax` verdict, then the verdict of
    /// each of `rules` the file does not exempt.
    fn report(&self, rules: &[Box<dyn FileRule>]) -> FileReport {
        let syntax = (!self.exempts(Rule::Syntax)).then(|| self.syntax());
        let verdicts = rules
            .iter()
            .filter(|rule| !self.exempts(rule.rule()))
            .map(|rule| self.verdict(rule.as_ref()));
        let path = self.path.to_path_buf();
        syntax
            .into_iter()
            .chain(verdicts)
            .fold(FileReport::new(path), FileReport::with)
    }
}

/// Checks every file of `files` against every rule.
///
/// A rule whose marker comment a file carries is skipped for that file. A
/// file that does not parse gets a single `syntax` finding, unless it
/// carries the `syntax` marker, and the other rules it does not exempt are
/// reported as unchecked. The files are checked one after another: the
/// syntax tree of a file is dropped before the next one is parsed.
pub fn check(files: &[SourceText], limits: Limits) -> Report {
    let file_rules = rules::file_rules(limits);
    let files = files
        .iter()
        .map(|source| FileCheck::new(source).report(&file_rules))
        .collect();
    Report { files }
}
