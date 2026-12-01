//! The Rust source files of a workspace: every `.rs` file under a `src`
//! directory, with `target` and hidden directories left out.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use anyhow::{Context, Result};

/// Whether the walk skips the directory: build output or a hidden one.
fn is_skipped(directory: &Path) -> bool {
    directory
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| name == "target" || name.starts_with('.'))
}

/// Every file under `directory`, skipped directories left out.
fn walk(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = fs::read_dir(directory)?.collect::<io::Result<Vec<_>>>()?;
    let nested = entries
        .iter()
        .map(|entry| {
            let path = entry.path();
            if !entry.file_type()?.is_dir() {
                Ok(vec![path])
            } else if is_skipped(&path) {
                Ok(Vec::new())
            } else {
                walk(&path)
            }
        })
        .collect::<io::Result<Vec<_>>>()?;
    Ok(nested.into_iter().flatten().collect())
}

/// The source files under `root`, as paths relative to it, sorted.
pub(crate) fn source_files(root: &Path) -> Result<Vec<PathBuf>> {
    let files = walk(root)
        .with_context(|| format!("listing files under {}", root.display()))?;
    let relative: BTreeSet<PathBuf> = files
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|path| path.strip_prefix(root).ok())
        .filter(|path| {
            path.parent().is_some_and(|parent| {
                parent
                    .components()
                    .any(|part| part == Component::Normal(OsStr::new("src")))
            })
        })
        .map(Path::to_path_buf)
        .collect();
    Ok(relative.into_iter().collect())
}
