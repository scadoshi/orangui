//! House rules, No bottom sheets and Motion: a drawer is a drawer at every width, inset along
//! the right edge and pulled right, from its body as well as its handle; sheets and their dim
//! open over 240ms on the chip curve and close in 180ms.

const COMPONENTS: &str = include_str!("../assets/components.css");
const BOTTOM_SHEET: &str = include_str!("../src/bottom_sheet.rs");

/// The body of the first rule in `css` whose head is exactly `head` (indent included).
fn rule<'css>(css: &'css str, head: &str) -> &'css str {
    css.split_once(head)
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

#[test]
fn a_drawer_below_the_wide_window_floats_inset_on_the_right() {
    let narrow = COMPONENTS
        .split_once("@media (max-width: 59.99rem) {\n    .sheet-form-drawer > .bottom-sheet {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    for want in [
        "left: auto;",
        "right: calc(env(safe-area-inset-right, 0px) + var(--space-4));",
        "transform: translateX(calc(100% + var(--space-4)));",
        "box-shadow: var(--shadow-md);",
    ] {
        assert!(narrow.contains(want), "{want} in {narrow}");
    }
}

#[test]
fn sheets_and_their_dim_open_in_240ms_and_close_in_180ms() {
    let sheet = rule(COMPONENTS, "\n.bottom-sheet {");
    assert!(
        sheet.contains("transition: transform 180ms ease-in, visibility 0s linear 180ms;"),
        "{sheet}"
    );
    let shown = rule(COMPONENTS, "\n.bottom-sheet.show {");
    assert!(
        shown.contains("transition: transform 240ms cubic-bezier(0.2, 0.8, 0.3, 1);"),
        "{shown}"
    );
    assert!(rule(COMPONENTS, "\n.sheet-backdrop {").contains("background 180ms ease-in"));
    assert!(
        rule(COMPONENTS, "\n.sheet-backdrop.show {")
            .contains("background 240ms cubic-bezier(0.2, 0.8, 0.3, 1)")
    );
    assert!(
        BOTTOM_SHEET.contains("const SLIDE_MS: u32 = 180;"),
        "the layer holds as long as the close"
    );
}

#[test]
fn a_sideways_drawer_s_body_arms_the_pull_and_leaves_vertical_moves_to_scroll() {
    assert!(
        BOTTOM_SHEET.contains("if sideways {\n                        drag.arm(&evt);"),
        "the body arms the pull"
    );
    let body = rule(
        COMPONENTS,
        "\n.bottom-sheet.sheet-pulls-side > .sheet-content {",
    );
    assert!(body.contains("touch-action: pan-y;"), "{body}");
}
