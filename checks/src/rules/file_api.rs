//! The `file-api` rule: at most a limit of items visible outside a file.

use std::num::NonZeroUsize;

use syn::{Item, Visibility};

use crate::report::Finding;
use crate::rule::{FileRule, Rule};
use crate::source::SourceFile;

/// The `file-api` rule: at most `max_items` top-level items are visible
/// outside the file.
pub(super) struct FileApi {
    max_items: NonZeroUsize,
}

impl FileApi {
    /// The path that `pub(self)` and `pub(in self)` restrict an item to: its
    /// own module.
    const OWN_MODULE: &str = "self";

    pub(super) const fn new(max_items: NonZeroUsize) -> Self {
        Self { max_items }
    }

    /// Whether `item` is part of the API of its file: a function, a type, a
    /// trait, a constant or a static that is visible outside the file.
    fn is_api(item: &Item) -> bool {
        Self::counted_visibility(item).is_some_and(Self::is_visible_outside)
    }

    /// The visibility of an item the rule counts: a function, a type, a
    /// trait, a constant or a static.
    const fn counted_visibility(item: &Item) -> Option<&Visibility> {
        match item {
            Item::Const(item) => Some(&item.vis),
            Item::Enum(item) => Some(&item.vis),
            Item::Fn(item) => Some(&item.vis),
            Item::Static(item) => Some(&item.vis),
            Item::Struct(item) => Some(&item.vis),
            Item::Trait(item) => Some(&item.vis),
            Item::TraitAlias(item) => Some(&item.vis),
            Item::Type(item) => Some(&item.vis),
            Item::Union(item) => Some(&item.vis),
            Item::ExternCrate(_)
            | Item::ForeignMod(_)
            | Item::Impl(_)
            | Item::Macro(_)
            | Item::Mod(_)
            | Item::Use(_)
            | Item::Verbatim(_)
            | _ => None,
        }
    }

    /// Whether `visibility` lets the item be seen outside its file.
    fn is_visible_outside(visibility: &Visibility) -> bool {
        match visibility {
            Visibility::Public(_) => true,
            // `pub(self)` and `pub(in self)` keep the item in its module,
            // like no visibility at all.
            Visibility::Restricted(restricted) => {
                !restricted.path.is_ident(Self::OWN_MODULE)
            }
            Visibility::Inherited => false,
        }
    }
}

impl FileRule for FileApi {
    fn rule(&self) -> Rule {
        Rule::FileApi
    }

    fn summary(&self) -> &'static str {
        "at most the limit of top-level items is visible outside the \
         file (`pub`, `pub(crate)`, `pub(super)`); methods, `pub use`, \
         `pub mod` and items under `#[cfg(test)]` do not count"
    }

    fn check(&self, file: &SourceFile) -> Vec<Finding> {
        let count = file
            .code_items()
            .filter(|item| Self::is_api(item.item()))
            .count();
        let limit = self.max_items;
        if count <= limit.get() {
            return Vec::new();
        }
        let message = format!("{count} visible items, the limit is {limit}");
        vec![Finding::whole_file(self.rule(), message)]
    }
}
