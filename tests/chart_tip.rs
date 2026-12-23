//! A chart's hover label stays inside its chart whatever its text, so it never makes the chart
//! scroll. It hangs centered over its point, and its shift back is held between the chart's two
//! ends, measured in the box `ChartTip` lays over the chart; a label can't be wider than that box.

#![expect(
    clippy::string_slice,
    reason = "a test: a missing rule or render fails it"
)]

use dioxus::prelude::*;
use orangui::ChartTip;

const CSS: &str = include_str!("../assets/components.css");

/// The body of the kit's rule for exactly `selector`.
fn rule(selector: &str) -> &'static str {
    let start = CSS.find(&format!("\n{selector} {{")).unwrap();
    let body = &CSS[start..];
    &body[..body.find("\n}").unwrap()]
}

#[test]
fn the_label_stops_at_either_end_of_its_chart() {
    let html = dioxus_ssr::render_element(rsx! {
        ChartTip { text: "64 clients", left: 78.0, top: 20.0, class: "tag tag-p1" }
    });
    assert_eq!(
        html,
        "<span class=\"chart-tip-room\"><span class=\"chart-tip tag tag-p1\" \
         style=\"--tip-at: 78; top: 20%;\">64 clients</span></span>"
    );
    let room = rule(".chart-tip-room");
    for line in [
        "position: absolute;",
        "inset: 0;",
        "container-type: inline-size;",
    ] {
        assert!(room.contains(line), "{line} is missing: {room}");
    }
    let tip = rule(".chart-tip");
    assert!(
        tip.contains("\n    left: calc(var(--tip-at) * 1%);"),
        "{tip}"
    );
    assert!(
        tip.contains(
            "translate(clamp(var(--tip-at) * -1cqw, -50%, (100 - var(--tip-at)) * 1cqw - 100%), "
        ),
        "{tip}"
    );
}

#[test]
fn a_label_wider_than_the_chart_wraps() {
    let rule = rule(".chart-tip");
    assert!(rule.contains("\n    width: max-content;"), "{rule}");
    assert!(rule.contains("\n    max-width: 100%;"), "{rule}");
    assert!(!rule.contains("nowrap"), "{rule}");
}

#[test]
fn the_label_glides_with_both_halves_of_its_place() {
    let rule = rule(".chart-tip");
    let (_, eased) = rule.split_once("transition:").unwrap();
    for half in ["left 0.12s ease-out", "transform 0.12s ease-out"] {
        assert!(eased.contains(half), "{half} is missing: {eased}");
    }
}
