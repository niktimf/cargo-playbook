use std::fs;
use std::path::Path;

use assert_cmd::assert::Assert;
use assert_cmd::cargo::cargo_bin_cmd;
use assert2::assert;
use predicates::str::contains;
use tempfile::TempDir;

const ORDER_BROKEN: &str = "fn caller() {\n    helper();\n}\nfn helper() {}\n";
const GEN_MARKED: &str = "// cargo-playbook(syntax): gen blocks are unstable\nfn numbers() {\n    \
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

/// `cargo playbook` run on `root` with `args`.
fn run(root: &Path, args: &[&str]) -> Assert {
    cargo_bin_cmd!("cargo-playbook")
        .arg("playbook")
        .arg("--root")
        .arg(root)
        .args(args)
        .assert()
}

/// `cargo playbook` run with `args` alone, without `--root`.
fn run_without_root(args: &[&str]) -> Assert {
    cargo_bin_cmd!("cargo-playbook")
        .arg("playbook")
        .args(args)
        .assert()
}

/// The standard output of a run, as text.
fn stdout(result: &Assert) -> String {
    String::from_utf8_lossy(&result.get_output().stdout).into_owned()
}

fn constants(count: usize) -> String {
    (0..count)
        .map(|at| format!("const C{at}: u8 = 0;\n"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn a_clean_workspace_exits_with_zero() {
    let dir = workspace(&[("src/lib.rs", "pub fn one() {}\n")]);

    let result = run(dir.path(), &[]);

    result.code(0).stdout(
        "cargo playbook: 1 files checked, findings: 0, unchecked rules: 0\n",
    );
}

#[test]
fn a_finding_names_its_file_line_and_rule_and_exits_with_one() {
    let dir = workspace(&[("src/lib.rs", ORDER_BROKEN)]);

    let result = run(dir.path(), &[]);

    result.code(1).stdout(contains(
        "src/lib.rs:4: helper is declared below its first use at line 2 \
         [item-order]",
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

    let result = run(dir.path(), &[]);

    result
        .code(1)
        .stdout(contains("2 code lines, the limit is 1 [file-size]"));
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

    let result = run(dir.path(), &["--max-code-lines", "2"]);

    result.code(0);
}

#[test]
fn an_unknown_setting_fails_the_run() {
    let dir = workspace(&[
        ("Cargo.toml", "[workspace.metadata.playbook]\nmax-lines = 3\n"),
        ("src/lib.rs", "pub fn one() {}\n"),
    ]);

    let result = run(dir.path(), &[]);

    result.code(2).stderr(contains("unknown field"));
}

#[test]
fn a_zero_limit_fails_the_run() {
    let dir = workspace(&[
        ("Cargo.toml", "[workspace.metadata.playbook]\nmax-code-lines = 0\n"),
        ("src/lib.rs", "pub fn one() {}\n"),
    ]);

    let result = run(dir.path(), &[]);

    result.code(2).stderr(contains("nonzero"));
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

    let result = run(dir.path(), &[]);

    result.code(0).stdout(
        "cargo playbook: 1 files checked, findings: 0, unchecked rules: 0\n",
    );
}

#[test]
fn the_json_report_lists_every_finding() {
    let dir = workspace(&[("src/lib.rs", ORDER_BROKEN)]);

    let result = run(dir.path(), &["--format", "json"]);

    let report: serde_json::Value =
        serde_json::from_slice(&result.get_output().stdout).unwrap();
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

    let result = run(dir.path(), &[]);

    result.code(0).stdout(
        "src/lib.rs: file-size, file-api, item-order not checked: the file \
         does not parse\ncargo playbook: 1 files checked, findings: 0, \
         unchecked rules: 3\n",
    );
}

#[test]
fn the_json_report_lists_unchecked_rules() {
    let dir = workspace(&[("src/lib.rs", GEN_MARKED)]);

    let result = run(dir.path(), &["--format", "json"]);

    let report: serde_json::Value =
        serde_json::from_slice(&result.get_output().stdout).unwrap();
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
    let result = run_without_root(&["--rules"]);

    result
        .code(0)
        .stdout(contains("item-order\n"))
        .stdout(contains(
            "exempt a file: // cargo-playbook(file-size): <reason>",
        ));
}

#[test]
fn the_rules_list_with_a_report_format_fails_the_run() {
    let result = run_without_root(&["--rules", "--format", "json"]);

    result.code(2).stdout("").stderr(contains("--format"));
}

#[test]
fn the_rules_list_with_a_root_fails_the_run() {
    let dir = workspace(&[]);

    let result = run(dir.path(), &["--rules"]);

    result.code(2).stdout("").stderr(contains("--root"));
}

#[test]
fn files_in_nested_src_directories_are_checked() {
    let clean = "pub fn one() {}\n";
    let dir = workspace(&[
        ("src/lib.rs", clean),
        ("src/rules/mod.rs", clean),
        ("domain/src/lib.rs", clean),
    ]);

    let result = run(dir.path(), &[]);

    result.stdout(
        "cargo playbook: 3 files checked, findings: 0, unchecked rules: 0\n",
    );
}

#[test]
fn files_are_reported_in_the_order_of_their_paths() {
    let dir =
        workspace(&[("src/b.rs", ORDER_BROKEN), ("src/a.rs", ORDER_BROKEN)]);

    let result = run(dir.path(), &[]);

    let report = stdout(&result);
    let files: Vec<&str> = report
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(file, _)| file)
        .filter(|file| file.starts_with("src/"))
        .collect();
    assert!(files == ["src/a.rs", "src/b.rs"]);
}

#[test]
fn a_file_that_is_not_utf8_fails_the_run() {
    let dir = workspace(&[]);
    let source = dir.path().join("src");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("lib.rs"), [0xff, 0xfe]).unwrap();

    let result = run(dir.path(), &[]);

    result
        .code(2)
        .stderr(contains("reading"))
        .stderr(contains("src/lib.rs"));
}

#[test]
fn without_a_manifest_the_default_line_limit_applies() {
    let text = constants(251);
    let dir = workspace(&[("src/lib.rs", &text)]);

    let result = run(dir.path(), &[]);

    result.stdout(contains("251 code lines, the limit is 250 [file-size]"));
}

#[test]
fn a_workspace_limit_wins_over_a_package_limit() {
    let manifest = "[package]\nname = \"one\"\n\n[package.metadata.playbook]\n\
                    max-code-lines = 1\n\n[workspace]\n\n\
                    [workspace.metadata.playbook]\nmax-code-lines = 3\n";
    let dir = workspace(&[
        ("Cargo.toml", manifest),
        ("src/lib.rs", "const ONE: u8 = 1;\nconst TWO: u8 = 2;\n"),
    ]);

    let result = run(dir.path(), &[]);

    result.code(0);
}

#[test]
fn a_zero_limit_on_the_command_line_fails_the_run() {
    let dir = workspace(&[("src/lib.rs", "pub fn one() {}\n")]);

    let result = run(dir.path(), &["--max-code-lines", "0"]);

    result.code(2);
}

#[test]
fn the_findings_of_a_file_follow_the_order_of_the_rules() {
    let text = "fn caller() {\n    helper();\n}\npub fn other() {}\n\
                pub fn helper() {}\n";
    let dir = workspace(&[("src/lib.rs", text)]);

    let result =
        run(dir.path(), &["--max-code-lines", "1", "--max-visible-items", "1"]);

    let report = stdout(&result);
    let rules: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("src/lib.rs:"))
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(_, rule)| rule)
        .collect();
    assert!(rules == ["[file-size]", "[file-api]", "[item-order]"]);
}
