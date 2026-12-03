//! One run: arguments, limits, files, checks, report and exit code.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use cargo_playbook_checks::check;
use clap::Parser;

use crate::cli::{Args, Cargo, Format};
use crate::config::Settings;
use crate::{config, report, sources};

/// How a run ended, before it becomes an exit code.
enum Outcome {
    /// No file breaks a rule.
    Clean,
    /// At least one file breaks a rule.
    Findings,
}

/// What a run does, decided once from its arguments.
enum Action<'a> {
    /// List the rules and exit without checking.
    ListRules,
    /// Check the files under `root`, with the limits the command line
    /// sets, and report in `format`.
    Check {
        root: &'a Path,
        settings: Settings,
        format: Format,
    },
}

impl<'a> From<&'a Args> for Action<'a> {
    fn from(args: &'a Args) -> Self {
        if args.rules {
            Self::ListRules
        } else {
            Self::Check {
                root: &args.root,
                settings: args.settings,
                format: args.format,
            }
        }
    }
}

impl Action<'_> {
    /// Does the action and writes what it reports to `out`.
    fn run(self, out: &mut impl Write) -> Result<Outcome> {
        match self {
            Self::ListRules => {
                report::write_rules(out)?;
                Ok(Outcome::Clean)
            }
            Self::Check {
                root,
                settings,
                format,
            } => {
                let limits = config::limits(root, settings)?;
                let files = sources::read(root)?;
                let report = check(&files, limits);
                report::write(out, format, &report)?;
                // Unchecked rules do not fail the run: the file carries the
                // `syntax` marker, or it already has a `syntax` finding.
                Ok(if report.is_clean() {
                    Outcome::Clean
                } else {
                    Outcome::Findings
                })
            }
        }
    }
}

/// Runs `cargo playbook`: exit code 0 without findings, 1 with findings,
/// 2 when the run itself fails.
pub(crate) fn run() -> ExitCode {
    const FINDINGS: u8 = 1;
    const FAILURE: u8 = 2;
    let Cargo::Playbook(args) = Cargo::parse();
    let mut stdout = io::stdout().lock();
    match Action::from(&args).run(&mut stdout) {
        Ok(Outcome::Clean) => ExitCode::SUCCESS,
        Ok(Outcome::Findings) => ExitCode::from(FINDINGS),
        Err(error) => {
            let message = format!("cargo playbook: {error:#}\n");
            // With stderr gone there is nowhere left to report the error; the
            // exit code still says the run failed.
            io::stderr()
                .write_all(message.as_bytes())
                .unwrap_or_default();
            ExitCode::from(FAILURE)
        }
    }
}
