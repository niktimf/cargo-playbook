use assert2::assert;
use cargo_playbook_checks::{Rule, describe};
use strum::IntoEnumIterator;

#[test]
fn the_rule_list_names_every_rule_once_in_order() {
    let listed: Vec<Rule> = describe()
        .iter()
        .map(|description| description.rule())
        .collect();

    let rules: Vec<Rule> = Rule::iter().collect();
    assert!(listed == rules);
}
