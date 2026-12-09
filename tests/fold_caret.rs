//! A fold's caret is the back caret's chevron in a 22px square with a 3px stroke on screen, round caps and joins, pointing right while shut and turned down while open.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::body;

const COMPONENTS: &str = include_str!("../assets/components.css");

#[test]
fn the_chevron_is_a_22px_square_stroked_round_turned_by_its_state() {
    let glyph = body(COMPONENTS, ".collapse-caret-glyph");
    for part in [
        "width: 1.375rem;",
        "height: 1.375rem;",
        "fill: none;",
        "stroke: currentColor;",
        "stroke-width: 3;",
        "stroke-linecap: round;",
        "stroke-linejoin: round;",
        "transform: rotate(180deg);",
    ] {
        assert!(glyph.contains(part), "the glyph has {part}: {glyph}");
    }
    let open = body(
        COMPONENTS,
        ".collapse-caret[aria-expanded=\"true\"] .collapse-caret-glyph",
    );
    assert!(open.contains("transform: rotate(270deg);"), "{open}");
    let path = body(COMPONENTS, ".collapse-caret-glyph path");
    assert!(
        path.contains("vector-effect: non-scaling-stroke;"),
        "the path keeps its stroke in screen pixels: {path}"
    );
    assert!(
        COMPONENTS.contains("@media (prefers-reduced-motion: reduce) {\n    .collapse-caret-glyph,\n    .collapse-body {\n        transition: none;"),
        "the caret turns at once under reduced motion"
    );
}
