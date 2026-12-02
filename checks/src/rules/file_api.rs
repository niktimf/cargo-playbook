//! The `file-api` rule: at most a limit of items visible outside a file.

use std::num::NonZeroUsize;

use syn::{Item, Visibility};

use crate::report::Finding;
use crate::rule::{FileRule, Rule};
use crate::source::{SourceFile, SourceItem};

/// The `file-api` rule: at most `max_items` top-level items are visible
/// outside the file.
pub(super) struct FileApi {
    max_items: NonZeroUsize,
}

impl FileApi {
    pub(super) const fn new(max_items: NonZeroUsize) -> Self {
        Self { max_items }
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
                !restricted.path.is_ident("self")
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
         file (`pub`, `pub(crate)`, `pub(super)`); methods, `pub use` \
         and `pub mod` do not count"
    }

    fn check(&self, file: &SourceFile) -> Vec<Finding> {
        let count = file
            .items()
            .iter()
            .map(SourceItem::item)
            .filter_map(Self::counted_visibility)
            .filter(|visibility| Self::is_visible_outside(visibility))
            .count();
        let limit = self.max_items;
        (count > limit.get())
            .then(|| {
                let message =
                    format!("{count} visible items, the limit is {limit}");
                Finding {
                    line: 1,
                    rule: self.rule(),
                    message,
                }
            })
            .into_iter()
            .collect()
    }
}
