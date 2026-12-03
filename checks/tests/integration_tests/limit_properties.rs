//! Properties of the two limit rules over generated files. A file is made
//! of pieces of Rust that hold a known number of code lines or visible
//! items, mixed with blank lines and comments, and sometimes ends with the
//! test module and items after it. Whatever the mix, the count of the
//! pieces decides the finding.

use std::iter;
use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

use cargo_playbook_checks::{Limits, Rule};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::check_one;

/// The most pieces in the body of a generated file.
const MAX_PIECES: usize = 24;
/// How far from the count of a file a generated limit goes; also the most
/// `//!` lines and items after the test module.
const REACH: usize = 3;

/// A piece of a generated file: Rust text with `NAME` where an item takes
/// its name, and what the rule under test counts in it: code lines for
/// `file-size`, visible items for `file-api`.
#[derive(Debug, Clone, Copy)]
struct Piece {
    text: &'static str,
    counted: usize,
}

impl Piece {
    /// What stands for the name of an item; each item gets its own.
    const NAME: &str = "NAME";
    /// The inner doc comment a file may start with.
    const HEADER: Self = Self::new("//! Docs.\n", 0);
    /// Lines without a token: a blank line, a line comment and a block
    /// comment over two lines.
    const FILLERS: &[Self] = &[
        Self::new("\n", 0),
        Self::new("// note\n", 0),
        Self::new("/* block\n   comment */\n", 0),
    ];
    /// Private items with their code lines: comments and blank lines next
    /// to code or inside an item, attributes, two items on one line, and
    /// string literals over several lines.
    const CODE: &[Self] = &[
        Self::new("const NAME: u8 = 0;\n", 1),
        Self::new("const NAME: u8 = 0; // note\n", 1),
        Self::new("/* note */ const NAME: u8 = 0;\n", 1),
        Self::new("/// Doc.\nconst NAME: u8 = 0;\n", 1),
        Self::new("const NAME: u8 = 0; const NAME_B: u8 = 0;\n", 1),
        Self::new("#[derive(Debug)]\nstruct NAME {\n    x: u8,\n}\n", 4),
        Self::new("fn NAME() {\n    // note\n\n    let _ = 0;\n}\n", 3),
        Self::new("const NAME: &str = \"\n\n\";\n", 3),
        Self::new("const NAME: &str = r\"\n// not a comment\n\";\n", 3),
    ];
    /// Items the file-api rule counts: each kind it counts, with each
    /// visibility that reaches outside the file.
    const API_ITEMS: &[Self] = &[
        Self::new("pub fn NAME() {}\n", 1),
        Self::new("/// Doc.\npub(crate) struct NAME;\n", 1),
        Self::new("pub(super) enum NAME {}\n", 1),
        Self::new("pub(super) union NAME {\n    x: u8,\n}\n", 1),
        Self::new("pub(crate) type NAME = u8;\n", 1),
        Self::new("pub trait NAME {}\n", 1),
        Self::new("pub trait NAME = Clone;\n", 1),
        Self::new("pub(in crate) const NAME: u8 = 0;\n", 1),
        Self::new("pub static NAME: u8 = 0;\n", 1),
    ];
    /// Items the file-api rule does not count: private items, items
    /// visible only in their module, re-exports, modules, methods and
    /// macros.
    const OTHER_ITEMS: &[Self] = &[
        Self::new("fn NAME() {}\n", 0),
        Self::new("pub(self) fn NAME() {}\n", 0),
        Self::new("pub(in self) struct NAME;\n", 0),
        Self::new("pub use std::fmt as NAME;\n", 0),
        Self::new("pub mod NAME {\n    pub fn inner() {}\n}\n", 0),
        Self::new("struct NAME;\nimpl NAME {\n    pub fn method() {}\n}\n", 0),
        Self::new("macro_rules! NAME {\n    () => {};\n}\n", 0),
    ];
    /// The test module: neither rule counts it.
    const TEST_MODULE: Self =
        Self::new("#[cfg(test)]\nmod NAME {\n    pub fn helper() {}\n}\n", 0);
    /// Items after the test module: neither rule counts them either.
    const AFTER_TESTS: &[Self] = &[
        Self::new("pub fn NAME() {}\n", 0),
        Self::new("const NAME: u8 = 0;\n", 0),
        Self::new("#[cfg(test)]\npub fn NAME() {}\n", 0),
    ];

    const fn new(text: &'static str, counted: usize) -> Self {
        Self { text, counted }
    }
}

/// A generated file and what the rule under test counts in it.
#[derive(Debug, Clone)]
struct Sample {
    text: String,
    counted: usize,
}

impl Sample {
    /// The file of `pieces` in their order, each item with a name of its
    /// own.
    fn of(pieces: &[Piece]) -> Self {
        let text = pieces
            .iter()
            .zip(0..)
            .map(|(piece, at)| {
                piece.text.replace(Piece::NAME, &format!("N{at}"))
            })
            .collect();
        let counted = pieces.iter().map(|piece| piece.counted).sum();
        Self { text, counted }
    }
}

/// Files of `items` mixed with fillers, after up to `REACH` `//!` lines;
/// half of them end with the test module and items after it.
fn files_of(
    items: impl Strategy<Value = Piece>,
) -> impl Strategy<Value = Sample> {
    let header = vec(Just(Piece::HEADER), 0..=REACH);
    let body = vec(
        prop_oneof![1 => select(Piece::FILLERS), 2 => items],
        1..=MAX_PIECES,
    );
    let tests = vec(select(Piece::AFTER_TESTS), 0..=REACH).prop_map(|after| {
        iter::once(Piece::TEST_MODULE)
            .chain(after)
            .collect::<Vec<_>>()
    });
    let tail = prop_oneof![Just(Vec::new()), tests];
    (header, body, tail).prop_map(|parts| {
        let parts: [Vec<Piece>; 3] = parts.into();
        Sample::of(&parts.concat())
    })
}

fn limit_in(
    range: RangeInclusive<usize>,
) -> impl Strategy<Value = NonZeroUsize> {
    range.prop_filter_map("a limit is not zero", NonZeroUsize::new)
}

/// A file and a limit of its count or up to `REACH` more; a file without
/// anything counted gets a limit from 1.
fn within_limit(
    files: impl Strategy<Value = Sample>,
) -> impl Strategy<Value = (Sample, NonZeroUsize)> {
    files.prop_flat_map(|file| {
        let least = file.counted.max(1);
        (Just(file), limit_in(least..=least + REACH))
    })
}

/// A file and a limit from 1 to `REACH` below its count; a limit is at
/// least 1, so the file has a count of at least 2.
fn over_limit(
    files: impl Strategy<Value = Sample>,
) -> impl Strategy<Value = (Sample, NonZeroUsize)> {
    files
        .prop_filter("a count of at least 2", |file| file.counted >= 2)
        .prop_flat_map(|file| {
            let least = file.counted.saturating_sub(REACH).max(1);
            let most = file.counted - 1;
            (Just(file), limit_in(least..=most))
        })
}

proptest! {
    #[test]
    fn code_lines_within_the_limit_give_no_finding(
        (file, limit) in within_limit(files_of(select(Piece::CODE)))
    ) {
        let limits = Limits::new(limit, Limits::DEFAULT.visible_items());

        let report = check_one(&file.text, limits);

        prop_assert!(report.findings().is_empty(), "{report:?}");
    }

    #[test]
    fn code_lines_over_the_limit_give_one_file_size_finding(
        (file, limit) in over_limit(files_of(select(Piece::CODE)))
    ) {
        let limits = Limits::new(limit, Limits::DEFAULT.visible_items());

        let report = check_one(&file.text, limits);

        let [finding] = report.findings() else {
            return Err(TestCaseError::fail(format!("{report:?}")));
        };
        let message =
            format!("{} code lines, the limit is {limit}", file.counted);
        prop_assert_eq!(finding.rule(), Rule::FileSize);
        prop_assert_eq!(finding.line().get(), 1);
        prop_assert_eq!(finding.message(), message);
    }

    #[test]
    fn visible_items_within_the_limit_give_no_finding(
        (file, limit) in within_limit(files_of(prop_oneof![
            select(Piece::API_ITEMS),
            select(Piece::OTHER_ITEMS),
        ]))
    ) {
        let limits = Limits::new(Limits::DEFAULT.code_lines(), limit);

        let report = check_one(&file.text, limits);

        prop_assert!(report.findings().is_empty(), "{report:?}");
    }

    #[test]
    fn visible_items_over_the_limit_give_one_file_api_finding(
        (file, limit) in over_limit(files_of(prop_oneof![
            select(Piece::API_ITEMS),
            select(Piece::OTHER_ITEMS),
        ]))
    ) {
        let limits = Limits::new(Limits::DEFAULT.code_lines(), limit);

        let report = check_one(&file.text, limits);

        let [finding] = report.findings() else {
            return Err(TestCaseError::fail(format!("{report:?}")));
        };
        let message =
            format!("{} visible items, the limit is {limit}", file.counted);
        prop_assert_eq!(finding.rule(), Rule::FileApi);
        prop_assert_eq!(finding.line().get(), 1);
        prop_assert_eq!(finding.message(), message);
    }
}
