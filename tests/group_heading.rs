//! A fold group's head is a heading sized to its toggle button: the fold caret, the title and a
//! muted count, on the page color with no fill until a mouse is over it. A list row is filled,
//! takes the accent tint under a mouse and grows only where motion is welcome, with no shadow.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use orangui::{GroupHeading, HeadingLevel};

#[path = "support/css.rs"]
mod css;

use css::bodies;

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
            trailing: rsx! { span { class: "price", "$4" } },
            "Creatures"
        }
    }
}

fn shut_sub_group() -> Element {
    rsx! {
        GroupHeading { open: false, on_toggle: |()| {}, level: HeadingLevel::H3, "Lands" }
    }
}

#[test]
fn an_open_group_is_an_h2_toggle_with_its_count_and_trailing() {
    let html = render(open_group);
    assert!(
        html.starts_with("<div class=\"group-head\"><h2 class=\"group-heading\"><button type=\"button\" class=\"group-toggle\" aria-expanded=\"true\"><svg class=\"fold-caret\""),
        "{html}"
    );
    assert!(
        html.contains("Creatures<span class=\"group-count\">12</span></button></h2>"),
        "{html}"
    );
    assert!(
        html.ends_with("<div class=\"group-trailing\"><span class=\"price\">$4</span></div></div>"),
        "{html}"
    );
}

#[test]
fn a_shut_sub_group_is_an_h3_with_no_count_or_trailing() {
    let html = render(shut_sub_group);
    assert!(html.contains("<h3 class=\"group-heading\">"), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("group-count"), "{html}");
    assert!(!html.contains("group-trailing"), "{html}");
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
        hover
            .iter()
            .any(|body| body.contains("background-color: var(--nav-faint);")),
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
    let row = ".list-row:where(:not(.list-row-ghost, [aria-hidden=\"true\"])):hover";
    let rest = bodies(COMPONENTS, ".list-row", "");
    assert!(
        rest.iter()
            .any(|body| body.contains("background-color: var(--nav-faint);")
                && body.contains("transform 200ms cubic-bezier(0.2, 0.8, 0.3, 1)")),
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
}
