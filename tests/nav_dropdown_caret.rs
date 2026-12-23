//! A dropdown's caret points down while its menu is shut and turns up while it is open, over 200ms on the shared entrance curve, at once under reduced motion.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::body;

const COMPONENTS: &str = include_str!("../assets/components.css");

#[test]
fn the_caret_turns_up_with_its_open_menu() {
    let shut = body(COMPONENTS, ".nav-dropdown-caret-glyph");
    for part in [
        "display: inline-block;",
        "transform: rotate(0deg);",
        "transition: transform 0.2s var(--ease-enter);",
    ] {
        assert!(shut.contains(part), "the shut caret has {part}: {shut}");
    }
    let open = body(
        COMPONENTS,
        ".nav-dropdown-trigger[aria-expanded=\"true\"] .nav-dropdown-caret-glyph",
    );
    assert!(open.contains("transform: rotate(180deg);"), "{open}");
}

#[test]
fn the_caret_turns_at_once_under_reduced_motion() {
    assert!(
        COMPONENTS.contains(
            "@media (prefers-reduced-motion: reduce) {\n    .nav-dropdown-caret-glyph {\n        transition: none;"
        ),
        "the caret turns at once under reduced motion"
    );
}
