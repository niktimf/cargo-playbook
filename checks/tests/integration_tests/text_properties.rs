//! A property of `check` over any text without markers: the report takes
//! one of the two forms the syntax spec gives, and nothing panics on the
//! way. The text is either any string or a string of pieces of Rust put
//! together at random, which lexes more often: open strings, comments and
//! groups, raw strings, `\r` and doc comments with nothing to document.

use cargo_playbook_checks::{Limits, Rule};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::check_one;

/// The most pieces in a text of pieces of Rust.
const MAX_PIECES: usize = 64;
/// Pieces of Rust that a text is put together from.
const PIECES: &[&str] = &[
    "fn",
    "struct",
    "impl",
    "pub",
    "mod",
    "use",
    "#[cfg(test)]",
    "f",
    "T",
    " ",
    "\n",
    "\r\n",
    "\r",
    "\t",
    "(",
    ")",
    "{",
    "}",
    "[",
    "]",
    "<",
    ">",
    ";",
    ":",
    "::",
    ",",
    ".",
    "#",
    "!",
    "=",
    "'",
    "\"",
    "r#\"",
    "\"#",
    "/*",
    "*/",
    "//",
    "///",
    "//!",
    "0",
    "é",
    "\\",
];
/// How a marker comment starts; a text with it may exempt rules.
const MARKER: &str = "cargo-playbook(";
/// The rules a file that does not parse leaves unchecked.
const UNCHECKED: [Rule; 3] = [Rule::FileSize, Rule::FileApi, Rule::ItemOrder];

fn texts() -> impl Strategy<Value = String> {
    let pieces =
        vec(select(PIECES), 0..=MAX_PIECES).prop_map(|pieces| pieces.concat());
    prop_oneof![any::<String>(), pieces]
        .prop_filter("a text without markers", |text| !text.contains(MARKER))
}

proptest! {
    #[test]
    fn a_file_gets_the_syntax_finding_alone_or_every_rule_checked(
        text in texts()
    ) {
        let report = check_one(&text, Limits::DEFAULT);

        match report.findings() {
            [finding] if finding.rule() == Rule::Syntax => {
                prop_assert_eq!(report.unchecked(), UNCHECKED.as_slice());
            }
            findings => {
                prop_assert!(
                    findings.iter().all(|finding| finding.rule() != Rule::Syntax),
                    "{report:?}"
                );
                prop_assert!(report.unchecked().is_empty(), "{report:?}");
            }
        }
    }
}
