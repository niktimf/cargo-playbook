//! The top-level items of a file and the order checks over them: where a
//! type or a function stands against its first use, and where an inherent
//! `impl` stands against its type.

use std::collections::HashMap;
use std::num::NonZeroUsize;

use syn::Item;
use syn::spanned::Spanned;

use super::kind::Kind;
use crate::report::Finding;
use crate::rule::Rule;
use crate::source::{Role, SourceFile, SourceItem, Token};

/// An identifier among the tokens of an item: the tokens before it and
/// after it.
struct Mention<'a> {
    before: &'a [Token],
    after: &'a [Token],
}

impl Mention<'_> {
    /// The first segment of a path to an item of the module the file
    /// declares.
    const THIS_MODULE: &str = "self";

    /// `.name`: a method call or a field access.
    const fn follows_dot(&self) -> bool {
        matches!(self.before, [.., dot] if dot.is_punct('.'))
    }

    /// `name:`: a field of a struct literal or pattern. A path that goes
    /// on after the name, as in `helper::<u8>()`, starts with `::` and is
    /// not one.
    const fn precedes_colon(&self) -> bool {
        match self.after {
            [first, second, ..] if first.is_path_separator(second) => false,
            [colon, ..] => colon.is_punct(':'),
            [] => false,
        }
    }

    /// `Other::name`: the name follows a path that does not start at this
    /// module with `self::`, so it names a variant, an associated item or
    /// an item of another module. A path through `crate::` may lead to
    /// this file too, but the file does not know where it stands in the
    /// crate.
    fn follows_other_path(&self) -> bool {
        match self.before {
            [.., segment, first, second] if first.is_path_separator(second) => {
                !segment.is_ident(Self::THIS_MODULE)
            }
            [.., first, second] => first.is_path_separator(second),
            _ => false,
        }
    }
}

/// A declaration a use refers to: a free function is called, a type is
/// named. For both, a name after a path other than `self::` is not a use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declaration<'a> {
    /// A free function and its name: a method call `.name` and a field
    /// `name:` are not uses either.
    Function(&'a str),
    /// A type and its name.
    Type(&'a str),
}

impl<'a> Declaration<'a> {
    /// The declaration an item of `kind` makes: a type or a free function.
    fn of(kind: &'a Kind) -> Option<Self> {
        match kind {
            Kind::Fn(name) => Some(Self::Function(name)),
            Kind::Type(name) => Some(Self::Type(name)),
            Kind::InherentImpl(_)
            | Kind::TraitImpl(_)
            | Kind::Use
            | Kind::MacroCall
            | Kind::Other
            | Kind::Test(_) => None,
        }
    }

    /// The declared name.
    const fn name(self) -> &'a str {
        match self {
            Self::Function(name) | Self::Type(name) => name,
        }
    }

    /// Whether the declaration has to stand above an item of kind `user`
    /// that uses it. A `use` declaration names items without using them,
    /// and the rule reads nothing inside a test item. The rest follows the groups of clippy's
    /// `arbitrary_source_item_ordering`: constants, statics, macro
    /// definitions and modules come before all types and `impl` blocks, so
    /// they may use a type declared below them, and free functions come
    /// after them, so a function used only by types and `impl` blocks may
    /// stand below them. A macro call is ordered by the items it expands
    /// to, so it uses a type like any of them.
    const fn must_precede(self, user: &Kind) -> bool {
        match self {
            Self::Function(_) => matches!(user, Kind::Fn(_)),
            Self::Type(_) => {
                !matches!(user, Kind::Use | Kind::Other | Kind::Test(_))
            }
        }
    }

    /// Whether `mention` of the declared name uses the declaration.
    fn is_used_by(self, mention: &Mention<'_>) -> bool {
        let member = match self {
            Self::Function(_) => {
                mention.follows_dot() || mention.precedes_colon()
            }
            Self::Type(_) => false,
        };
        !member && !mention.follows_other_path()
    }
}

/// A top-level item: its kind with its name, the line of its keyword and
/// its tokens.
struct Entry<'a> {
    kind: Kind,
    line: NonZeroUsize,
    tokens: &'a [Token],
}

impl<'a> Entry<'a> {
    fn new(source_item: &'a SourceItem) -> Self {
        let item = source_item.item();
        let kind = match source_item.role() {
            Role::Code => Kind::of(item),
            Role::Test => Kind::of_test(item),
        };
        let line = Self::keyword_line(item);
        let tokens = source_item.tokens();
        Self { kind, line, tokens }
    }

    /// The line of the keyword or name that opens the item, below its
    /// attributes and doc comments.
    fn keyword_line(item: &Item) -> NonZeroUsize {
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
        Token::line_at(span.start())
    }

    /// The line of the first use of `declaration` in the item.
    fn first_use(&self, declaration: Declaration<'_>) -> Option<NonZeroUsize> {
        self.tokens.iter().enumerate().find_map(|(at, token)| {
            let Token::Ident { name: word, line } = token else {
                return None;
            };
            let before = self.tokens.get(..at)?;
            let after = self.tokens.get(at + 1..)?;
            let mention = Mention { before, after };
            let used =
                word == declaration.name() && declaration.is_used_by(&mention);
            used.then_some(*line)
        })
    }

    /// Whether the item uses `declaration`.
    fn uses(&self, declaration: Declaration<'_>) -> bool {
        self.first_use(declaration).is_some()
    }

    /// Whether the item is an `impl` block of type `name`, under
    /// `#[cfg(test)]` or not.
    fn is_impl_of(&self, name: &str) -> bool {
        matches!(
            &self.kind,
            Kind::InherentImpl(Some(of))
                | Kind::TraitImpl(Some(of))
                | Kind::Test(Some(of))
                if of == name
        )
    }
}

/// The top-level items of a file in order, and where each type and free
/// function is declared.
pub(super) struct Entries<'a> {
    entries: Vec<Entry<'a>>,
    /// The index of the declaration of each name; with two declarations of
    /// one name, the last one.
    declared: HashMap<String, usize>,
}

impl<'a> Entries<'a> {
    pub(super) fn new(source: &'a SourceFile) -> Self {
        let entries: Vec<Entry<'_>> =
            source.items().iter().map(Entry::new).collect();
        let declared = entries
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| {
                let name = entry.kind.declared_name()?;
                Some((name.to_owned(), at))
            })
            .collect();
        Self { entries, declared }
    }

    /// The declaration at `at` and the `impl` blocks of its name right
    /// after it.
    fn declaration_with_impls(&self, at: usize) -> &[Entry<'a>] {
        let entries = self.entries.get(at..).unwrap_or_default();
        let Some((declaration, after)) = entries.split_first() else {
            return &[];
        };
        let Some(name) = declaration.kind.declared_name() else {
            return &[];
        };
        let impls = after
            .iter()
            .take_while(|entry| entry.is_impl_of(name))
            .count();
        entries.get(..=impls).unwrap_or_default()
    }

    /// Whether the declaration at `at` or the `impl` blocks right after it
    /// name `user` back: two types that use each other cannot both come
    /// first.
    fn names_back(&self, at: usize, user: &Entry<'_>) -> bool {
        let Kind::Type(user_name) = &user.kind else {
            return false;
        };
        self.declaration_with_impls(at)
            .iter()
            .any(|entry| entry.uses(Declaration::Type(user_name)))
    }

    /// The line where `user` uses `declaration`, the item at `at`, when the
    /// declaration has to stand above it. A use by an item the declaration
    /// names back does not count.
    fn use_above(
        &self,
        at: usize,
        user: &Entry<'_>,
        declaration: Declaration<'_>,
    ) -> Option<NonZeroUsize> {
        if !declaration.must_precede(&user.kind) {
            return None;
        }
        let line = user.first_use(declaration)?;
        (!self.names_back(at, user)).then_some(line)
    }

    /// The finding when the type or function at `at` is declared below an
    /// item that uses it.
    fn declared_below_use(&self, at: usize) -> Option<Finding> {
        let entry = self.entries.get(at)?;
        let declaration = Declaration::of(&entry.kind)?;
        let first_use = self
            .entries
            .get(..at)?
            .iter()
            .find_map(|user| self.use_above(at, user, declaration))?;
        let name = declaration.name();
        let message = format!(
            "{name} is declared below its first use at line {first_use}"
        );
        Some(Finding::new(entry.line, Rule::ItemOrder, message))
    }

    /// The finding when the inherent `impl` at `at` does not follow its
    /// type: only `impl` blocks of the same type may stand between them.
    fn impl_apart(&self, at: usize) -> Option<Finding> {
        let entry = self.entries.get(at)?;
        let Kind::InherentImpl(Some(name)) = &entry.kind else {
            return None;
        };
        let type_at = *self.declared.get(name)?;
        let ty = self.entries.get(type_at)?;
        if !matches!(ty.kind, Kind::Type(_)) || type_at > at {
            return None;
        }
        let between = self
            .entries
            .get(type_at + 1..at)?
            .iter()
            .find(|other| !other.is_impl_of(name))?;
        let message = format!(
            "impl {name} is not right after its type (line {}): line {} stands \
             between",
            ty.line, between.line
        );
        Some(Finding::new(entry.line, Rule::ItemOrder, message))
    }

    /// The `item-order` findings of the items.
    pub(super) fn findings(&self) -> Vec<Finding> {
        let all = 0..self.entries.len();
        let apart = all.clone().filter_map(|at| self.impl_apart(at));
        let below = all.filter_map(|at| self.declared_below_use(at));
        apart.chain(below).collect()
    }
}
