//! Under `prefers-reduced-motion: reduce`, the kit's moving parts hold still: the action dock rides the keyboard without easing, a banner rises in and leaves without sliding or folding, a toast is simply there with no rise, a field's clear button shows without the field giving up its width over time, a chart tip jumps to its point, and a fold's caret turns at once. A banner's leave still runs, for 1ms, because the banner leaves the page when it ends.

#[path = "support/css.rs"]
mod css;

use css::bodies;

const COMPONENTS: &str = include_str!("../assets/components.css");
const TOAST: &str = include_str!("../assets/toast.css");

/// Whether a reduced-motion rule in `sheet` names `selector` and declares `declaration`.
fn stills(sheet: &str, selector: &str, declaration: &str) -> bool {
    bodies(sheet, selector, "prefers-reduced-motion: reduce")
        .iter()
        .any(|body| body.contains(declaration))
}

#[test]
fn the_dock_rides_the_keyboard_without_easing() {
    assert!(stills(COMPONENTS, ".action-dock", "transition: none;"));
}

#[test]
fn a_banner_rises_in_and_leaves_without_sliding_or_folding() {
    assert!(stills(COMPONENTS, ".banner", "animation: none;"));
    assert!(
        stills(
            COMPONENTS,
            ".banner.banner-leaving",
            "animation-duration: 1ms;"
        ),
        "the leave still ends, so the banner leaves the page"
    );
}

#[test]
fn a_toast_is_simply_there() {
    assert!(stills(
        TOAST,
        ".toast-container [role=\"alertdialog\"]",
        "animation: none;"
    ));
}

#[test]
fn a_clear_button_shows_without_the_field_giving_up_its_width_over_time() {
    assert!(stills(
        COMPONENTS,
        ".input-clear-btn",
        "transition: opacity 0.2s ease;"
    ));
}

#[test]
fn a_chart_tip_jumps_to_its_point() {
    assert!(stills(COMPONENTS, ".chart-tip", "transition: none;"));
}

#[test]
fn a_fold_caret_turns_at_once() {
    assert!(stills(COMPONENTS, ".fold-caret", "transition: none;"));
}

#[test]
fn a_group_heading_and_a_list_row_change_at_once() {
    assert!(stills(COMPONENTS, ".group-toggle", "transition: none;"));
    assert!(stills(COMPONENTS, ".list-row", "transition: none;"));
}
