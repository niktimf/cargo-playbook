use assert2::{assert, check};
use cargo_playbook_checks::{Finding, Limits, Rule};

use crate::check_one;

const GEN_BLOCK: &str = "fn numbers() {\n    let _ = gen { yield 1; };\n}\n";

#[test]
fn a_file_that_does_not_parse_gets_one_syntax_finding() {
    let text = "fn ok() {}\n\nfn broken( {\n";

    let report = check_one(text, Limits::DEFAULT);

    assert!(let [Finding {
            rule: Rule::Syntax,
            line,
            ..
        }] = report.findings.as_slice()
    );
    check!(line.get() == 3);
}

#[test]
fn the_syntax_marker_leaves_the_other_rules_unchecked() {
    let text = format!(
        "// cargo-playbook(syntax): gen blocks are unstable\n{GEN_BLOCK}"
    );

    let report = check_one(&text, Limits::DEFAULT);

    check!(report.findings.is_empty());
    check!(
        report.unchecked == [Rule::FileSize, Rule::FileApi, Rule::ItemOrder]
    );
}

#[test]
fn a_rule_marker_takes_the_rule_off_the_unchecked_list() {
    let text = format!(
        "// cargo-playbook(syntax): gen blocks are unstable\n// cargo-playbook(file-size): generated\n\
         {GEN_BLOCK}"
    );

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.unchecked == [Rule::FileApi, Rule::ItemOrder]);
}

#[test]
fn the_other_rules_of_a_file_that_does_not_parse_are_unchecked() {
    let text = "fn ok() {}\n\nfn broken( {\n";

    let report = check_one(text, Limits::DEFAULT);

    assert!(
        report.unchecked == [Rule::FileSize, Rule::FileApi, Rule::ItemOrder]
    );
}

#[test]
fn the_syntax_marker_works_in_a_file_that_does_not_split_into_tokens() {
    let text = "// cargo-playbook(syntax): broken on purpose\nfn broken() {\n";

    let report = check_one(text, Limits::DEFAULT);

    check!(report.findings.is_empty());
    check!(
        report.unchecked == [Rule::FileSize, Rule::FileApi, Rule::ItemOrder]
    );
}

#[test]
fn a_comment_that_starts_with_a_rule_name_is_not_a_marker() {
    let text = format!("// syntax: gen blocks are unstable\n{GEN_BLOCK}");

    let report = check_one(&text, Limits::DEFAULT);

    check!(let [Finding { rule: Rule::Syntax, .. }] = report.findings.as_slice());
}
