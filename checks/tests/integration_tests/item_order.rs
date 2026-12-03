use assert2::{assert, check};
use cargo_playbook_checks::{Finding, Limits, Rule};

use crate::check_one;

fn order_findings(text: &str) -> Vec<Finding> {
    check_one(text, Limits::DEFAULT).findings().to_vec()
}

#[test]
fn a_type_declared_below_its_first_use_is_reported() {
    let text = "pub struct Invoice;\n\nimpl Invoice {\n    \
                pub fn total(&self) -> Result<u64, TotalError> {\n        \
                Err(TotalError)\n    }\n}\n\npub struct TotalError;\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.line().get() == 9);
    check!(finding.rule() == Rule::ItemOrder);
    check!(
        finding.message()
            == "TotalError is declared below its first use at line 4"
    );
}

#[test]
fn an_impl_apart_from_its_type_is_reported() {
    let text = "pub struct Invoice;\n\npub struct Line;\n\nimpl Invoice {}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.line().get() == 5);
    check!(finding.rule() == Rule::ItemOrder);
    check!(
        finding.message()
            == "impl Invoice is not right after its type (line 1): line 3 \
                stands between"
    );
}

#[test]
fn an_impl_after_other_impls_of_its_type_follows_it() {
    let text = "struct Invoice;\n\
                impl std::fmt::Display for Invoice {\n    \
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        \
                f.write_str(\"invoice\")\n    }\n}\n\
                impl Invoice {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn types_that_use_each_other_may_come_in_either_order() {
    let text = "struct Tree {\n    root: Option<Box<Node>>,\n}\n\
                struct Node {\n    tree: Box<Tree>,\n}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_helper_below_its_caller_is_reported() {
    let text = "fn caller() {\n    helper();\n}\n\nfn helper() {}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 5);
}

#[test]
fn a_call_with_a_turbofish_is_a_use() {
    let text = "fn caller() {\n    helper::<u8>();\n}\n\nfn helper<T>() {}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 5);
    check!(
        finding.message() == "helper is declared below its first use at line 2"
    );
}

#[test]
fn a_helper_used_by_an_impl_may_stand_below_it() {
    let text = "struct Sum;\nimpl Sum {\n    fn total() -> u8 {\n        \
                helper()\n    }\n}\nfn helper() -> u8 {\n    1\n}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_method_call_or_a_field_named_like_a_helper_is_not_a_use() {
    let text = "struct Totals {\n    helper: u8,\n}\n\
                fn caller(totals: &Totals) -> u8 {\n    \
                let copy = Totals { helper: 1 };\n    \
                totals.helper() + copy.helper\n}\n\
                fn helper() {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_path_through_another_type_is_not_a_use() {
    let text = "enum Category {\n    First,\n}\n\
                fn pick() -> Category {\n    Category::Detail\n}\n\
                struct Detail;\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_call_through_another_type_or_module_is_not_a_use() {
    let text = "fn caller() {\n    Other::helper();\n}\n\nfn helper() {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_path_through_self_is_a_use() {
    let text = "fn make() -> self::Detail {\n    Detail\n}\n\nstruct Detail;\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 5);
    check!(
        finding.message() == "Detail is declared below its first use at line 1"
    );
}

#[test]
fn names_in_comments_and_strings_are_not_uses() {
    let text = "/// Calls helper.\nfn caller() -> &'static str {\n    \
                // helper\n    \"helper\"\n}\n\nfn helper() {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn the_item_order_marker_exempts_the_file() {
    let text = "fn caller() {\n    helper();\n}\n\
                // cargo-playbook(item-order): kept as written\nfn helper() {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn items_of_the_test_module_are_not_ordered() {
    let text = "fn helper() {}\n#[cfg(test)]\nmod tests {\n    \
                fn caller() {\n        late();\n    }\n    fn late() {}\n}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_test_module_at_the_start_of_a_file_leaves_the_items_below_checked() {
    let text = "#[cfg(test)]\nmod support;\n\n\
                fn caller() {\n    helper();\n}\n\nfn helper() {}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 8);
    check!(
        finding.message() == "helper is declared below its first use at line 5"
    );
}

#[test]
fn a_test_module_between_a_type_and_its_impl_stands_between_them() {
    let text =
        "struct Invoice;\n\n#[cfg(test)]\nmod tests {}\n\nimpl Invoice {}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 6);
    check!(
        finding.message()
            == "impl Invoice is not right after its type (line 1): line 4 \
                stands between"
    );
}

#[test]
fn a_test_impl_of_the_type_may_stand_between_it_and_its_impl() {
    let text = "struct Invoice;\n\n#[cfg(test)]\nimpl Default for Invoice {\n    \
                fn default() -> Self {\n        Self\n    }\n}\n\nimpl Invoice {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_use_declaration_is_not_a_use() {
    let text = "use self::{Detail as Alias};\n\nstruct Detail;\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_use_declaration_inside_a_function_is_a_use() {
    let text = "fn pick() {\n    use self::Detail::*;\n}\n\n\
                #[derive(Debug)]\nenum Detail {\n    First,\n}\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 6);
    check!(
        finding.message() == "Detail is declared below its first use at line 2"
    );
}

#[test]
fn an_impl_of_a_type_from_another_file_is_not_reported() {
    let text = "struct Line;\n\nimpl Invoice {}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn the_order_of_methods_inside_an_impl_is_not_checked() {
    let text = "struct Sum;\n\nimpl Sum {\n    fn first() -> u8 {\n        \
                Self::second()\n    }\n\n    fn second() -> u8 {\n        \
                1\n    }\n}\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_finding_points_at_the_name_below_doc_comments_and_attributes() {
    let text = "fn make() -> Detail {\n    Detail\n}\n\n/// A detail.\n\
                #[derive(Debug)]\nstruct Detail;\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 7);
}

#[test]
fn a_constant_may_use_a_type_declared_below_it() {
    let text =
        "pub const DEFAULT: Limit = Limit(5);\n\npub struct Limit(pub u8);\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_macro_definition_may_use_a_type_declared_below_it() {
    let text = "macro_rules! limit {\n    () => {\n        Limit(5)\n    };\n}\n\n\
                pub struct Limit(pub u8);\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_module_may_use_a_type_declared_below_it() {
    let text = "pub mod make {\n    use super::*;\n\n    \
                pub const fn five() -> Limit {\n        Limit(5)\n    }\n}\n\n\
                pub struct Limit(pub u8);\n";

    let findings = order_findings(text);

    assert!(findings.is_empty());
}

#[test]
fn a_macro_call_above_the_type_it_uses_is_reported() {
    let text = "macro_rules! make_fn {\n    ($name:ident, $ty:ty) => {\n        \
                pub fn $name() -> $ty {\n            todo!()\n        }\n    };\n}\n\n\
                make_fn!(five, Limit);\n\npub struct Limit(pub u8);\n";

    let findings = order_findings(text);

    assert!(let [finding] = findings.as_slice());
    check!(finding.rule() == Rule::ItemOrder);
    check!(finding.line().get() == 11);
}
