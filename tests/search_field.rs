//! The kit's search field: one compact box at the nav squares' height (house rules, Search
//! fields); focus turns its edge the accent with no ring and no fill change, as every field's does
//! (house rules, Input focus), and a mouse sees the field answer its hover.

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The declarations of the first rule whose selector is exactly `selector`, or `""`.
fn rule(selector: &str) -> &'static str {
    let head = format!("{selector} {{");
    COMPONENTS
        .split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

#[test]
fn the_focused_search_turns_its_edge_the_accent() {
    let focus = rule(".search-input:focus");
    assert!(
        focus.contains("border-color: var(--accent-primary);"),
        "{focus}"
    );
    assert!(focus.contains("outline: none;"), "no ring: {focus}");
    assert!(!focus.contains("background"), "no fill change: {focus}");
}

#[test]
fn the_search_answers_a_hover() {
    let hover = rule("    .search-input:not(:focus):hover");
    assert!(
        hover.contains("border-color"),
        "the edge answers a hover: {hover}"
    );
}

#[test]
fn the_search_stays_in_view_as_the_themes_scroll() {
    let bar = rule(".theme-search-bar");
    assert!(bar.contains("position: sticky;"), "{bar}");
    assert!(
        bar.contains("top: calc(-1 * var(--panel-pad));"),
        "pinned at the sheet body's padding edge, past the content edge sticky uses: {bar}"
    );
    assert!(
        bar.contains("background-color: var(--sheet-fill, var(--bg-primary));"),
        "opaque in the sheet's own fill, so rows pass under it: {bar}"
    );
}

#[test]
fn the_search_is_the_compact_box_at_the_nav_squares_height() {
    let field = rule(":where(.search-input)");
    for want in [
        "height: var(--nav-square);",
        "border-radius: var(--chip-radius);",
    ] {
        assert!(field.contains(want), "{want}: {field}");
    }
    let clear = rule(".input-clear-wrap:has(> .search-field) > .input-clear-btn");
    assert!(
        clear.contains("--clear-size: var(--nav-square);"),
        "its clear is as wide as the box is tall: {clear}"
    );
    let wrap = rule(".input-clear-wrap:has(> .search-field)");
    assert!(
        wrap.contains("margin-bottom: 0;"),
        "no form spacing under it: {wrap}"
    );
}

#[test]
fn the_glass_follows_the_writing_direction() {
    let field = rule(".search-input");
    assert!(
        field.contains("padding-inline-start: var(--glass-room);"),
        "{field}"
    );
    let glass = rule(".search-field > .search-glass");
    assert!(glass.contains("position: absolute;"), "{glass}");
    assert!(glass.contains("inset-inline-start:"), "{glass}");
}
