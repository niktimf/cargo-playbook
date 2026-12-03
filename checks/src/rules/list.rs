//! The list of the rules that read one parsed file, and what every rule
//! asks for.

use std::iter;

use super::file_api::FileApi;
use super::file_size::FileSize;
use super::item_order::ItemOrder;
use crate::check::Limits;
use crate::rule::{FileRule, Rule};

/// A rule and what it asks for, as `--rules` lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description {
    rule: Rule,
    summary: &'static str,
}

impl Description {
    pub const fn rule(self) -> Rule {
        self.rule
    }

    /// What the rule asks for, in one line.
    pub const fn summary(self) -> &'static str {
        self.summary
    }
}

/// The rules that read one parsed file, with `limits`, in the order the
/// report lists their findings.
pub(crate) fn file_rules(limits: Limits) -> Vec<Box<dyn FileRule>> {
    vec![
        Box::new(FileSize::new(limits.code_lines())),
        Box::new(FileApi::new(limits.visible_items())),
        Box::new(ItemOrder),
    ]
}

/// Every rule with what it asks for, in the order the report lists them:
/// `syntax` first, then the rules that read a parsed file.
pub fn describe() -> Vec<Description> {
    const SYNTAX: &str = "the file parses as Rust; with the marker a file \
                          with unstable syntax the parser does not know \
                          passes, and the other rules are reported as not \
                          checked";
    let syntax = Description {
        rule: Rule::Syntax,
        summary: SYNTAX,
    };
    let rules = file_rules(Limits::DEFAULT);
    let others = rules.iter().map(|rule| Description {
        rule: rule.rule(),
        summary: rule.summary(),
    });
    iter::once(syntax).chain(others).collect()
}
