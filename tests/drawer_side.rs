//! A drawer floats along the edge its host sets, right or left, and the host may change it while the drawer shows, so a details drawer never covers the card it describes: the sheet's class, its handle and its pull all follow the side, and a change while open slides the sheet in from its new edge.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use orangui::{BottomSheet, Pull};

/// Mounts `app`, lets its effects run, and renders it, inside a runtime for the timers a sheet
/// starts.
fn render(app: fn() -> Element) -> String {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let _entered = runtime.enter();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..8 {
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

fn right() -> Element {
    let open = use_signal(|| true);
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, "details" }
    }
}

fn left() -> Element {
    let open = use_signal(|| true);
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, side: Pull::Left, "details" }
    }
}

fn left_shut() -> Element {
    let open = use_signal(|| false);
    rsx! {
        BottomSheet { open, title: "Card".to_string(), closable: true, side: Pull::Left, "details" }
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

#[test]
fn a_drawer_on_the_right_carries_no_side_class_and_its_handle_on_its_left() {
    let html = render(right);
    assert!(
        html.contains(r#"class="bottom-sheet show sheet-pulls sheet-pulls-side""#),
        "{html}"
    );
    assert!(html.contains("sheet-handle sheet-handle-right"), "{html}");
    assert!(
        !html.contains("drawer-left") && !html.contains("drawer-swap"),
        "{html}"
    );
}

#[test]
fn a_drawer_on_the_left_carries_drawer_left_and_its_handle_on_its_right() {
    let html = render(left);
    assert!(
        html.contains(r#"class="bottom-sheet drawer-left show sheet-pulls sheet-pulls-side""#),
        "{html}"
    );
    assert!(html.contains("sheet-handle sheet-handle-left"), "{html}");
    assert!(
        !html.contains("drawer-swap"),
        "opened on the left, nothing swapped: {html}"
    );
}

#[test]
fn a_shut_drawer_on_the_left_waits_off_the_left_edge() {
    let html = render(left_shut);
    assert!(
        html.contains(r#"class="bottom-sheet drawer-left"#),
        "{html}"
    );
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
fn each_side_has_its_class_and_pull() {
    assert_eq!(Pull::Right.side_class(), "");
    assert_eq!(Pull::Left.side_class(), " drawer-left");
    assert_eq!(Pull::Right.class(), " sheet-dragging-right");
    assert_eq!(Pull::Left.class(), " sheet-dragging-left");
}

#[test]
fn the_body_arms_and_the_handle_starts_the_pull_toward_the_sheet_s_own_side() {
    let sheet = include_str!("../src/bottom_sheet.rs");
    assert!(sheet.contains("use_sheet_drag_toward(open.into(), dismiss, side).toward(side)"));
    assert!(sheet.contains("SheetHandle { toward: side, drag }"));
    assert!(sheet.contains("onpointerdown: move |evt| drag.arm(&evt),"));
}

#[test]
fn a_swap_slides_in_from_each_new_edge_and_holds_still_under_reduced_motion() {
    let css = orangui::COMPONENTS_CSS;
    for want in [
        "\n.bottom-sheet.show.drawer-swap {\n    animation: drawer-swap-right 240ms cubic-bezier(0.2, 0.8, 0.3, 1);",
        "\n.bottom-sheet.drawer-left.show.drawer-swap {\n    animation-name: drawer-swap-left;",
        "@keyframes drawer-swap-right {\n    from {\n        transform: translateX(calc(100% + var(--space-4)));",
        "@keyframes drawer-swap-left {\n    from {\n        transform: translateX(calc(-100% - var(--space-4)));",
        "    .bottom-sheet.show.drawer-swap,\n    .bottom-sheet.drawer-left.show.drawer-swap {\n        animation: none;",
    ] {
        assert!(css.contains(want), "{want}");
    }
}
