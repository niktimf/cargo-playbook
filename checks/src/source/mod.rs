//! A parsed file and the parts the rules read: the items above the test
//! module with their tokens, and the marker comments.

mod file;
mod markers;
mod tokens;

pub use self::file::SourceText;
pub(crate) use self::file::{SourceFile, SourceItem};
pub(crate) use self::markers::Markers;
pub(crate) use self::tokens::Token;
