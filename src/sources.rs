//! The Rust source files of a workspace: every `.rs` file under a `src`
//! directory, with `target` and hidden directories left out.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use walkdir::{DirEntry, WalkDir};

/// A directory tree and which files in it are Rust sources.
struct SourceTree<'a> {
    root: &'a Path,
}

impl SourceTree<'_> {
    /// The source files, as paths relative to the root, in path order.
    fn files(&self) -> walkdir::Result<Vec<PathBuf>> {
        WalkDir::new(self.root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(Self::is_entered)
            .filter_map(|entry| {
                entry.map(|entry| self.source(&entry)).transpose()
            })
            .collect()
    }

    /// Whether the walk goes into `entry`: the root, or anything but build
    /// output and hidden directories.
    fn is_entered(entry: &DirEntry) -> bool {
        let name = entry.file_name().to_str();
        let skipped = entry.file_type().is_dir()
            && name
                .is_some_and(|name| name == "target" || name.starts_with('.'));
        entry.depth() == 0 || !skipped
    }

    /// The path of `entry` relative to the root, when it is a `.rs` file
    /// with a `src` directory among its parents. A link to a file counts as
    /// the file it points to.
    #[expect(
        clippy::expect_used,
        reason = "WalkDir yields only paths under the root it starts from"
    )]
    fn source(&self, entry: &DirEntry) -> Option<PathBuf> {
        let path = entry
            .path()
            .strip_prefix(self.root)
            .expect("the walk starts at the root");
        let is_rust = !entry.file_type().is_dir()
            && path.extension().is_some_and(|extension| extension == "rs");
        let in_src = path.parent().is_some_and(|parent| {
            parent.components().any(|part| part.as_os_str() == "src")
        });
        (is_rust && in_src).then(|| path.to_path_buf())
    }
}

/// The source files under `root`, as paths relative to it, in path order.
pub(crate) fn source_files(root: &Path) -> Result<Vec<PathBuf>> {
    SourceTree { root }
        .files()
        .with_context(|| format!("listing files under {}", root.display()))
}
