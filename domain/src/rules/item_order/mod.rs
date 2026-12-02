//! The `item-order` rule: a declaration above its first use, an inherent
//! `impl` right after its type. Methods inside `impl` blocks are not
//! checked.

mod entries;
mod kind;
mod rule;

pub(crate) use self::rule::ItemOrder;
