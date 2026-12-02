//! One file checked against every rule.

use std::num::NonZeroUsize;

use crate::rule::{Finding, Rule};
use crate::source::{Source, is_marked};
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

/// One file and the limits it is checked against: everything the rules
/// read.
struct FileCheck<'a> {
    text: &'a str,
    parsed: Result<Source, syn::Error>,
    limits: Limits,
}

impl FileCheck<'_> {
    /// Whether the file carries the marker of `rule`.
    fn exempts(&self, rule: Rule) -> bool {
        is_marked(self.text, rule)
    }

    /// The findings of `rule` in the file.
    fn findings(&self, rule: Rule) -> Vec<Finding> {
        match (&self.parsed, rule) {
            (Err(error), Rule::Syntax) => vec![syntax_finding(error)],
            // A file that parses keeps the syntax rule; without a syntax
            // tree the other rules cannot be checked.
            (Ok(_), Rule::Syntax) | (Err(_), _) => Vec::new(),
            (Ok(source), Rule::FileSize) => {
                size::code_lines(source, self.limits.code_lines)
                    .into_iter()
                    .collect()
            }
            (Ok(source), Rule::FileApi) => {
                size::visible_items(source, self.limits.visible_items)
                    .into_iter()
                    .collect()
            }
            (Ok(source), Rule::ItemOrder) => item_order::findings(source),
        }
    }
}

/// The finding for a file that does not parse.
fn syntax_finding(error: &syn::Error) -> Finding {
    Finding {
        line: error.span().start().line,
        rule: Rule::Syntax,
        message: error.to_string(),
    }
}

/// Checks the text of one source file against every rule.
///
/// A rule whose marker comment the file carries is skipped. A file that
/// does not parse gets a single `syntax` finding, unless it carries the
/// `syntax` marker.
pub fn check(text: &str, limits: Limits) -> Vec<Finding> {
    let parsed = Source::parse(text);
    let file = FileCheck {
        text,
        parsed,
        limits,
    };
    Rule::ALL
        .into_iter()
        .filter(|rule| !file.exempts(*rule))
        .flat_map(|rule| file.findings(rule))
        .collect()
}
