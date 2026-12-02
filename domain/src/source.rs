//! A parsed file and the parts the rules read: the items above the test
//! module with their tokens, and the marker comments.

use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Attribute, Item};

use crate::rule::Rule;
use crate::tokens::{Token, flatten};

/// A top-level item above the test module and its tokens, doc comments
/// left out.
pub(crate) struct SourceItem {
    item: Item,
    tokens: Vec<Token>,
}

impl SourceItem {
    fn new(item: Item) -> Self {
        let tokens = flatten(item.to_token_stream());
        Self { item, tokens }
    }

    /// The syntax tree of the item.
    pub(crate) const fn item(&self) -> &Item {
        &self.item
    }

    /// The tokens of the item, its attributes included.
    pub(crate) fn tokens(&self) -> &[Token] {
        &self.tokens
    }
}

/// A source file that parses as Rust. Each item is turned into tokens
/// once, and every rule reads those tokens.
pub(crate) struct Source {
    /// The tokens of the inner attributes of the file, doc comments left
    /// out.
    attributes: Vec<Token>,
    /// The top-level items above the first one marked `#[cfg(test)]`.
    items: Vec<SourceItem>,
}

impl Source {
    /// Parses `text`, or returns the syntax error.
    pub(crate) fn parse(text: &str) -> Result<Self, syn::Error> {
        let file = syn::parse_file(text)?;
        let stream: TokenStream =
            file.attrs.iter().map(ToTokens::to_token_stream).collect();
        let attributes = flatten(stream);
        let items = file
            .items
            .into_iter()
            .take_while(|item| !is_test_item(item))
            .map(SourceItem::new)
            .collect();
        Ok(Self { attributes, items })
    }

    /// The top-level items above the test module.
    pub(crate) fn items(&self) -> &[SourceItem] {
        &self.items
    }

    /// The tokens above the test module, doc comments left out.
    pub(crate) fn code_tokens(&self) -> impl Iterator<Item = &Token> {
        let items = self.items.iter().flat_map(|item| item.tokens.iter());
        self.attributes.iter().chain(items)
    }
}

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
