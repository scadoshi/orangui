//! House rules, One header and No bottom sheets: a drawer is one fill from its header to its foot,
//! a side drawer's page fill included, and its plain × shows no ring when a pointer or a touch
//! opened it, while a keyboard's focus still rings it.

const CSS: &str = orangui::COMPONENTS_CSS;

/// The body of the rule that opens with exactly `selector`.
fn rule(selector: &str) -> &'static str {
    let head = format!("\n{selector} {{\n");
    CSS.split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn the_header_and_action_bar_take_the_drawer_s_own_fill() {
    let bars = rule(".bottom-sheet > .sheet-header,\n.bottom-sheet > .action-bar");
    assert!(
        bars.contains("background-color: inherit;"),
        "the sheet's own fill, the page color on a side drawer: {bars}"
    );
    assert!(
        !bars.contains("--bg-"),
        "no band of a fill of their own: {bars}"
    );
    let side = rule(".sheet-form-side > .bottom-sheet");
    assert!(
        side.contains("background: var(--bg-primary);"),
        "every drawer sits on the page color: {side}"
    );
    assert!(
        side.contains("--sheet-fill: var(--bg-primary);"),
        "a sticky bar inside covers the scroll in the same fill: {side}"
    );
    assert!(
        rule(".theme-search-bar")
            .contains("background-color: var(--sheet-fill, var(--bg-primary));")
    );
}

#[test]
fn focus_the_kit_moves_after_a_pointer_wears_no_ring() {
    let quiet = rule("[data-orangui-quiet]:focus-visible");
    assert!(
        quiet.contains("outline: none !important;"),
        "outranks every control's ring and the browser's: {quiet}"
    );
    // The × has no ring of its own beyond the browser's keyboard ring, so a keyboard still sees one.
    for gone in [".sheet-close:focus {", ".sheet-close:focus-visible {"] {
        assert!(!CSS.contains(gone), "{gone}");
    }
}
