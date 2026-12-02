//! The rules and what a check reports.

use strum::{Display, EnumIter, EnumString, IntoStaticStr};

use crate::source::SourceFile;

/// A rule of `cargo playbook`. Its name is also the marker that exempts a
/// file from it: a comment line `// <name>: <reason>`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Display,
    EnumIter,
    EnumString,
    IntoStaticStr,
)]
#[strum(serialize_all = "kebab-case")]
pub enum Rule {
    /// The file parses as Rust; the other rules need its syntax tree. A file
    /// with syntax the parser does not know yet (an unstable feature)
    /// passes with this marker, and the other rules are reported as
    /// unchecked for it.
    Syntax,
    /// The file holds at most the limit of code lines.
    FileSize,
    /// The file makes at most the limit of items visible outside it.
    FileApi,
    /// A type or helper is declared above its first use, and an inherent
    /// `impl` follows its type.
    ItemOrder,
}

/// One place where a file breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The line the finding points at, counted from 1.
    pub line: usize,
    /// The rule the file breaks.
    pub rule: Rule,
    /// What is wrong, for a person.
    pub message: String,
}

impl Finding {
    /// The finding for a file that does not parse.
    pub(crate) fn syntax(error: &syn::Error) -> Self {
        let line = error.span().start().line;
        let message = error.to_string();
        Self {
            line,
            rule: Rule::Syntax,
            message,
        }
    }
}

/// A rule that reads one parsed file. A file that carries its marker is not
/// checked against it, and for a file that does not parse it is reported
/// as unchecked.
pub(crate) trait FileRule {
    /// The name of the rule: its marker and its findings.
    fn rule(&self) -> Rule;

    /// What the rule asks for, in one line.
    fn summary(&self) -> &'static str;

    /// The places where `file` breaks the rule.
    fn check(&self, file: &SourceFile) -> Vec<Finding>;
}
