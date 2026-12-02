//! Marker comments: the rules a file exempts itself from.

use std::collections::HashSet;

use crate::rule::Rule;

/// The rules a file exempts itself from: a comment line
/// `// <rule>: <reason>` with a reason names each of them.
pub(crate) struct Markers(HashSet<Rule>);

impl Markers {
    /// The markers of `text`, read in one pass over its lines.
    pub(crate) fn read(text: &str) -> Self {
        let rules = text
            .lines()
            .filter_map(|line| line.trim_start().strip_prefix("// "))
            .filter_map(|comment| comment.split_once(": "))
            .filter(|(_, reason)| {
                reason.starts_with(|c: char| !c.is_whitespace())
            })
            // A comment whose name is not a rule, like `// note: ...`, is
            // an ordinary comment, not a broken marker.
            .filter_map(|(name, _)| name.parse::<Rule>().ok())
            .collect();
        Self(rules)
    }

    /// Whether the file carries the marker of `rule`.
    pub(crate) fn exempts(&self, rule: Rule) -> bool {
        self.0.contains(&rule)
    }
}
