//! The size rules: code lines and visible items of a file.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use syn::{Item, Visibility};

use crate::rule::{Finding, Rule};
use crate::source::{SourceFile, SourceItem};

/// The `file-size` finding when the file holds more code lines than
/// `limit`. A code line holds at least one token; blank lines, comments and
/// the test module do not count.
pub(crate) fn code_lines(
    source: &SourceFile,
    limit: NonZeroUsize,
) -> Option<Finding> {
    let lines: BTreeSet<usize> = source
        .code_tokens()
        .flat_map(|token| {
            let (first, last) = token.lines();
            first..=last
        })
        .collect();
    let count = lines.len();
    (count > limit.get()).then(|| Finding {
        line: 1,
        rule: Rule::FileSize,
        message: format!("{count} code lines, the limit is {limit}"),
    })
}

/// The visibility of an item the `file-api` rule counts: a function, a
/// type, a trait, a constant or a static.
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

/// The `file-api` finding when more top-level items than `limit` are
/// visible outside the file.
pub(crate) fn visible_items(
    source: &SourceFile,
    limit: NonZeroUsize,
) -> Option<Finding> {
    let count = source
        .items()
        .iter()
        .map(SourceItem::item)
        .filter_map(counted_visibility)
        .filter(|visibility| match visibility {
            Visibility::Public(_) => true,
            // `pub(self)` and `pub(in self)` keep the item in its module,
            // like no visibility at all.
            Visibility::Restricted(restricted) => {
                !restricted.path.is_ident("self")
            }
            Visibility::Inherited => false,
        })
        .count();
    (count > limit.get()).then(|| Finding {
        line: 1,
        rule: Rule::FileApi,
        message: format!("{count} visible items, the limit is {limit}"),
    })
}
