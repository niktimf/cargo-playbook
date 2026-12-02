use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use assert2::{assert, check};
use tempfile::TempDir;

const ORDER_BROKEN: &str = "fn caller() {\n    helper();\n}\nfn helper() {}\n";
const GEN_MARKED: &str = "// syntax: gen blocks are unstable\nfn numbers() {\n    \
                          let _ = gen { yield 1; };\n}\n";

fn workspace(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let full = dir.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
    dir
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-playbook"))
        .arg("playbook")
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn a_clean_workspace_exits_with_zero() {
    let dir = workspace(&[("src/lib.rs", "pub fn one() {}\n")]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(0));
    check!(
        stdout(&output)
            == "cargo playbook: 1 files checked, findings: 0, unchecked rules: 0\n"
    );
}

#[test]
fn a_finding_names_its_file_line_and_rule_and_exits_with_one() {
    let dir = workspace(&[("src/lib.rs", ORDER_BROKEN)]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(1));
    check!(stdout(&output).contains(
        "src/lib.rs:4: helper is declared below its first use at line 2 \
         [item-order]"
    ));
}

#[test]
fn limits_from_the_manifest_apply() {
    let dir = workspace(&[
        (
            "Cargo.toml",
            "[workspace]\n\n[workspace.metadata.playbook]\nmax-code-lines = 1\n",
        ),
        ("src/lib.rs", "const ONE: u8 = 1;\nconst TWO: u8 = 2;\n"),
    ]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(1));
    check!(
        stdout(&output).contains("2 code lines, the limit is 1 [file-size]")
    );
}

#[test]
fn the_command_line_overrides_the_manifest() {
    let dir = workspace(&[
        (
            "Cargo.toml",
            "[package]\nname = \"one\"\n\n[package.metadata.playbook]\n\
             max-code-lines = 1\n",
        ),
        ("src/lib.rs", "const ONE: u8 = 1;\nconst TWO: u8 = 2;\n"),
    ]);

    let output = run(dir.path(), &["--max-code-lines", "2"]);

    check!(output.status.code() == Some(0));
}

#[test]
fn an_unknown_setting_fails_the_run() {
    let dir = workspace(&[
        ("Cargo.toml", "[workspace.metadata.playbook]\nmax-lines = 3\n"),
        ("src/lib.rs", "pub fn one() {}\n"),
    ]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(2));
    check!(String::from_utf8_lossy(&output.stderr).contains("unknown field"));
}

#[test]
fn a_zero_limit_fails_the_run() {
    let dir = workspace(&[
        ("Cargo.toml", "[workspace.metadata.playbook]\nmax-code-lines = 0\n"),
        ("src/lib.rs", "pub fn one() {}\n"),
    ]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(2));
    check!(String::from_utf8_lossy(&output.stderr).contains("nonzero"));
}

#[test]
fn build_output_hidden_directories_and_files_outside_src_are_skipped() {
    let broken = "fn broken( {\n";
    let dir = workspace(&[
        ("src/lib.rs", "pub fn one() {}\n"),
        ("target/debug/src/out.rs", broken),
        (".cache/src/old.rs", broken),
        ("tests/broken.rs", broken),
        ("build.rs", broken),
    ]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(0));
    check!(
        stdout(&output)
            == "cargo playbook: 1 files checked, findings: 0, unchecked rules: 0\n"
    );
}

#[test]
fn the_json_report_lists_every_finding() {
    let dir = workspace(&[("src/lib.rs", ORDER_BROKEN)]);

    let output = run(dir.path(), &["--format", "json"]);

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report
            == serde_json::json!({
                "files": 1,
                "findings": [{
                    "file": "src/lib.rs",
                    "line": 4,
                    "rule": "item-order",
                    "message": "helper is declared below its first use at line 2",
                }],
                "unchecked": [],
            })
    );
}

#[test]
fn rules_a_marked_file_could_not_run_are_listed_and_the_run_passes() {
    let dir = workspace(&[("src/lib.rs", GEN_MARKED)]);

    let output = run(dir.path(), &[]);

    check!(output.status.code() == Some(0));
    check!(
        stdout(&output)
            == "src/lib.rs: file-size, file-api, item-order not checked: the \
                file does not parse\ncargo playbook: 1 files checked, \
                findings: 0, unchecked rules: 3\n"
    );
}

#[test]
fn the_json_report_lists_unchecked_rules() {
    let dir = workspace(&[("src/lib.rs", GEN_MARKED)]);

    let output = run(dir.path(), &["--format", "json"]);

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report["unchecked"]
            == serde_json::json!([{
                "file": "src/lib.rs",
                "rules": ["file-size", "file-api", "item-order"],
            }])
    );
}

#[test]
fn the_rules_list_names_every_rule_and_its_marker() {
    let dir = workspace(&[]);

    let output = run(dir.path(), &["--rules"]);

    let listing = stdout(&output);
    check!(output.status.code() == Some(0));
    check!(listing.contains("item-order\n"));
    check!(listing.contains("exempt a file: // file-size: <reason>"));
}
