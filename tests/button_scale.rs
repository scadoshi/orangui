//! No freehand button sizes: every button and chip stands at a step of the button scale
//! (`--control-sm`, `--control-md`, `--control-lg`), and the step brings its corner and side
//! padding. A rule whose subject is a button may set its height, min-height, padding or corner
//! only to `0`, `auto` or a scale token, and a scale token (`--control-h` and the names that stand
//! for a step) is only ever set to another scale token.
//!
//! A button is any class in the kit's shadow rule, the one list of everything that can be pressed.
//! A rule's subject is the last compound of its selector with `:not()`, `:where()` and `:has()`
//! taken out, so `.row .btn` and `:is(.chip, .tag)` are buttons and `.btn > .icon` is not. A
//! `::before` or `::after` is a hit area or a mark, not the button, and is left alone.

#[path = "support/button_scale.rs"]
mod button_scale;

use button_scale::{Allowed, buttons, help_misses, misses, rules};

/// Every sheet orangui ships.
const SHEETS: [(&str, &str); 8] = [
    ("app.css", include_str!("../assets/app.css")),
    ("components.css", include_str!("../assets/components.css")),
    ("dialog.css", include_str!("../assets/dialog.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("screen.css", include_str!("../assets/screen.css")),
    ("site.css", include_str!("../assets/site.css")),
    ("themes.css", include_str!("../assets/themes.css")),
    ("toast.css", include_str!("../assets/toast.css")),
];

const COMPONENTS: &str = include_str!("../assets/components.css");

/// Known exceptions: sheet, selector, property, and why. Each must still break the rule, so a
/// fixed one fails until it leaves this list.
const ALLOWED: [Allowed; 3] = [
    (
        "components.css",
        r#":is(.sheet-close, .hint-close, .input-clear-btn):is(button, [role="button"]):not(:empty)"#,
        "min-height",
        "a floor at the drawn ×'s own reach so a close never shrinks under its mark; its size comes from --control-h or --clear-size",
    ),
    (
        "components.css",
        ":where(.action-dock-reset)",
        "--control-h",
        "the × badge on a dock button's corner, drawn smaller than any control on purpose; its hit area is 44px",
    ),
    (
        "components.css",
        ":where(.hint-key)",
        "--control-h",
        "a key drawn inside a line of hint text, sized to that line; it depicts a button, it is not one",
    ),
];

#[test]
fn every_button_stands_on_the_scale() {
    let buttons = buttons(COMPONENTS);
    assert!(
        buttons.len() > 10,
        "the shadow rule lists the pressable classes: {buttons:?}"
    );
    button_scale::check(&misses(&SHEETS, &buttons), &ALLOWED);
}

#[test]
fn the_scale_is_three_steps_and_its_names_point_at_them() {
    let root = rules(COMPONENTS)
        .into_iter()
        .find(|(selector, body)| selector == ":root" && body.contains("--control-sm"))
        .map(|(_, body)| body)
        .expect("the scale is set at the root");
    for want in [
        "--control-sm: 1.625rem;",
        "--control-md: 2.25rem;",
        "--control-lg: 2.875rem;",
        "--chip-h: var(--control-sm);",
        "--button-h: var(--control-md);",
        "--button-main-h: var(--control-lg);",
        "--nav-square: var(--button-h);",
        "--clear-size: var(--control-md);",
    ] {
        assert!(root.contains(want), "the root sets {want}");
    }
}

#[test]
fn every_help_button_is_sm() {
    let mapping = rules(COMPONENTS)
        .into_iter()
        .find(|(selector, _)| selector == ":where(.info-button, .page-header-corner)")
        .map(|(_, body)| body)
        .expect("the ? takes its step in one rule");
    assert!(
        mapping.contains("--control-h: var(--control-sm);"),
        "a ? stands at the sm step: {mapping}"
    );
    let off: Vec<String> = help_misses(&SHEETS)
        .iter()
        .map(|(sheet, selector, property, value)| {
            format!("{sheet}: {selector} {{ {property}: {value} }}")
        })
        .collect();
    assert!(
        off.is_empty(),
        "every ? help button is sm (26px), a page title's and a drawer header's included:\n{}",
        off.join("\n")
    );
}

#[test]
fn the_check_catches_a_freehand_size() {
    button_scale::catches_planted_sizes();
}
