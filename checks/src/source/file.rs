//! A source file: its text as the binary read it, and its items with their
//! tokens once it parses, each marked as code or test.

use std::path::PathBuf;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Attribute, Ident, Item};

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

/// What a top-level item is for: code of every build, or a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// An item of every build.
    Code,
    /// An item under `#[cfg(test)]`, with everything inside it: it exists
    /// only in test builds, wherever it stands in the file.
    Test,
}

impl Role {
    /// The attribute that compiles an item only under a condition.
    const CFG_ATTRIBUTE: &str = "cfg";
    /// The condition under which `cargo test` compiles an item.
    const TEST_OPTION: &str = "test";

    /// The role of `item`: a test when one of its attributes is exactly
    /// `#[cfg(test)]`.
    fn of(item: &Item) -> Self {
        if Self::attributes(item).iter().any(Self::is_cfg_test) {
            Self::Test
        } else {
            Self::Code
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
        attribute.path().is_ident(Self::CFG_ATTRIBUTE)
            && attribute
                .parse_args::<Ident>()
                .is_ok_and(|option| option == Self::TEST_OPTION)
    }
}

/// A top-level item, its role and its tokens, doc comments left out.
pub(crate) struct SourceItem {
    item: Item,
    role: Role,
    tokens: Vec<Token>,
}

impl SourceItem {
    fn new(item: Item) -> Self {
        let role = Role::of(&item);
        let tokens = Token::flatten(item.to_token_stream());
        Self { item, role, tokens }
    }

    /// The syntax tree of the item.
    pub(crate) const fn item(&self) -> &Item {
        &self.item
    }

    /// Whether the item is code or a test.
    pub(crate) const fn role(&self) -> Role {
        self.role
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
    /// The top-level items in order, tests among them.
    items: Vec<SourceItem>,
}

impl SourceFile {
    /// Parses `text`, or returns the syntax error.
    pub(crate) fn parse(text: &str) -> Result<Self, syn::Error> {
        let file = syn::parse_file(text)?;
        let stream: TokenStream =
            file.attrs.iter().map(ToTokens::to_token_stream).collect();
        let attributes = Token::flatten(stream);
        let items = file.items.into_iter().map(SourceItem::new).collect();
        Ok(Self { attributes, items })
    }

    /// The top-level items in order, tests among them.
    pub(crate) fn items(&self) -> &[SourceItem] {
        &self.items
    }

    /// The top-level items that are not tests.
    pub(crate) fn code_items(&self) -> impl Iterator<Item = &SourceItem> {
        self.items.iter().filter(|item| item.role == Role::Code)
    }

    /// The tokens of the inner attributes and of the items that are not
    /// tests, doc comments left out.
    pub(crate) fn code_tokens(&self) -> impl Iterator<Item = &Token> {
        let items = self.code_items().flat_map(|item| item.tokens.iter());
        self.attributes.iter().chain(items)
    }
}
