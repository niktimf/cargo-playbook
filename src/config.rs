//! Limits a project sets in its `Cargo.toml`:
//!
//! ```toml
//! [workspace.metadata.playbook]
//! max-code-lines = 300
//! max-visible-items = 8
//! ```
//!
//! A single package without `[workspace]` uses `[package.metadata.playbook]`.

use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::path::Path;

use anyhow::{Context, Result};
use cargo_playbook_domain::Limits;
use serde::Deserialize;

/// Limits a project or the command line sets; an unset one keeps the next
/// source.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) max_code_lines: Option<NonZeroUsize>,
    pub(crate) max_visible_items: Option<NonZeroUsize>,
}

impl Settings {
    /// These settings, with the unset ones taken from `fallback`.
    const fn or(self, fallback: Self) -> Self {
        Self {
            max_code_lines: match self.max_code_lines {
                Some(lines) => Some(lines),
                None => fallback.max_code_lines,
            },
            max_visible_items: match self.max_visible_items {
                Some(items) => Some(items),
                None => fallback.max_visible_items,
            },
        }
    }

    fn limits(self) -> Limits {
        Limits::new(
            self.max_code_lines.unwrap_or(Limits::DEFAULT.code_lines()),
            self.max_visible_items
                .unwrap_or(Limits::DEFAULT.visible_items()),
        )
    }
}

/// The tables of `metadata`; only `playbook` is read.
#[derive(Debug, Default, Deserialize)]
struct Metadata {
    playbook: Option<Settings>,
}

/// The `metadata` table of `[workspace]` or `[package]`.
#[derive(Debug, Default, Deserialize)]
struct Section {
    metadata: Option<Metadata>,
}

/// The parts of a manifest the settings live in.
#[derive(Debug, Default, Deserialize)]
struct Manifest {
    workspace: Option<Section>,
    package: Option<Section>,
}

impl Manifest {
    fn settings(self) -> Settings {
        let playbook = |section: Option<Section>| section?.metadata?.playbook;
        let package = playbook(self.package).unwrap_or_default();
        playbook(self.workspace).unwrap_or_default().or(package)
    }
}

/// The limits for the workspace at `root`: the command line first, then
/// its `Cargo.toml`, then the defaults.
pub(crate) fn limits(root: &Path, command_line: Settings) -> Result<Limits> {
    let path = root.join("Cargo.toml");
    let manifest = match fs::read_to_string(&path) {
        Ok(text) => toml::from_str(&text)
            .with_context(|| format!("reading {}", path.display()))?,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Manifest::default()
        }
        Err(error) => {
            return Err(error)
                .with_context(|| format!("reading {}", path.display()));
        }
    };
    Ok(command_line.or(manifest.settings()).limits())
}
