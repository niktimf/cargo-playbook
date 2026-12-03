//! The Rust source files of a workspace and their text: every `.rs` file
//! under a `src` directory, with `target` and hidden directories left out.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cargo_playbook_checks::SourceText;
use walkdir::{DirEntry, WalkDir};

/// A directory tree and which files in it are Rust sources.
struct SourceTree<'a> {
    root: &'a Path,
}

impl SourceTree<'_> {
    /// The source files, as paths relative to the root, in path order.
    fn files(&self) -> walkdir::Result<Vec<PathBuf>> {
        let entries = WalkDir::new(self.root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(Self::is_entered)
            .collect::<walkdir::Result<Vec<_>>>()?;
        let sources = entries
            .iter()
            .filter_map(|entry| self.source(entry))
            .collect();
        Ok(sources)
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

    /// The text of the source file at `path`, relative to the root.
    fn read(&self, path: PathBuf) -> Result<SourceText> {
        let full = self.root.join(&path);
        let text = fs::read_to_string(&full)
            .with_context(|| format!("reading {}", full.display()))?;
        Ok(SourceText { path, text })
    }
}

/// The source files under `root` with their text, as paths relative to it,
/// in path order.
pub(crate) fn read(root: &Path) -> Result<Vec<SourceText>> {
    let tree = SourceTree { root };
    let paths = tree
        .files()
        .with_context(|| format!("listing files under {}", root.display()))?;
    paths.into_iter().map(|path| tree.read(path)).collect()
}
