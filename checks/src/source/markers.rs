//! Marker comments: the rules a file exempts itself from.

use std::collections::HashSet;
use std::ops::RangeInclusive;

use proc_macro2::{LexError, TokenStream};

use super::tokens::Token;
use crate::rule::Rule;

/// The rules a file exempts itself from: a comment line
/// `// cargo-playbook(<rule>): <reason>` with a reason names each of them.
pub(crate) struct Markers(HashSet<Rule>);

impl Markers {
    /// The markers of `text`. A line inside a string literal is text, not a
    /// comment, so it is not a marker even when it reads like one.
    pub(crate) fn read(text: &str) -> Self {
        let candidates: Vec<(usize, Rule)> = text
            .lines()
            .zip(1..)
            .filter_map(|(line, number)| {
                Some((number, Self::named_rule(line)?))
            })
            .collect();
        // Only a file with a line that reads like a marker is split into
        // tokens to find its literals.
        if candidates.is_empty() {
            return Self(HashSet::new());
        }
        let rules = match Self::literal_lines(text) {
            Ok(literals) => candidates
                .into_iter()
                .filter(|(number, _)| {
                    !literals.iter().any(|lines| lines.contains(number))
                })
                .map(|(_, rule)| rule)
                .collect(),
            // A text that does not split into tokens has no literals to tell
            // apart from comments, so every line that reads like a marker
            // counts, as the `syntax` marker of a broken file needs.
            Err(_) => candidates.into_iter().map(|(_, rule)| rule).collect(),
        };
        Self(rules)
    }

    /// The rule `line` names when it reads
    /// `// cargo-playbook(<rule>): <reason>`. A name that is not a rule
    /// makes the line an ordinary comment, not a broken marker.
    fn named_rule(line: &str) -> Option<Rule> {
        let marker = line.trim_start().strip_prefix(Rule::MARKER_OPEN)?;
        let (name, reason) = marker.split_once(Rule::MARKER_CLOSE)?;
        let has_reason = reason.starts_with(|c: char| !c.is_whitespace());
        has_reason.then_some(name)?.parse().ok()
    }

    /// The lines inside each string literal that spans several lines: from
    /// the line after the one it opens on to the line it closes on.
    fn literal_lines(
        text: &str,
    ) -> Result<Vec<RangeInclusive<usize>>, LexError> {
        let stream: TokenStream = text.parse()?;
        let lines = Token::flatten(stream)
            .into_iter()
            .filter_map(|token| match token {
                Token::Literal { first, last } if first < last => {
                    Some(first + 1..=last)
                }
                Token::Ident { .. }
                | Token::Punct { .. }
                | Token::Literal { .. }
                | Token::Delimiter { .. } => None,
            })
            .collect();
        Ok(lines)
    }

    /// Whether the file carries the marker of `rule`.
    pub(crate) fn exempts(&self, rule: Rule) -> bool {
        self.0.contains(&rule)
    }
}
