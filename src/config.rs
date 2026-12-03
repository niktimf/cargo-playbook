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
use cargo_playbook_checks::Limits;
use serde::Deserialize;

/// Limits the command line or a project sets; an unset one keeps the next
/// source. The command line reads them as options, `Cargo.toml` as keys of
/// the same names.
#[derive(Debug, Clone, Copy, Default, Deserialize, clap::Args)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Settings {
    /// Most code lines in a file; overrides Cargo.toml.
    #[arg(long, value_name = "LINES")]
    max_code_lines: Option<NonZeroUsize>,
    /// Most items a file makes visible outside it; overrides Cargo.toml.
    #[arg(long, value_name = "ITEMS")]
    max_visible_items: Option<NonZeroUsize>,
}

impl Settings {
    /// These settings, with the unset ones taken from `fallback`.
    fn or(self, fallback: Self) -> Self {
        let max_code_lines = self.max_code_lines.or(fallback.max_code_lines);
        let max_visible_items =
            self.max_visible_items.or(fallback.max_visible_items);
        Self {
            max_code_lines,
            max_visible_items,
        }
    }

    fn limits(self) -> Limits {
        let code_lines =
            self.max_code_lines.unwrap_or(Limits::DEFAULT.code_lines());
        let visible_items = self
            .max_visible_items
            .unwrap_or(Limits::DEFAULT.visible_items());
        Limits::new(code_lines, visible_items)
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

impl Section {
    /// The settings of `[<section>.metadata.playbook]`, when the section
    /// has that table.
    fn playbook(self) -> Option<Settings> {
        self.metadata?.playbook
    }
}

/// The parts of a manifest the settings live in.
#[derive(Debug, Default, Deserialize)]
struct Manifest {
    workspace: Option<Section>,
    package: Option<Section>,
}

impl Manifest {
    /// The name of the manifest in the root of a workspace.
    const FILE: &str = "Cargo.toml";

    /// The manifest of the workspace at `root`.
    fn read(root: &Path) -> Result<Self> {
        let path = root.join(Self::FILE);
        Self::from_file(&path)
            .with_context(|| format!("reading {}", path.display()))
    }

    /// The manifest at `path`. Without a file there the manifest is empty,
    /// and the limits come from the command line and the defaults.
    fn from_file(path: &Path) -> Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.into()),
        };
        let manifest = toml::from_str(&text)?;
        Ok(manifest)
    }

    /// The settings the manifest sets: `[workspace]` first, then
    /// `[package]`.
    fn settings(self) -> Settings {
        let workspace = self.workspace.and_then(Section::playbook);
        let package = self.package.and_then(Section::playbook);
        workspace
            .unwrap_or_default()
            .or(package.unwrap_or_default())
    }
}

/// The limits for the workspace at `root`: the command line first, then
/// its `Cargo.toml`, then the defaults.
pub(crate) fn limits(root: &Path, command_line: Settings) -> Result<Limits> {
    let manifest = Manifest::read(root)?;
    let settings = command_line.or(manifest.settings());
    let limits = settings.limits();
    Ok(limits)
}
