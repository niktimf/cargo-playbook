//! One run: arguments, limits, files, checks, report and exit code.

use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use anyhow::{Context, Result};
use cargo_playbook_domain::check;
use clap::Parser;

use crate::cli::{Args, Cargo};
use crate::report::{self, Checked};
use crate::{config, sources};

/// How a run ended, before it becomes an exit code.
enum Outcome {
    /// No file breaks a rule.
    Clean,
    /// At least one file breaks a rule.
    Findings,
}

fn execute(args: &Args) -> Result<Outcome> {
    let mut stdout = io::stdout().lock();
    if args.rules {
        report::write_rules(&mut stdout)?;
        return Ok(Outcome::Clean);
    }
    let limits = config::limits(&args.root, args.settings())?;
    let checked = sources::source_files(&args.root)?
        .into_iter()
        .map(|path| {
            let full = args.root.join(&path);
            let text = fs::read_to_string(&full)
                .with_context(|| format!("reading {}", full.display()))?;
            let report = check(&text, limits);
            Ok(Checked { path, report })
        })
        .collect::<Result<Vec<_>>>()?;
    report::write(&mut stdout, args.format, &checked)?;
    // Unchecked rules do not fail the run: the file carries the `syntax`
    // marker, or it already has a `syntax` finding.
    let clean = checked.iter().all(|file| file.report.findings.is_empty());
    Ok(if clean {
        Outcome::Clean
    } else {
        Outcome::Findings
    })
}

/// Runs `cargo playbook`: exit code 0 without findings, 1 with findings,
/// 2 when the run itself fails.
pub(crate) fn run() -> ExitCode {
    const FINDINGS: u8 = 1;
    const FAILURE: u8 = 2;
    let Cargo::Playbook(args) = Cargo::parse();
    match execute(&args) {
        Ok(Outcome::Clean) => ExitCode::SUCCESS,
        Ok(Outcome::Findings) => ExitCode::from(FINDINGS),
        Err(error) => {
            let message = format!("cargo playbook: {error:#}\n");
            io::stderr()
                .write_all(message.as_bytes())
                .unwrap_or_default();
            ExitCode::from(FAILURE)
        }
    }
}
