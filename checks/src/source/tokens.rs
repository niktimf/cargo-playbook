//! The tokens of a file as a flat list with their lines. Doc comments are
//! left out: they reach the token stream as `#[doc = "..."]` attributes,
//! and a name in a comment is not a use.

use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

use proc_macro2::{
    Delimiter, Group, LineColumn, Spacing, TokenStream, TokenTree,
};

/// The trees of a token stream in order, its doc attributes left out.
struct CodeTrees<'a> {
    rest: &'a [TokenTree],
}

impl CodeTrees<'_> {
    /// The character every attribute starts with.
    const ATTRIBUTE_START: char = '#';
    /// The character after `#` that makes an attribute inner: `#![..]`.
    const INNER_ATTRIBUTE: char = '!';
    /// The name of the attribute a doc comment turns into.
    const DOC_ATTRIBUTE: &str = "doc";

    /// The trees after the doc attribute that `trees` starts with: an inner
    /// `#![doc ..]` or an outer `#[doc ..]`.
    fn after_doc_attribute(trees: &[TokenTree]) -> Option<&[TokenTree]> {
        match trees {
            [
                TokenTree::Punct(pound),
                TokenTree::Punct(bang),
                TokenTree::Group(group),
                rest @ ..,
            ] if pound.as_char() == Self::ATTRIBUTE_START
                && bang.as_char() == Self::INNER_ATTRIBUTE
                && Self::is_doc(group) =>
            {
                Some(rest)
            }
            [TokenTree::Punct(pound), TokenTree::Group(group), rest @ ..]
                if pound.as_char() == Self::ATTRIBUTE_START
                    && Self::is_doc(group) =>
            {
                Some(rest)
            }
            _ => None,
        }
    }

    /// Whether `group` is the body of a doc attribute: `[doc ..]`.
    fn is_doc(group: &Group) -> bool {
        let Some(TokenTree::Ident(name)) = group.stream().into_iter().next()
        else {
            return false;
        };
        group.delimiter() == Delimiter::Bracket && name == Self::DOC_ATTRIBUTE
    }
}

impl<'a> Iterator for CodeTrees<'a> {
    type Item = &'a TokenTree;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(rest) = Self::after_doc_attribute(self.rest) {
            self.rest = rest;
        }
        let (tree, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(tree)
    }
}

/// One token and the lines it spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    /// An identifier or keyword.
    Ident { name: String, line: NonZeroUsize },
    /// A punctuation character; `Joint` spacing when the next character
    /// belongs to the same operator, like the first `:` of `::`.
    Punct {
        ch: char,
        spacing: Spacing,
        line: NonZeroUsize,
    },
    /// A literal, which spans `first` to `last`: a string can take several
    /// lines.
    Literal {
        first: NonZeroUsize,
        last: NonZeroUsize,
    },
    /// The opening or closing delimiter of a group.
    Delimiter { line: NonZeroUsize },
}

impl Token {
    /// The tokens of `stream` in source order, doc comments left out.
    pub(crate) fn flatten(stream: TokenStream) -> Vec<Self> {
        let trees: Vec<TokenTree> = stream.into_iter().collect();
        CodeTrees { rest: &trees }
            .flat_map(Self::tree_tokens)
            .collect()
    }

    /// The tokens of one tree; a group brings its delimiters around the
    /// tokens of its contents.
    fn tree_tokens(tree: &TokenTree) -> Vec<Self> {
        match tree {
            TokenTree::Ident(ident) => {
                let line = Self::line_at(ident.span().start());
                vec![Self::Ident {
                    name: ident.to_string(),
                    line,
                }]
            }
            TokenTree::Punct(punct) => {
                let line = Self::line_at(punct.span().start());
                vec![Self::Punct {
                    ch: punct.as_char(),
                    spacing: punct.spacing(),
                    line,
                }]
            }
            TokenTree::Literal(literal) => {
                let first = Self::line_at(literal.span().start());
                let last = Self::line_at(literal.span().end());
                vec![Self::Literal { first, last }]
            }
            TokenTree::Group(group) => {
                let open_line = Self::line_at(group.span_open().start());
                let close_line = Self::line_at(group.span_close().start());
                let open = Self::Delimiter { line: open_line };
                let close = Self::Delimiter { line: close_line };
                let inner = Self::flatten(group.stream());
                [vec![open], inner, vec![close]].concat()
            }
        }
    }

    /// The line at `position`. proc-macro2 counts lines from 1 and gives 0
    /// only when built with `cfg(fuzzing)`; such a position points at the
    /// first line, as a finding about the whole file does.
    pub(crate) fn line_at(position: LineColumn) -> NonZeroUsize {
        NonZeroUsize::new(position.line).unwrap_or(NonZeroUsize::MIN)
    }

    /// The lines the token spans.
    pub(crate) const fn lines(&self) -> RangeInclusive<NonZeroUsize> {
        match *self {
            Self::Ident { line, .. }
            | Self::Punct { line, .. }
            | Self::Delimiter { line } => RangeInclusive::new(line, line),
            Self::Literal { first, last } => RangeInclusive::new(first, last),
        }
    }

    /// Whether the token is the identifier or keyword `name`.
    pub(crate) fn is_ident(&self, name: &str) -> bool {
        matches!(self, Self::Ident { name: found, .. } if found == name)
    }

    /// Whether the token is the punctuation character `ch`.
    pub(crate) const fn is_punct(&self, ch: char) -> bool {
        matches!(*self, Self::Punct { ch: found, .. } if found == ch)
    }

    /// Whether the token and `next` make the `::` of a path: a `:` that
    /// the next `:` joins. In `name:&str` the `:` is joint as well, so
    /// `next` decides.
    pub(crate) const fn is_path_separator(&self, next: &Self) -> bool {
        let joint = matches!(
            *self,
            Self::Punct {
                ch: ':',
                spacing: Spacing::Joint,
                ..
            }
        );
        joint && next.is_punct(':')
    }
}
