use assert2::{assert, check};
use cargo_playbook_domain::{Finding, Limits, Rule, check};

#[test]
fn a_file_that_does_not_parse_gets_one_syntax_finding() {
    let text = "fn ok() {}\n\nfn broken( {\n";

    let findings = check(text, Limits::DEFAULT);

    check!(let [Finding { rule: Rule::Syntax, line: 3, .. }] = findings.as_slice());
}

#[test]
fn the_syntax_marker_skips_a_file_the_parser_does_not_know() {
    let text = "// syntax: gen blocks are unstable
fn numbers() {
    \
                let _ = gen { yield 1; };
}
";

    let findings = check(text, Limits::DEFAULT);

    assert!(findings.is_empty());
}
