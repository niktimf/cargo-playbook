//! The rules that read one parsed file, and the list of them.

mod file_api;
mod file_size;
mod item_order;
mod list;

pub(crate) use self::list::file_rules;
pub use self::list::{Description, describe};
