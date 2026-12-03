//! Marker comments: the rules a file exempts itself from.

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

use proc_macro2::TokenStream;

use super::tokens::Token;
use crate::rule::Rule;

/// A line that reads `// cargo-playbook(<rule>): <reason>`: its number and
/// the rule it names.
struct MarkerLine {
    number: NonZeroUsize,
    rule: Rule,
}

impl MarkerLine {
    /// The marker line `line` is, numbered `number`. A name that is not a
    /// rule makes the line an ordinary comment, not a broken marker.
    fn parse(line: &str, number: NonZeroUsize) -> Option<Self> {
        let marker = line.trim_start().strip_prefix(Rule::MARKER_OPEN)?;
        let (name, reason) = marker.split_once(Rule::MARKER_CLOSE)?;
        let has_reason = reason.starts_with(|c: char| !c.is_whitespace());
        let rule = has_reason.then_some(name)?.parse().ok()?;
        Some(Self { number, rule })
    }
}

/// The lines of a text that lie inside its string literals.
enum LiteralLines {
    /// From the line after the one each multiline literal opens on to the
    /// line it closes on.
    Known(Vec<RangeInclusive<NonZeroUsize>>),
    /// The text does not split into tokens, so where its literals are is
    /// not known.
    Unknown,
}

impl LiteralLines {
    /// The literal lines of `text`.
    fn of(text: &str) -> Self {
        let Ok(stream) = text.parse::<TokenStream>() else {
            return Self::Unknown;
        };
        let lines = Token::flatten(stream)
            .into_iter()
            .filter_map(|token| match token {
                Token::Literal { first, last } if first < last => {
                    let after_first = first.saturating_add(1);
                    Some(after_first..=last)
                }
                Token::Ident { .. }
                | Token::Punct { .. }
                | Token::Literal { .. }
                | Token::Delimiter { .. } => None,
            })
            .collect();
        Self::Known(lines)
    }

    /// Whether line `number` lies inside a literal. With the literals not
    /// known no line does, so every marker line of a text that does not
    /// split into tokens counts, as the `syntax` marker of a broken file
    /// needs.
    fn contain(&self, number: NonZeroUsize) -> bool {
        match self {
            Self::Known(literals) => {
                literals.iter().any(|lines| lines.contains(&number))
            }
            Self::Unknown => false,
        }
    }
}

/// The rules a file exempts itself from: a comment line
/// `// cargo-playbook(<rule>): <reason>` with a reason names each of them.
pub(crate) struct Markers(HashSet<Rule>);

impl Markers {
    /// The markers of `text`. A line inside a string literal is text, not a
    /// comment, so it is not a marker even when it reads like one.
    pub(crate) fn read(text: &str) -> Self {
        let lines: Vec<MarkerLine> = text
            .lines()
            .zip(NonZeroUsize::MIN..)
            .filter_map(|(line, number)| MarkerLine::parse(line, number))
            .collect();
        // Only a file with a line that reads like a marker is split into
        // tokens to find its literals.
        if lines.is_empty() {
            return Self(HashSet::new());
        }
        let literals = LiteralLines::of(text);
        let rules = lines
            .into_iter()
            .filter(|line| !literals.contain(line.number))
            .map(|line| line.rule)
            .collect();
        Self(rules)
    }

    /// Whether the file carries the marker of `rule`.
    pub(crate) fn exempts(&self, rule: Rule) -> bool {
        self.0.contains(&rule)
    }
}
