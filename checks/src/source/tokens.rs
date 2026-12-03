//! The tokens of a file as a flat list with their lines. Doc comments are
//! left out: they reach the token stream as `#[doc = "..."]` attributes,
//! and a name in a comment is not a use.

use std::collections::HashSet;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// One token and the lines it spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    /// An identifier or keyword.
    Ident { name: String, line: usize },
    /// A punctuation character; `Joint` spacing when the next character
    /// belongs to the same operator, like the first `:` of `::`.
    Punct {
        ch: char,
        spacing: Spacing,
        line: usize,
    },
    /// A literal, which spans `first` to `last`: a string can take several
    /// lines.
    Literal { first: usize, last: usize },
    /// The opening or closing delimiter of a group.
    Delimiter { line: usize },
}

impl Token {
    /// The tokens of `stream` in source order, doc comments left out.
    pub(crate) fn flatten(stream: TokenStream) -> Vec<Self> {
        let trees: Vec<TokenTree> = stream.into_iter().collect();
        let doc: HashSet<usize> = (0..trees.len())
            .filter_map(|at| {
                Self::doc_attribute_len(&trees, at).map(|len| at..at + len)
            })
            .flatten()
            .collect();
        trees
            .iter()
            .enumerate()
            .filter(|(at, _)| !doc.contains(at))
            .flat_map(|(_, tree)| {
                let inner = match tree {
                    TokenTree::Group(group) => Self::flatten(group.stream()),
                    TokenTree::Ident(_)
                    | TokenTree::Punct(_)
                    | TokenTree::Literal(_) => Vec::new(),
                };
                Self::tree_tokens(tree, inner)
            })
            .collect()
    }

    /// Whether `trees[at..]` starts a doc attribute: `#` or `#!`, then a
    /// bracket group that opens with `doc`.
    fn doc_attribute_len(trees: &[TokenTree], at: usize) -> Option<usize> {
        let TokenTree::Punct(pound) = trees.get(at)? else {
            return None;
        };
        if pound.as_char() != '#' {
            return None;
        }
        let bang = matches!(trees.get(at + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!');
        let group_at = if bang { at + 2 } else { at + 1 };
        let TokenTree::Group(group) = trees.get(group_at)? else {
            return None;
        };
        let first = group.stream().into_iter().next();
        let is_doc = group.delimiter() == Delimiter::Bracket
            && matches!(first, Some(TokenTree::Ident(ref name)) if name == "doc");
        is_doc.then_some(group_at - at + 1)
    }

    /// The tokens of one tree; a group brings its delimiters around `inner`,
    /// the tokens of its contents.
    fn tree_tokens(tree: &TokenTree, inner: Vec<Self>) -> Vec<Self> {
        match tree {
            TokenTree::Ident(ident) => vec![Self::Ident {
                name: ident.to_string(),
                line: ident.span().start().line,
            }],
            TokenTree::Punct(punct) => vec![Self::Punct {
                ch: punct.as_char(),
                spacing: punct.spacing(),
                line: punct.span().start().line,
            }],
            TokenTree::Literal(literal) => vec![Self::Literal {
                first: literal.span().start().line,
                last: literal.span().end().line,
            }],
            TokenTree::Group(group) => {
                let open = Self::Delimiter {
                    line: group.span_open().start().line,
                };
                let close = Self::Delimiter {
                    line: group.span_close().start().line,
                };
                [vec![open], inner, vec![close]].concat()
            }
        }
    }

    /// The lines the token spans.
    pub(crate) const fn lines(&self) -> (usize, usize) {
        match *self {
            Self::Ident { line, .. }
            | Self::Punct { line, .. }
            | Self::Delimiter { line } => (line, line),
            Self::Literal { first, last } => (first, last),
        }
    }

    /// Whether the token is the punctuation character `ch`.
    pub(crate) const fn is_punct(&self, ch: char) -> bool {
        matches!(*self, Self::Punct { ch: found, .. } if found == ch)
    }

    /// Whether the token is the first `:` of a `::`.
    pub(crate) const fn is_joint_colon(&self) -> bool {
        matches!(
            *self,
            Self::Punct {
                ch: ':',
                spacing: Spacing::Joint,
                ..
            }
        )
    }
}
