//! A parsed file and the parts the rules read: the items above the test
//! module, its tokens and the marker comments.

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{Attribute, File, Item};

use crate::rule::Rule;
use crate::tokens::{Token, flatten};

/// A source file that parses as Rust.
pub(crate) struct Source<'a> {
    text: &'a str,
    file: File,
    /// Index of the first top-level item marked `#[cfg(test)]`, or the
    /// number of items when there is none.
    test_start: usize,
}

impl<'a> Source<'a> {
    /// Parses `text`, or returns the syntax error.
    pub(crate) fn parse(text: &'a str) -> Result<Self, syn::Error> {
        let file = syn::parse_file(text)?;
        let test_start = file
            .items
            .iter()
            .position(is_test_item)
            .unwrap_or(file.items.len());
        Ok(Self {
            text,
            file,
            test_start,
        })
    }

    /// The top-level items above the test module.
    pub(crate) fn items(&self) -> &[Item] {
        self.file.items.get(..self.test_start).unwrap_or_default()
    }

    /// The tokens above the test module, doc comments left out.
    pub(crate) fn code_tokens(&self) -> Vec<Token> {
        let tokens = flatten(self.file.to_token_stream());
        let test_line = self
            .file
            .items
            .get(self.test_start)
            .map(|item| item.span().start().line);
        match test_line {
            Some(limit) => tokens
                .into_iter()
                .filter(|token| token.lines().0 < limit)
                .collect(),
            None => tokens,
        }
    }

    /// Whether the file carries the marker of `rule`.
    pub(crate) fn exempts(&self, rule: Rule) -> bool {
        is_marked(self.text, rule)
    }
}

/// Whether `text` carries the marker of `rule`: a comment line
/// `// <rule>: <reason>` with a reason.
pub(crate) fn is_marked(text: &str, rule: Rule) -> bool {
    let prefix = format!("// {rule}: ");
    text.lines()
        .filter_map(|line| line.trim_start().strip_prefix(&prefix))
        .any(|reason| reason.starts_with(|c: char| !c.is_whitespace()))
}

/// The outer attributes of an item.
fn attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::TraitAlias(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        Item::Verbatim(_) | _ => &[],
    }
}

/// Whether the attribute is exactly `#[cfg(test)]`.
fn is_cfg_test(attribute: &Attribute) -> bool {
    attribute.path().is_ident("cfg")
        && attribute
            .meta
            .require_list()
            .is_ok_and(|list| list.tokens.to_string() == "test")
}

/// Whether the item exists only in test builds.
fn is_test_item(item: &Item) -> bool {
    attributes(item).iter().any(is_cfg_test)
}
