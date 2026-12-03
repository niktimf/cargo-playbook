//! A parsed file and the parts the rules read: the items with their
//! tokens, each marked as code or test, and the marker comments.

mod file;
mod markers;
mod tokens;

pub use self::file::SourceText;
pub(crate) use self::file::{Role, SourceFile, SourceItem};
pub(crate) use self::markers::Markers;
pub(crate) use self::tokens::Token;
