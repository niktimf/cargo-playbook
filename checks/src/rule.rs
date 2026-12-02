//! The names of the rules and the trait of a rule that reads one file.

use strum::{Display, EnumIter, EnumString, IntoStaticStr};

use crate::report::Finding;
use crate::source::SourceFile;

/// A rule of `cargo playbook`. Its name also names it in the marker that
/// exempts a file from it: a comment line
/// `// cargo-playbook(<name>): <reason>`.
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

impl Rule {
    /// What a marker comment opens with, before the name of the rule.
    pub(crate) const MARKER_OPEN: &str = "// cargo-playbook(";
    /// What follows the name of the rule in a marker, before the reason.
    pub(crate) const MARKER_CLOSE: &str = "): ";

    /// The marker comment that exempts a file from the rule, without its
    /// reason: `// cargo-playbook(<name>): `.
    pub fn marker(self) -> String {
        format!("{}{self}{}", Self::MARKER_OPEN, Self::MARKER_CLOSE)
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
