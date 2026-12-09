//! The theme search field's states: focus turns its edge the accent with no ring and no fill
//! change, as every field's does (house rules, Input focus), and a mouse sees the field answer
//! its hover.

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
    let focus = rule(".theme-search:focus");
    assert!(
        focus.contains("border-color: var(--accent-primary);"),
        "{focus}"
    );
    assert!(focus.contains("outline: none;"), "no ring: {focus}");
    assert!(!focus.contains("background"), "no fill change: {focus}");
}

#[test]
fn the_search_answers_a_hover() {
    let hover = rule("    .theme-search:not(:focus):hover");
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
fn the_search_is_a_theme_rows_size() {
    let field = rule(".theme-search");
    for want in [
        "padding: var(--space-2) var(--space-4);",
        "font-size: 0.85rem;",
        "border-radius: var(--chip-radius);",
    ] {
        assert!(field.contains(want), "{want} as a row has it: {field}");
    }
    let wrap = rule(".theme-search-bar .input-clear-wrap");
    assert!(
        wrap.contains("margin-bottom: 0;"),
        "the bar's padding is the gap under it: {wrap}"
    );
}
