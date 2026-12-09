//! The theme search field's states: focus turns its edge the accent with no ring and no fill
//! change, as every field's does (house rules, Input focus), and a mouse sees the field answer
//! its hover. The drawer around it is one fill from header to foot, and focus the kit moves after
//! a pointer wears no ring, while a keyboard's rings its × and the clear whole.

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

#[test]
fn the_header_and_action_bar_take_the_drawer_s_own_fill() {
    let bars = rule(".bottom-sheet > .sheet-header,\n.bottom-sheet > .action-bar");
    assert!(
        bars.contains("background-color: inherit;"),
        "the sheet's fill, raised on a side drawer: {bars}"
    );
    assert!(
        !bars.contains("--bg-primary"),
        "no band of the page fill: {bars}"
    );
    let side = rule(".sheet-form-side > .bottom-sheet");
    assert!(side.contains("background: var(--bg-raised);"), "{side}");
    assert!(
        side.contains("--sheet-fill: var(--bg-raised);"),
        "a sticky bar inside covers the scroll in the same fill: {side}"
    );
}

#[test]
fn focus_the_kit_moves_after_a_pointer_wears_no_ring_or_fill() {
    let quiet = rule("[data-orangui-quiet]:focus-visible");
    assert!(
        quiet.contains("outline: none !important;"),
        "outranks every control's ring and the browser's: {quiet}"
    );
}

#[test]
fn a_keyboard_rings_the_close_and_the_clear_whole() {
    assert!(
        rule("\n:focus-visible").contains("outline: 2px solid var(--text-primary);"),
        "every control, the × and the clear among them, takes the kit's one keyboard ring"
    );
    assert!(
        rule(".sheet-close").contains("border-radius: var(--chip-radius);"),
        "the ring takes the house corner"
    );
    assert!(
        rule(".bottom-sheet .sheet-header").contains("z-index: 2;"),
        "the header paints over the sticky search bar (z-index 1), so the ring shows whole"
    );
    assert!(rule(".theme-search-bar").contains("z-index: 1;"));
}

/// One keyboard ring everywhere: no sheet draws a focus outline of its own but the kit's one rule,
/// and the quiet rule that hides it.
#[test]
fn no_focus_ring_but_the_kit_s_one() {
    for (name, css) in [
        ("components.css", COMPONENTS),
        ("app.css", include_str!("../assets/app.css")),
        ("dialog.css", include_str!("../assets/dialog.css")),
        ("site.css", include_str!("../assets/site.css")),
        ("nav_fold.css", include_str!("../assets/nav_fold.css")),
        ("screen.css", include_str!("../assets/screen.css")),
        ("toast.css", include_str!("../assets/toast.css")),
    ] {
        assert!(!css.contains("outline-color"), "{name} colors an outline");
        for (head, body) in css.split('}').filter_map(|rule| rule.rsplit_once('{')) {
            let outline = body
                .lines()
                .map(str::trim)
                .find(|l| l.starts_with("outline:"));
            let Some(outline) = outline else { continue };
            let head = head.rsplit("*/").next().unwrap_or_default().trim();
            assert!(
                !head.contains("focus-visible")
                    || head == ":focus-visible"
                        && outline == "outline: 2px solid var(--text-primary);"
                    || outline.starts_with("outline: none"),
                "{name}: {head} draws a focus ring of its own: {outline}"
            );
        }
    }
}
