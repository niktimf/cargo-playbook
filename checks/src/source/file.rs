//! A source file: its text as the binary read it, and its items above the
//! test module with their tokens once it parses.

use std::path::PathBuf;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Attribute, Item};

use super::tokens::Token;

/// A Rust source file as the binary read it: its path, relative to the
/// checked root, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceText {
    /// The path the report names the file by.
    pub path: PathBuf,
    /// The text of the file.
    pub text: String,
}

/// A top-level item above the test module and its tokens, doc comments
/// left out.
pub(crate) struct SourceItem {
    item: Item,
    tokens: Vec<Token>,
}

impl SourceItem {
    fn new(item: Item) -> Self {
        let tokens = Token::flatten(item.to_token_stream());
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
pub(crate) struct SourceFile {
    /// The tokens of the inner attributes of the file, doc comments left
    /// out.
    attributes: Vec<Token>,
    /// The top-level items above the first one marked `#[cfg(test)]`.
    items: Vec<SourceItem>,
}

impl SourceFile {
    /// The attribute that compiles an item only under a condition.
    const CFG_ATTRIBUTE: &str = "cfg";
    /// The condition under which `cargo test` compiles an item.
    const TEST_OPTION: &str = "test";

    /// Parses `text`, or returns the syntax error.
    pub(crate) fn parse(text: &str) -> Result<Self, syn::Error> {
        let file = syn::parse_file(text)?;
        let stream: TokenStream =
            file.attrs.iter().map(ToTokens::to_token_stream).collect();
        let attributes = Token::flatten(stream);
        let items = file
            .items
            .into_iter()
            .take_while(|item| !Self::is_test_item(item))
            .map(SourceItem::new)
            .collect();
        Ok(Self { attributes, items })
    }

    /// Whether the item exists only in test builds.
    fn is_test_item(item: &Item) -> bool {
        Self::attributes(item).iter().any(Self::is_cfg_test)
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
        attribute.path().is_ident(Self::CFG_ATTRIBUTE)
            && attribute
                .meta
                .require_list()
                .is_ok_and(|list| list.tokens.to_string() == Self::TEST_OPTION)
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
