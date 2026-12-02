//! One file checked against every rule.

use std::num::NonZeroUsize;

use strum::IntoEnumIterator;

use crate::rule::{Finding, Rule};
use crate::source::{Markers, SourceFile};
use crate::{item_order, size};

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

/// What one rule gives for a file.
#[derive(Debug)]
enum Verdict {
    /// The rule ran: the places where the file breaks it.
    Ran(Vec<Finding>),
    /// The rule needs a syntax tree, and the file does not parse.
    NotRun(Rule),
}

/// What the check of one file found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileReport {
    /// The places where the file breaks a rule.
    pub findings: Vec<Finding>,
    /// The rules that could not run because the file does not parse. A
    /// rule the file exempts with its marker is not listed.
    pub unchecked: Vec<Rule>,
}

impl FileReport {
    /// This report with what one more rule gave.
    fn with(mut self, verdict: Verdict) -> Self {
        match verdict {
            Verdict::Ran(findings) => self.findings.extend(findings),
            Verdict::NotRun(rule) => self.unchecked.push(rule),
        }
        self
    }
}

impl FromIterator<Verdict> for FileReport {
    fn from_iter<I: IntoIterator<Item = Verdict>>(verdicts: I) -> Self {
        verdicts.into_iter().fold(Self::default(), Self::with)
    }
}

/// One file and the limits it is checked against: everything the rules
/// read.
struct FileCheck {
    markers: Markers,
    parsed: Result<SourceFile, syn::Error>,
    limits: Limits,
}

impl FileCheck {
    /// Whether the file carries the marker of `rule`.
    fn exempts(&self, rule: Rule) -> bool {
        self.markers.exempts(rule)
    }

    /// What `rule` gives for the file.
    fn verdict(&self, rule: Rule) -> Verdict {
        match (&self.parsed, rule) {
            (Err(error), Rule::Syntax) => {
                Verdict::Ran(vec![Finding::syntax(error)])
            }
            (Ok(_), Rule::Syntax) => Verdict::Ran(Vec::new()),
            (Err(_), _) => Verdict::NotRun(rule),
            (Ok(source), Rule::FileSize) => {
                let findings = size::code_lines(source, self.limits.code_lines)
                    .into_iter()
                    .collect();
                Verdict::Ran(findings)
            }
            (Ok(source), Rule::FileApi) => {
                let findings =
                    size::visible_items(source, self.limits.visible_items)
                        .into_iter()
                        .collect();
                Verdict::Ran(findings)
            }
            (Ok(source), Rule::ItemOrder) => {
                let findings = item_order::findings(source);
                Verdict::Ran(findings)
            }
        }
    }
}

/// Checks the text of one source file against every rule.
///
/// A rule whose marker comment the file carries is skipped. A file that
/// does not parse gets a single `syntax` finding, unless it carries the
/// `syntax` marker, and the other rules it does not exempt are reported
/// as unchecked.
pub fn check(text: &str, limits: Limits) -> FileReport {
    let markers = Markers::read(text);
    let parsed = SourceFile::parse(text);
    let file = FileCheck {
        markers,
        parsed,
        limits,
    };
    Rule::iter()
        .filter(|rule| !file.exempts(*rule))
        .map(|rule| file.verdict(rule))
        .collect()
}
