use std::num::NonZeroUsize;

use assert2::{assert, check};
use cargo_playbook_domain::{Finding, Limits, Rule, check};

fn constants(count: usize) -> String {
    (0..count)
        .map(|at| format!("const C{at}: u8 = 0;\n"))
        .collect::<Vec<_>>()
        .concat()
}

fn functions(count: usize, visibility: &str) -> String {
    (0..count)
        .map(|at| format!("{visibility} fn f{at}() {{}}\n"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn a_file_over_the_line_limit_is_reported() {
    let text = constants(251);

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(
        findings
            == [Finding {
                line: 1,
                rule: Rule::FileSize,
                message: "251 code lines, the limit is 250".to_owned(),
            }]
    );
}

#[test]
fn a_file_at_the_line_limit_passes() {
    let text = constants(250);

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(findings.is_empty());
}

#[test]
fn comments_blank_lines_and_the_test_module_do_not_count() {
    let text = "//! A module.\n\n/// One.\n// note\n/* block\n   comment */\n\
                const ONE: u8 = 1;\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    \
                fn one() {}\n}\n";
    let limits =
        Limits::new(NonZeroUsize::MIN, Limits::DEFAULT.visible_items());

    let findings = check(text, limits).findings;

    assert!(findings.is_empty());
}

#[test]
fn a_multiline_string_counts_every_line() {
    let text = "const TEXT: &str = \"first\nsecond\nthird\";\n";
    let two = NonZeroUsize::new(2).unwrap();
    let limits = Limits::new(two, Limits::DEFAULT.visible_items());

    let findings = check(text, limits).findings;

    check!(let [Finding { rule: Rule::FileSize, .. }] = findings.as_slice());
}

#[test]
fn the_file_size_marker_with_a_reason_exempts_the_file() {
    let text = format!("{}// file-size: generated table\n", constants(251));

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(findings.is_empty());
}

#[test]
fn a_marker_without_a_reason_does_not_exempt_the_file() {
    let text = format!("{}// file-size:\n", constants(251));

    let findings = check(&text, Limits::DEFAULT).findings;

    check!(let [Finding { rule: Rule::FileSize, .. }] = findings.as_slice());
}

#[test]
fn six_visible_items_break_the_api_limit() {
    let text = functions(6, "pub(crate)");

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(
        findings
            == [Finding {
                line: 1,
                rule: Rule::FileApi,
                message: "6 visible items, the limit is 5".to_owned(),
            }]
    );
}

#[test]
fn private_items_methods_reexports_and_modules_are_not_api() {
    let declarations = "pub mod a;\npub mod b;\npub mod c;\npub use a::A;\n\
                        pub use b::B;\npub use c::C;\npub struct S;\nimpl S {\n    \
                        pub fn one() {}\n    pub fn two() {}\n    pub fn three() {}\n    \
                        pub fn four() {}\n    pub fn five() {}\n    pub fn six() {}\n}\n";
    let text = format!("{declarations}{}", functions(6, ""));

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(findings.is_empty());
}

#[test]
fn the_file_api_marker_exempts_the_file() {
    let text = format!(
        "{}// file-api: one function per operation
",
        functions(6, "pub")
    );

    let findings = check(&text, Limits::DEFAULT).findings;

    assert!(findings.is_empty());
}

#[test]
fn items_of_the_test_module_are_not_api() {
    let text = format!(
        "pub fn one() {{}}\n#[cfg(test)]\nmod tests {{\n{}}}\n\
         #[cfg(test)]\npub fn helper() {{}}\n",
        functions(6, "pub")
    );
    let limits = Limits::new(Limits::DEFAULT.code_lines(), NonZeroUsize::MIN);

    let findings = check(&text, limits).findings;

    assert!(findings.is_empty());
}
