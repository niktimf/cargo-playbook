//! The `file-size` rule: at most a limit of code lines in a file.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use crate::report::Finding;
use crate::rule::{FileRule, Rule};
use crate::source::SourceFile;

/// The `file-size` rule: a file holds at most `max_lines` code lines. A
/// code line holds at least one token; blank lines, comments and the test
/// module do not count.
pub(super) struct FileSize {
    max_lines: NonZeroUsize,
}

impl FileSize {
    pub(super) const fn new(max_lines: NonZeroUsize) -> Self {
        Self { max_lines }
    }
}

impl FileRule for FileSize {
    fn rule(&self) -> Rule {
        Rule::FileSize
    }

    fn summary(&self) -> &'static str {
        "the file holds at most the limit of code lines; blank lines, \
         comments and the test module do not count"
    }

    fn check(&self, file: &SourceFile) -> Vec<Finding> {
        let lines: BTreeSet<usize> = file
            .code_tokens()
            .flat_map(|token| {
                let (first, last) = token.lines();
                first..=last
            })
            .collect();
        let count = lines.len();
        let limit = self.max_lines;
        (count > limit.get())
            .then(|| {
                let message =
                    format!("{count} code lines, the limit is {limit}");
                Finding {
                    line: 1,
                    rule: self.rule(),
                    message,
                }
            })
            .into_iter()
            .collect()
    }
}
