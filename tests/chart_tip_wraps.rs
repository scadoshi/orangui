//! In a chart that scrolls sideways, a hover label wider than the part that shows wraps inside
//! it. The label's script measures that part and hands its width to the stylesheet. These read
//! the script and the rule.

#![expect(
    clippy::string_slice,
    reason = "a test: a missing rule or script fails it"
)]

const CSS: &str = include_str!("../assets/components.css");
const SOURCE: &str = include_str!("../src/chart_tip.rs");

#[test]
fn a_label_wider_than_the_part_that_shows_wraps() {
    let start = CSS.find("\n.chart-scroll .chart-tip {").unwrap();
    let rule = &CSS[start..];
    let rule = &rule[..rule.find("\n}").unwrap()];
    assert!(
        rule.contains("\n    max-width: min(100%, var(--tip-shows, 100%));"),
        "{rule}"
    );
}

#[test]
fn the_width_that_shows_is_set_before_the_label_is_measured() {
    let set =
        SOURCE.find("room.style.setProperty('--tip-shows', `${Math.max(0, until - from)}px`)");
    let measured = SOURCE.find("tip.getBoundingClientRect().width");
    assert!(set.is_some() && set < measured, "{set:?}, {measured:?}");
}
