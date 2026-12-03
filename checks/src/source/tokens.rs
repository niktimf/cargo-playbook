//! The tokens of a file as a flat list with their lines. Doc comments are
//! left out: they reach the token stream as `#[doc = "..."]` attributes,
//! and a name in a comment is not a use.

use proc_macro2::{Delimiter, Group, Spacing, TokenStream, TokenTree};

/// The trees of a token stream in order, its doc attributes left out.
struct CodeTrees<'a> {
    rest: &'a [TokenTree],
}

impl CodeTrees<'_> {
    /// The number of trees in the doc attribute that `trees` starts with:
    /// three for an inner `#![doc ..]`, two for an outer `#[doc ..]`.
    fn doc_attribute_len(trees: &[TokenTree]) -> Option<usize> {
        match trees {
            [
                TokenTree::Punct(pound),
                TokenTree::Punct(bang),
                TokenTree::Group(group),
                ..,
            ] if pound.as_char() == '#'
                && bang.as_char() == '!'
                && Self::is_doc(group) =>
            {
                Some(3)
            }
            [TokenTree::Punct(pound), TokenTree::Group(group), ..]
                if pound.as_char() == '#' && Self::is_doc(group) =>
            {
                Some(2)
            }
            _ => None,
        }
    }

    /// Whether `group` is the body of a doc attribute: `[doc ..]`.
    fn is_doc(group: &Group) -> bool {
        let first = group.stream().into_iter().next();
        group.delimiter() == Delimiter::Bracket
            && matches!(first, Some(TokenTree::Ident(name)) if name == "doc")
    }
}

impl<'a> Iterator for CodeTrees<'a> {
    type Item = &'a TokenTree;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(len) = Self::doc_attribute_len(self.rest) {
            self.rest = self.rest.get(len..)?;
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
        CodeTrees { rest: &trees }
            .flat_map(Self::tree_tokens)
            .collect()
    }

    /// The tokens of one tree; a group brings its delimiters around the
    /// tokens of its contents.
    fn tree_tokens(tree: &TokenTree) -> Vec<Self> {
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
                let inner = Self::flatten(group.stream());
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
