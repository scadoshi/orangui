//! A drawer floats along the edge its host sets, right or left, and the host may change it while the drawer shows, so a details drawer never covers the card it describes: the sheet's class and its handle follow the side, and a change while open slides the sheet in from its new edge.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: the shared helpers walk CSS text by byte offsets they find themselves"
)]

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use dioxus::prelude::*;
use orangui::{BottomSheet, Pull};
use support::render;

/// A sheet to render.
type App = fn() -> Element;

fn sheet(open: bool, side: Pull) -> Element {
    let open = use_signal(|| open);
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, side, "details" }
    }
}

/// Opens on the right, then the host moves it to the left while it shows.
fn moved_left() -> Element {
    let open = use_signal(|| true);
    let mut side = use_signal(|| Pull::Right);
    use_effect(move || side.set(Pull::Left));
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, side: side(), "details" }
    }
}

/// Opens on the right, moves to the left, closes, then opens again on the left.
fn moved_left_and_reopened() -> Element {
    let mut open = use_signal(|| true);
    let mut side = use_signal(|| Pull::Right);
    let mut step = use_signal(|| 0);
    use_effect(move || match step() {
        0 => {
            side.set(Pull::Left);
            step.set(1);
        }
        1 => {
            open.set(false);
            step.set(2);
        }
        2 => {
            open.set(true);
            step.set(3);
        }
        _ => {}
    });
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, side: side(), "details" }
    }
}

#[test]
fn each_side_carries_its_class_and_handle() {
    let cases: [(App, &str, &str); 3] = [
        (
            || sheet(true, Pull::Right),
            r#"class="bottom-sheet show sheet-pulls sheet-pulls-side""#,
            "sheet-handle sheet-handle-right",
        ),
        (
            || sheet(true, Pull::Left),
            r#"class="bottom-sheet drawer-left show sheet-pulls sheet-pulls-side""#,
            "sheet-handle sheet-handle-left",
        ),
        (
            || sheet(false, Pull::Left),
            r#"class="bottom-sheet drawer-left"#,
            "sheet-handle sheet-handle-left",
        ),
    ];
    for (app, class, handle) in cases {
        let html = render(app);
        assert!(html.contains(class), "{class} in {html}");
        assert!(html.contains(handle), "{handle} in {html}");
        assert!(!html.contains("drawer-swap"), "nothing swapped: {html}");
    }
}

#[test]
fn a_side_changed_while_open_follows_and_slides_in_from_the_new_edge() {
    let html = render(moved_left);
    assert!(
        html.contains(
            r#"class="bottom-sheet drawer-left show sheet-pulls sheet-pulls-side drawer-swap""#
        ),
        "{html}"
    );
    assert!(html.contains("sheet-handle sheet-handle-left"), "{html}");
}

#[test]
fn a_drawer_reopened_on_its_new_side_slides_in_plainly() {
    let html = render(moved_left_and_reopened);
    assert!(
        html.contains(r#"class="bottom-sheet drawer-left show sheet-pulls sheet-pulls-side""#),
        "{html}"
    );
    assert!(!html.contains("drawer-swap"), "{html}");
}

#[test]
fn a_swap_slides_in_from_each_new_edge_only_where_motion_is_welcome() {
    let css = orangui::COMPONENTS_CSS;
    let (_, motion) = css
        .split_once("@media (prefers-reduced-motion: no-preference) {\n    .bottom-sheet.show.drawer-swap {")
        .expect("the swap sits under no-preference");
    for want in [
        "animation: drawer-swap-right 240ms cubic-bezier(0.2, 0.8, 0.3, 1);",
        ".bottom-sheet.drawer-left.show.drawer-swap {\n        animation-name: drawer-swap-left;",
    ] {
        assert!(motion.contains(want), "{want}");
    }
    for want in [
        "@keyframes drawer-swap-right {\n    from {\n        transform: translateX(calc(100% + var(--space-4)));",
        "@keyframes drawer-swap-left {\n    from {\n        transform: translateX(calc(-100% - var(--space-4)));",
    ] {
        assert!(css.contains(want), "{want}");
    }
}
