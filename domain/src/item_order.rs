//! The `item-order` rule: a declaration above its first use, an inherent
//! `impl` right after its type. Methods inside `impl` blocks are not
//! checked.

use std::collections::HashMap;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{Item, Type};

use crate::rule::{Finding, Rule};
use crate::source::Source;
use crate::tokens::{Token, flatten};

/// What a top-level item is, as far as the order of items goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A struct, enum, union, trait or type alias.
    Type,
    /// A free function.
    Fn,
    /// An `impl` block; `inherent` without a trait.
    Impl { inherent: bool },
    /// A `use` declaration, which names items without using them.
    Use,
    /// Any other item: a constant, a static, a module, a macro.
    Other,
}

/// What a use refers to: a free function is called, a type is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declaration {
    /// A free function: a method call `.name` and a field `name:` are not
    /// uses.
    Function,
    /// A type: a variant or associated item `Enum::Name` is not a use.
    Type,
}

/// A top-level item: its kind, its name, the line of its keyword and its
/// tokens.
struct Entry {
    kind: Kind,
    name: Option<String>,
    line: usize,
    tokens: Vec<Token>,
}

impl Entry {
    fn new(item: &Item) -> Self {
        let (kind, name) = Self::kind_and_name(item);
        let line = Self::keyword_line(item);
        let tokens = flatten(item.to_token_stream());
        Self {
            kind,
            name,
            line,
            tokens,
        }
    }

    /// The last name of the type an `impl` block is for.
    fn type_name(ty: &Type) -> Option<String> {
        match ty {
            Type::Path(path) => {
                path.path.segments.last().map(|last| last.ident.to_string())
            }
            Type::Reference(reference) => Self::type_name(&reference.elem),
            Type::Paren(paren) => Self::type_name(&paren.elem),
            Type::Group(group) => Self::type_name(&group.elem),
            Type::Array(_)
            | Type::FnPtr(_)
            | Type::ImplTrait(_)
            | Type::Infer(_)
            | Type::Macro(_)
            | Type::Never(_)
            | Type::Ptr(_)
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Tuple(_)
            | Type::Verbatim(_)
            | _ => None,
        }
    }

    /// What the item is and the name it declares; for an `impl`, the type
    /// it is for.
    fn kind_and_name(item: &Item) -> (Kind, Option<String>) {
        let named = |ident: &syn::Ident| Some(ident.to_string());
        match item {
            Item::Struct(item) => (Kind::Type, named(&item.ident)),
            Item::Enum(item) => (Kind::Type, named(&item.ident)),
            Item::Union(item) => (Kind::Type, named(&item.ident)),
            Item::Trait(item) => (Kind::Type, named(&item.ident)),
            Item::TraitAlias(item) => (Kind::Type, named(&item.ident)),
            Item::Type(item) => (Kind::Type, named(&item.ident)),
            Item::Fn(item) => (Kind::Fn, named(&item.sig.ident)),
            Item::Impl(item) => {
                let inherent = item.trait_.is_none();
                (Kind::Impl { inherent }, Self::type_name(&item.self_ty))
            }
            Item::Use(_) => (Kind::Use, None),
            Item::Const(_)
            | Item::ExternCrate(_)
            | Item::ForeignMod(_)
            | Item::Macro(_)
            | Item::Mod(_)
            | Item::Static(_)
            | Item::Verbatim(_)
            | _ => (Kind::Other, None),
        }
    }

    /// The line of the keyword or name that opens the item, below its
    /// attributes and doc comments.
    fn keyword_line(item: &Item) -> usize {
        let span = match item {
            Item::Struct(item) => item.ident.span(),
            Item::Enum(item) => item.ident.span(),
            Item::Union(item) => item.ident.span(),
            Item::Trait(item) => item.ident.span(),
            Item::TraitAlias(item) => item.ident.span(),
            Item::Type(item) => item.ident.span(),
            Item::Fn(item) => item.sig.ident.span(),
            Item::Impl(item) => item.impl_token.span,
            Item::Const(item) => item.ident.span(),
            Item::Static(item) => item.ident.span(),
            Item::Mod(item) => item.ident.span(),
            Item::Use(item) => item.use_token.span,
            other @ (Item::ExternCrate(_)
            | Item::ForeignMod(_)
            | Item::Macro(_)
            | Item::Verbatim(_)
            | _) => other.span(),
        };
        span.start().line
    }

    /// The line of the first use of `name`, a declaration of the given
    /// kind, in the item.
    fn first_use(&self, name: &str, declaration: Declaration) -> Option<usize> {
        self.tokens.iter().enumerate().find_map(|(at, token)| {
            let Token::Ident { name: word, line } = token else {
                return None;
            };
            (word == name && self.counts_as_use(at, declaration))
                .then_some(*line)
        })
    }

    fn counts_as_use(&self, at: usize, declaration: Declaration) -> bool {
        let before = at.checked_sub(1).and_then(|i| self.tokens.get(i));
        match declaration {
            Declaration::Function => {
                let after = self.tokens.get(at + 1);
                !before.is_some_and(|token| token.is_punct('.'))
                    && !after.is_some_and(|token| token.is_punct(':'))
            }
            Declaration::Type => {
                let path = at.checked_sub(2).and_then(|i| self.tokens.get(i));
                !(before.is_some_and(|token| token.is_punct(':'))
                    && path.is_some_and(Token::is_joint_colon))
            }
        }
    }

    fn is_impl_of(&self, name: &str) -> bool {
        matches!(self.kind, Kind::Impl { .. })
            && self.name.as_deref() == Some(name)
    }
}

/// Whether the declaration at `at` or the `impl` blocks right after it
/// name `user` back: two types that use each other cannot both come first.
fn names_back(entries: &[Entry], at: usize, user: &Entry) -> bool {
    let (Some(user_name), Some(name)) = (
        user.name.as_deref(),
        entries.get(at).and_then(|entry| entry.name.as_deref()),
    ) else {
        return false;
    };
    user.kind == Kind::Type
        && entries
            .iter()
            .skip(at)
            .enumerate()
            .take_while(|(offset, entry)| {
                *offset == 0 || entry.is_impl_of(name)
            })
            .any(|(_, entry)| {
                entry.first_use(user_name, Declaration::Type).is_some()
            })
}

/// The finding when the type or function at `at` is declared below an
/// item that uses it. Only a function stands below its helper: clippy's
/// `arbitrary_source_item_ordering` puts free functions after all types
/// and `impl` blocks.
fn declared_below_use(entries: &[Entry], at: usize) -> Option<Finding> {
    let entry = entries.get(at)?;
    let declaration = match entry.kind {
        Kind::Fn => Declaration::Function,
        Kind::Type => Declaration::Type,
        Kind::Impl { .. } | Kind::Use | Kind::Other => return None,
    };
    let name = entry.name.as_deref()?;
    let first_use = entries
        .get(..at)?
        .iter()
        .filter(|user| user.kind != Kind::Use)
        .filter(|user| {
            declaration == Declaration::Type || user.kind == Kind::Fn
        })
        .find_map(|user| {
            let line = user.first_use(name, declaration)?;
            (!names_back(entries, at, user)).then_some(line)
        })?;
    Some(Finding {
        line: entry.line,
        rule: Rule::ItemOrder,
        message: format!(
            "{name} is declared below its first use at line {first_use}"
        ),
    })
}

/// The finding when the inherent `impl` at `at` does not follow its type:
/// only `impl` blocks of the same type may stand between them.
fn impl_apart(
    entries: &[Entry],
    declared: &HashMap<&str, usize>,
    at: usize,
) -> Option<Finding> {
    let entry = entries.get(at)?;
    if entry.kind != (Kind::Impl { inherent: true }) {
        return None;
    }
    let name = entry.name.as_deref()?;
    let type_at = *declared.get(name)?;
    let ty = entries.get(type_at)?;
    if ty.kind != Kind::Type || type_at > at {
        return None;
    }
    let between = entries
        .get(type_at + 1..at)?
        .iter()
        .find(|other| !other.is_impl_of(name))?;
    Some(Finding {
        line: entry.line,
        rule: Rule::ItemOrder,
        message: format!(
            "impl {name} is not right after its type (line {}): line {} \
             stands between",
            ty.line, between.line
        ),
    })
}

/// The `item-order` findings of the file.
pub(crate) fn findings(source: &Source) -> Vec<Finding> {
    let entries: Vec<Entry> = source.items().iter().map(Entry::new).collect();
    let declared: HashMap<&str, usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches!(entry.kind, Kind::Type | Kind::Fn))
        .filter_map(|(at, entry)| Some((entry.name.as_deref()?, at)))
        .collect();
    let apart =
        (0..entries.len()).filter_map(|at| impl_apart(&entries, &declared, at));
    let below =
        (0..entries.len()).filter_map(|at| declared_below_use(&entries, at));
    apart.chain(below).collect()
}
