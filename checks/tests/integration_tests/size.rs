use std::num::NonZeroUsize;

use assert2::{assert, check};
use cargo_playbook_checks::{Limits, Rule};

use crate::check_one;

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

    let report = check_one(&text, Limits::DEFAULT);

    assert!(let [finding] = report.findings());
    check!(finding.line() == NonZeroUsize::MIN);
    check!(finding.rule() == Rule::FileSize);
    check!(finding.message() == "251 code lines, the limit is 250");
}

#[test]
fn a_file_at_the_line_limit_passes() {
    let text = constants(250);

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn comments_blank_lines_and_the_test_module_do_not_count() {
    let text = "//! A module.\n\n/// One.\n// note\n/* block\n   comment */\n\
                const ONE: u8 = 1;\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    \
                fn one() {}\n}\n";
    let limits =
        Limits::new(NonZeroUsize::MIN, Limits::DEFAULT.visible_items());

    let report = check_one(text, limits);

    assert!(report.findings().is_empty());
}

#[test]
fn a_multiline_string_counts_every_line() {
    let text = "const TEXT: &str = \"first\nsecond\nthird\";\n";
    let two = NonZeroUsize::new(2).unwrap();
    let limits = Limits::new(two, Limits::DEFAULT.visible_items());

    let report = check_one(text, limits);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn the_file_size_marker_with_a_reason_exempts_the_file() {
    let text = format!(
        "{}// cargo-playbook(file-size): generated table\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn a_marker_without_a_reason_does_not_exempt_the_file() {
    let text = format!("{}// cargo-playbook(file-size):\n", constants(251));

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn six_visible_items_break_the_api_limit() {
    let text = functions(6, "pub(crate)");

    let report = check_one(&text, Limits::DEFAULT);

    assert!(let [finding] = report.findings());
    check!(finding.line() == NonZeroUsize::MIN);
    check!(finding.rule() == Rule::FileApi);
    check!(finding.message() == "6 visible items, the limit is 5");
}

#[test]
fn private_items_methods_reexports_and_modules_are_not_api() {
    let declarations = "pub mod a;\npub mod b;\npub mod c;\npub use a::A;\n\
                        pub use b::B;\npub use c::C;\npub struct S;\nimpl S {\n    \
                        pub fn one() {}\n    pub fn two() {}\n    pub fn three() {}\n    \
                        pub fn four() {}\n    pub fn five() {}\n    pub fn six() {}\n}\n";
    let text = format!("{declarations}{}", functions(6, ""));

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn the_file_api_marker_exempts_the_file() {
    let text = format!(
        "{}// cargo-playbook(file-api): one function per operation
",
        functions(6, "pub")
    );

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn items_of_the_test_module_are_not_api() {
    let text = format!(
        "pub fn one() {{}}\n#[cfg(test)]\nmod tests {{\n{}}}\n\
         #[cfg(test)]\npub fn helper() {{}}\n",
        functions(6, "pub")
    );
    let limits = Limits::new(Limits::DEFAULT.code_lines(), NonZeroUsize::MIN);

    let report = check_one(&text, limits);

    assert!(report.findings().is_empty());
}

#[test]
fn an_item_after_the_test_module_counts_its_lines() {
    let text =
        "const ONE: u8 = 1;\n#[cfg(test)]\nmod tests {}\nconst TWO: u8 = 2;\n";
    let limits =
        Limits::new(NonZeroUsize::MIN, Limits::DEFAULT.visible_items());

    let report = check_one(text, limits);

    assert!(let [finding] = report.findings());
    check!(finding.rule() == Rule::FileSize);
    check!(finding.message() == "2 code lines, the limit is 1");
}

#[test]
fn a_test_module_at_the_start_of_a_file_leaves_the_lines_below_counted() {
    let text = "#[cfg(test)]\nmod support;\n\nconst ONE: u8 = 1;\n\
                const TWO: u8 = 2;\n";
    let limits =
        Limits::new(NonZeroUsize::MIN, Limits::DEFAULT.visible_items());

    let report = check_one(text, limits);

    assert!(let [finding] = report.findings());
    check!(finding.rule() == Rule::FileSize);
    check!(finding.message() == "2 code lines, the limit is 1");
}

#[test]
fn an_item_after_the_test_module_counts_as_api() {
    let text = "#[cfg(test)]\nmod tests {}\npub fn one() {}\npub fn two() {}\n";
    let limits = Limits::new(Limits::DEFAULT.code_lines(), NonZeroUsize::MIN);

    let report = check_one(text, limits);

    assert!(let [finding] = report.findings());
    check!(finding.rule() == Rule::FileApi);
    check!(finding.message() == "2 visible items, the limit is 1");
}

#[test]
fn a_file_at_the_api_limit_passes() {
    let text = functions(5, "pub(crate)");

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn every_kind_of_visible_item_counts() {
    let text = "pub struct A;\npub(crate) enum B {}\npub(super) union C {\n    \
                x: u8,\n}\npub type D = u8;\npub trait E {}\n\
                pub(crate) const F: u8 = 0;\npub static G: u8 = 0;\n\
                pub(in crate) fn h() {}\n";
    let seven = NonZeroUsize::new(7).unwrap();
    let limits = Limits::new(Limits::DEFAULT.code_lines(), seven);

    let report = check_one(text, limits);

    assert!(let [finding] = report.findings());
    check!(finding.line() == NonZeroUsize::MIN);
    check!(finding.rule() == Rule::FileApi);
    check!(finding.message() == "8 visible items, the limit is 7");
}

#[test]
fn an_indented_marker_exempts_the_file() {
    let text = format!(
        "{}    // cargo-playbook(file-size): generated table\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn a_marker_exempts_the_file_from_its_rule_only() {
    let text = format!(
        "{}{}// cargo-playbook(file-size): generated\n",
        constants(251),
        functions(6, "pub")
    );

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileApi
    );
}

#[test]
fn a_marker_whose_reason_starts_with_a_space_does_not_exempt_the_file() {
    let text =
        format!("{}// cargo-playbook(file-size):  generated\n", constants(251));

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn a_marker_after_code_on_its_line_does_not_exempt_the_file() {
    let text = format!(
        "{}const LAST: u8 = 0; // cargo-playbook(file-size): generated\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn an_item_visible_only_in_its_own_module_is_not_api() {
    let text =
        format!("{}pub(in self) fn last() {{}}\n", functions(6, "pub(self)"));

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn a_marker_with_an_unknown_rule_name_does_not_exempt_the_file() {
    let text = format!(
        "{}// cargo-playbook(file-sise): generated table\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn a_marker_inside_a_raw_string_of_the_test_module_does_not_exempt_the_file() {
    let fixture = "#[cfg(test)]\nmod tests {\n    const FIXTURE: &str = r#\"\n\
                   // cargo-playbook(file-size): generated table\nconst ONE: u8 = 1;\n\"#;\n}\n";
    let text = format!("{}{fixture}", constants(251));

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn a_marker_inside_a_multiline_string_does_not_exempt_the_file() {
    let text = format!(
        "{}const HELP: &str = \"\n// cargo-playbook(file-size): generated table\n\";\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}

#[test]
fn a_marker_inside_a_block_comment_exempts_the_file() {
    let text = format!(
        "{}/*\n// cargo-playbook(file-size): generated table\n*/\n",
        constants(251)
    );

    let report = check_one(&text, Limits::DEFAULT);

    assert!(report.findings().is_empty());
}

#[test]
fn a_marker_of_the_old_form_does_not_exempt_the_file() {
    let text = format!("{}// file-size: generated table\n", constants(251));

    let report = check_one(&text, Limits::DEFAULT);

    check!(
        let [finding] = report.findings() && finding.rule() == Rule::FileSize
    );
}
