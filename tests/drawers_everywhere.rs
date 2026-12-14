//! House rules, No bottom sheets and Motion: every sheet is a drawer at every width, inset along the right edge (or the left, where the host sets its side) and pulled toward it, from its body as well as its handle, with its main action at its bottom, inside it; sheets and their dim open over 240ms on the chip curve and close in 180ms.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{body, rules};

const COMPONENTS: &str = include_str!("../assets/components.css");
const BOTTOM_SHEET: &str = include_str!("../src/bottom_sheet.rs");

#[test]
fn every_sheet_floats_inset_on_the_right_at_every_width() {
    let sheet = body(COMPONENTS, ".bottom-sheet");
    for want in [
        "top: calc(env(safe-area-inset-top, 0px) + var(--space-3));",
        "bottom: calc(env(safe-area-inset-bottom, 0px) + var(--space-3));",
        "right: calc(env(safe-area-inset-right, 0px) + var(--space-3));",
        "border: 0;",
        "border-radius: var(--panel-radius);",
        "transform: translateX(calc(100% + var(--space-4)));",
        "box-shadow: var(--shadow-md);",
    ] {
        assert!(sheet.contains(want), "{want} in {sheet}");
    }
    assert!(!sheet.contains("left:"), "{sheet}");
    assert!(
        body(COMPONENTS, ":where(.bottom-sheet)")
            .contains("width: min(25rem, calc(100vw - 2 * var(--space-4) - var(--space-3)));"),
        "a sliver of page stays beside a phone's sheet"
    );
    assert!(body(COMPONENTS, ".bottom-sheet.show").contains("transform: none;"));
    // Outside any media query: no width turns a sheet back into a bottom sheet or a modal.
    let (before, _) = COMPONENTS
        .split_once("\n.bottom-sheet {")
        .unwrap_or_default();
    assert_eq!(before.matches('{').count(), before.matches('}').count());
    for gone in [
        "translateY(100%)",
        "modal-enter",
        "sheet-handle-down",
        ".sheet-dragging {",
    ] {
        assert!(!COMPONENTS.contains(gone), "{gone} is gone");
    }
}

#[test]
fn sheets_and_their_dim_open_in_240ms_and_close_in_180ms() {
    let sheet = body(COMPONENTS, ".bottom-sheet");
    assert!(
        sheet.contains("transition: transform 180ms ease-in, visibility 0s linear 180ms;"),
        "{sheet}"
    );
    let shown = body(COMPONENTS, ".bottom-sheet.show");
    assert!(
        shown.contains("transition: transform 240ms cubic-bezier(0.2, 0.8, 0.3, 1);"),
        "{shown}"
    );
    assert!(body(COMPONENTS, ".sheet-backdrop").contains("background 180ms ease-in"));
    assert!(
        body(COMPONENTS, ".sheet-backdrop.show")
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
        BOTTOM_SHEET.contains("onpointerdown: move |evt| drag.arm(&evt),"),
        "the body arms the pull"
    );
    let content = body(
        COMPONENTS,
        ".bottom-sheet.sheet-pulls-side > .sheet-content",
    );
    assert!(content.contains("touch-action: pan-y;"), "{content}");
}

#[test]
fn a_drawer_s_actions_sit_at_its_bottom_inside_it_at_every_width() {
    // The action bar follows the growing content in the drawer's column, so it ends the drawer.
    let content = body(COMPONENTS, ".sheet-content");
    assert!(content.contains("flex: 1;"), "{content}");
    assert!(BOTTOM_SHEET.contains("ActionBar { {f} }"));
    let bar = body(COMPONENTS, ".action-bar");
    assert!(
        !bar.contains("position: fixed") && !bar.contains("position: absolute"),
        "{bar}"
    );
    // Inside the drawer's padding at the sides and foot, over the keyboard, with no rule above it
    // and no strip under it; a long label wraps inside it.
    let row = body(COMPONENTS, ".bottom-sheet > .action-bar");
    assert!(row.contains("border-top: none;"), "{row}");
    assert!(
        row.contains(
            "padding: 0 var(--panel-pad) calc(var(--panel-pad) + var(--keyboard-inset, 0px));"
        ),
        "{row}"
    );
    let actions = body(COMPONENTS, ".bottom-sheet > .action-bar > *");
    for want in [
        "margin-bottom: 0;",
        "max-width: 100%;",
        "white-space: normal;",
    ] {
        assert!(actions.contains(want), "{want} in {actions}");
    }
}

#[test]
fn a_drawer_lifts_by_its_shadow_with_no_outline_12px_in() {
    let sheet = body(COMPONENTS, ".bottom-sheet");
    assert!(
        sheet.contains("border: 0;") && sheet.contains("box-shadow: var(--shadow-md);"),
        "{sheet}"
    );
    assert!(
        body(COMPONENTS, ":where(.sheet-form-side)")
            .contains("--sheet-side-inset: var(--space-3);")
    );
    let task = body(
        COMPONENTS,
        ".sheet-form-drawer > .sheet-backdrop:not(.sheet-dim-phone, .sheet-dim-never) + .bottom-sheet",
    );
    for want in [
        "--sheet-edge: var(--space-3);",
        "top: calc(env(safe-area-inset-top, 0px) + var(--space-3));",
    ] {
        assert!(
            task.contains(want),
            "a dimmed drawer runs over the bar, 12px in: {task}"
        );
    }
    // The wide drawer's own rule reads the edge for its bottom and side.
    let wide = rules(COMPONENTS)
        .into_iter()
        .filter(|(head, _)| head == ".sheet-form-drawer > .bottom-sheet")
        .nth(1)
        .map_or_else(String::new, |(_, decls)| decls);
    for want in [
        "bottom: calc(env(safe-area-inset-bottom, 0px) + var(--sheet-edge, 1rem) + var(--sheet-drawer-floor, 0px));",
        "right: calc(env(safe-area-inset-right, 0px) + var(--sheet-edge, 1rem));",
    ] {
        assert!(wide.contains(want), "{want} in {wide}");
    }
    let left = body(COMPONENTS, ".sheet-form-side > .bottom-sheet.drawer-left");
    for want in [
        "left: calc(env(safe-area-inset-left, 0px) + var(--sheet-side-inset));",
        "right: auto;",
        "transform: translateX(calc(-100% - var(--sheet-side-inset)));",
    ] {
        assert!(
            left.contains(want),
            "a menu drawer can sit on the left: {want} in {left}"
        );
    }
    // A sheet's dock sits inside the drawer's padding with squares a button tall.
    let dock = body(COMPONENTS, ".bottom-sheet .sheet-dock");
    for want in [
        "--dock-button-size: var(--button-h);",
        "margin-right: 0;",
        "right: 1rem;",
    ] {
        assert!(dock.contains(want), "{want} in {dock}");
    }
}
