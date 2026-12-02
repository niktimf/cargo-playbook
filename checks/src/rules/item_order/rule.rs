//! The `item-order` rule among the rules that read one file.

use super::entries::Entries;
use crate::report::Finding;
use crate::rule::{FileRule, Rule};
use crate::source::SourceFile;

/// The `item-order` rule: a declaration above its first use, an inherent
/// `impl` right after its type.
pub(crate) struct ItemOrder;

impl FileRule for ItemOrder {
    fn rule(&self) -> Rule {
        Rule::ItemOrder
    }

    fn summary(&self) -> &'static str {
        "a type is declared above the first type, `impl` or function that \
         uses it, a free function above the first function that calls it, \
         and an inherent `impl` follows its type"
    }

    fn check(&self, file: &SourceFile) -> Vec<Finding> {
        Entries::new(file).findings()
    }
}
