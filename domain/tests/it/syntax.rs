use assert2::{assert, check};
use cargo_playbook_domain::{FileReport, Finding, Limits, Rule, check};

const GEN_BLOCK: &str = "fn numbers() {\n    let _ = gen { yield 1; };\n}\n";

#[test]
fn a_file_that_does_not_parse_gets_one_syntax_finding() {
    let text = "fn ok() {}\n\nfn broken( {\n";

    let report = check(text, Limits::DEFAULT);

    check!(let [Finding { rule: Rule::Syntax, line: 3, .. }] = report.findings.as_slice());
}

#[test]
fn the_syntax_marker_leaves_the_other_rules_unchecked() {
    let text = format!("// syntax: gen blocks are unstable\n{GEN_BLOCK}");

    let report = check(&text, Limits::DEFAULT);

    assert!(
        report
            == FileReport {
                findings: Vec::new(),
                unchecked: vec![Rule::FileSize, Rule::FileApi, Rule::ItemOrder],
            }
    );
}

#[test]
fn a_rule_marker_takes_the_rule_off_the_unchecked_list() {
    let text = format!(
        "// syntax: gen blocks are unstable\n// file-size: generated\n\
         {GEN_BLOCK}"
    );

    let report = check(&text, Limits::DEFAULT);

    assert!(report.unchecked == [Rule::FileApi, Rule::ItemOrder]);
}

#[test]
fn the_other_rules_of_a_file_that_does_not_parse_are_unchecked() {
    let text = "fn ok() {}\n\nfn broken( {\n";

    let report = check(text, Limits::DEFAULT);

    assert!(
        report.unchecked == [Rule::FileSize, Rule::FileApi, Rule::ItemOrder]
    );
}
