//! The rules and what a check reports.

use strum::{Display, EnumIter, EnumString, IntoStaticStr};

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

impl Rule {
    /// Every rule, in the order the report lists them.
    pub const ALL: [Self; 4] =
        [Self::Syntax, Self::FileSize, Self::FileApi, Self::ItemOrder];

    /// What the rule asks for, in one line.
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Syntax => {
                "the file parses as Rust; with the marker a file with unstable \
                 syntax the parser does not know passes, and the other rules \
                 are reported as not checked"
            }
            Self::FileSize => {
                "the file holds at most the limit of code lines; blank lines, \
                 comments and the test module do not count"
            }
            Self::FileApi => {
                "at most the limit of top-level items is visible outside the \
                 file (`pub`, `pub(crate)`, `pub(super)`); methods, `pub use` \
                 and `pub mod` do not count"
            }
            Self::ItemOrder => {
                "a type is declared above the first type, `impl` or function \
                 that uses it, a free function above the first function that \
                 calls it, and an inherent `impl` follows its type"
            }
        }
    }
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
