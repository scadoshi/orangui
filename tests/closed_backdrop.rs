//! A shut sheet's backdrop is hidden, so a touch on the page goes by the `touch-action` of what is
//! under the finger. It hides once its dim is out, and an opening one is there from the first
//! frame.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{body, rules};

const COMPONENTS: &str = include_str!("../assets/components.css");

#[test]
fn a_shut_backdrop_is_hidden_once_its_dim_is_out() {
    let shut = body(COMPONENTS, ".sheet-backdrop");
    assert!(shut.contains("visibility: hidden;"), "{shut}");
    assert!(shut.contains("background 180ms ease-in"), "{shut}");
    assert!(
        shut.contains("visibility 0s linear 180ms;"),
        "it waits out the 180ms dim: {shut}"
    );
}

#[test]
fn an_opening_backdrop_shows_at_once() {
    let shown = body(COMPONENTS, ".sheet-backdrop.show");
    assert!(shown.contains("visibility: inherit;"), "{shown}");
    let (_, eased) = shown.split_once("transition:").unwrap_or_default();
    assert!(!eased.is_empty(), "{shown}");
    assert!(
        !eased.contains("visibility"),
        "no wait on the way in: {shown}"
    );
}

#[test]
fn no_other_rule_shows_a_shut_backdrop_or_cuts_its_wait() {
    let others = rules(COMPONENTS)
        .into_iter()
        .filter(|(selectors, _)| {
            selectors.split(',').any(|selector| {
                selector
                    .split_whitespace()
                    .last()
                    .is_some_and(|last| last.starts_with(".sheet-backdrop"))
            }) && selectors != ".sheet-backdrop"
                && selectors != ".sheet-backdrop.show"
        })
        .collect::<Vec<_>>();
    assert!(!others.is_empty(), "the dims' own rules are read");
    for (selectors, declared) in others {
        assert!(!declared.contains("visibility"), "{selectors}: {declared}");
        assert!(!declared.contains("transition"), "{selectors}: {declared}");
    }
}
