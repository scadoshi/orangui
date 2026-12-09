//! A fold group's head is a heading sized to its toggle: the round fold caret, the title and a
//! muted count, on the page color with no fill until a mouse is over it. A list row is filled,
//! takes the accent tint under a mouse and grows only where motion is welcome, with no shadow.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use orangui::icons::CHEVRON_LEFT;
use orangui::{FoldCaret, GroupHeading, HeadingLevel};

const COMPONENTS: &str = include_str!("../assets/components.css");

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild(&mut NoOpMutations);
    dioxus_ssr::render(&dom)
}

fn open_group() -> Element {
    rsx! {
        GroupHeading {
            open: true,
            on_toggle: |()| {},
            count: "12".to_owned(),
            accessory: rsx! { span { class: "price", "$4" } },
            "Creatures"
        }
    }
}

fn shut_sub_group() -> Element {
    rsx! {
        GroupHeading { open: false, on_toggle: |()| {}, level: HeadingLevel::H3, "Lands" }
    }
}

fn lone_caret() -> Element {
    rsx! {
        FoldCaret { class: "big".to_owned() }
    }
}

/// `css` without its comments.
fn uncommented(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        let (before, after) = rest.split_at(start);
        out.push_str(before);
        let end = after
            .find("*/")
            .map_or(after.len(), |e| e.saturating_add(2));
        rest = after.split_at(end).1;
    }
    out.push_str(rest);
    out
}

/// The declarations of every rule in `css` whose selector list names `selector`, inside any
/// at-rule whose prelude contains `inside` (empty for any).
fn bodies(css: &str, selector: &str, inside: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Vec<String> = Vec::new();
    let mut text = String::new();
    for ch in uncommented(css).chars() {
        match ch {
            '{' => {
                open.push(text.split_whitespace().collect::<Vec<_>>().join(" "));
                text.clear();
            }
            '}' => {
                let prelude = open.pop().unwrap_or_default();
                let names = prelude == selector || prelude.split(',').any(|s| s.trim() == selector);
                let within = inside.is_empty() || open.iter().any(|p| p.contains(inside));
                if names && within {
                    found.push(text.split_whitespace().collect::<Vec<_>>().join(" "));
                }
                text.clear();
            }
            ';' if open.is_empty() => text.clear(),
            _ => text.push(ch),
        }
    }
    found
}

#[test]
fn the_caret_draws_the_back_chevron_hidden_from_readers() {
    let html = render(lone_caret);
    assert_eq!(
        html,
        format!(
            "<svg class=\"fold-caret big\" viewBox=\"0 0 24 24\" xmlns=\"http://www.w3.org/2000/svg\" aria-hidden=\"true\"><path d=\"{CHEVRON_LEFT}\"></path></svg>"
        )
    );
}

#[test]
fn the_caret_shares_the_fold_glyphs_rule() {
    let glyph = bodies(COMPONENTS, ".fold-caret", "");
    let shared = bodies(COMPONENTS, ".collapse-caret-glyph", "");
    assert!(
        glyph
            .iter()
            .any(|body| body.contains("stroke-linecap: round;")
                && body.contains("stroke-linejoin: round;")
                && body.contains("transform: rotate(180deg);")
                && shared.contains(body)),
        "{glyph:?}"
    );
    let open = bodies(COMPONENTS, "[aria-expanded=\"true\"] > .fold-caret", "");
    assert!(
        open.iter().any(|body| body.contains("rotate(270deg)")),
        "{open:?}"
    );
    let still = bodies(COMPONENTS, ".fold-caret", "prefers-reduced-motion: reduce");
    assert!(
        still.iter().any(|body| body.contains("transition: none")),
        "{still:?}"
    );
}

#[test]
fn an_open_group_is_an_h2_toggle_with_its_count_and_accessory() {
    let html = render(open_group);
    assert!(
        html.starts_with("<div class=\"group-head\"><h2 class=\"group-heading\"><span class=\"group-toggle\" role=\"button\" tabindex=\"0\" aria-expanded=\"true\"><svg class=\"fold-caret\""),
        "{html}"
    );
    assert!(
        html.contains("Creatures<span class=\"group-count\">12</span></span></h2>"),
        "{html}"
    );
    assert!(
        html.ends_with(
            "<div class=\"group-accessory\"><span class=\"price\">$4</span></div></div>"
        ),
        "{html}"
    );
}

#[test]
fn a_shut_sub_group_is_an_h3_with_no_count_or_accessory() {
    let html = render(shut_sub_group);
    assert!(html.contains("<h3 class=\"group-heading\">"), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("group-count"), "{html}");
    assert!(!html.contains("group-accessory"), "{html}");
}

#[test]
fn the_heading_has_no_fill_until_a_mouse_is_over_it() {
    for selector in [".group-head", ".group-heading", ".group-toggle"] {
        for body in bodies(COMPONENTS, selector, "") {
            assert!(
                !body.contains("background-color:") && !body.contains("box-shadow"),
                "{selector} is filled at rest: {body}"
            );
        }
    }
    let hover = bodies(COMPONENTS, ".group-toggle:hover", "(hover: hover)");
    assert!(
        hover.iter().any(|body| body.contains(
            "background-color: color-mix(in srgb, var(--text-primary) 6%, transparent);"
        )),
        "{hover:?}"
    );
    let count = bodies(COMPONENTS, ":where(.group-count)", "");
    assert!(
        count
            .iter()
            .any(|body| body.contains("color: var(--ink-text-muted, var(--text-muted));")),
        "{count:?}"
    );
}

#[test]
fn a_list_row_tints_under_a_mouse_and_grows_only_where_motion_is_welcome() {
    let row = ".list-row:not(.list-row-ghost, [aria-hidden=\"true\"]):hover";
    let rest = bodies(COMPONENTS, ".list-row", "");
    assert!(
        rest.iter()
            .any(|body| body.contains(
                "background-color: color-mix(in srgb, var(--text-primary) 6%, transparent);"
            ) && body.contains("transform 200ms cubic-bezier(0.2, 0.8, 0.3, 1)")),
        "{rest:?}"
    );
    let tint = bodies(COMPONENTS, row, "(hover: hover)");
    assert!(
        tint.iter().any(|body| body.contains(
            "background-color: color-mix(in srgb, var(--accent-primary) 8%, var(--bg-primary));"
        )),
        "{tint:?}"
    );
    let grow = bodies(COMPONENTS, row, "prefers-reduced-motion: no-preference");
    assert_eq!(grow, ["transform: scale(1.01);"]);
    for body in bodies(COMPONENTS, row, "") {
        assert!(!body.contains("box-shadow"), "{body}");
    }
    let still = bodies(COMPONENTS, ".list-row", "prefers-reduced-motion: reduce");
    assert!(
        still.iter().any(|body| body.contains("transition: none")),
        "{still:?}"
    );
}
