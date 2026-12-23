//! The menu drawer floats along the right edge at every width, over the page's dim and
//! blur, with its rows separate and a small gap apart.

const CSS: &str = orangui::COMPONENTS_CSS;

/// The body of the rule that opens with exactly `selector`.
fn rule(selector: &str) -> &'static str {
    let head = format!("\n{selector} {{\n");
    CSS.split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn a_side_drawer_floats_inset_along_the_right_edge_at_every_width() {
    let sheet = rule(".sheet-form-side > .bottom-sheet");
    for line in [
        "left: auto;",
        "right: calc(env(safe-area-inset-right, 0px) + var(--sheet-side-inset));",
        "max-height: none;",
        "border: 0;",
        "transform: translateX(calc(100% + var(--sheet-side-inset)));",
        // Plain, as the bottom sheet's own fill and radius would beat soft ones. Every drawer
        // sits on the page color; its shadow and the dimmed page set it apart.
        "background: var(--bg-primary);",
        "box-shadow: var(--shadow-md);",
        "border-radius: var(--panel-radius);",
    ] {
        assert!(sheet.contains(line), "{line} in {sheet}");
    }
    // Outside any media query: a phone gets the drawer too.
    let (before, _) = CSS
        .split_once("\n.sheet-form-side > .bottom-sheet {")
        .unwrap();
    assert!(
        before.matches('{').count() == before.matches('}').count(),
        "the side drawer rule sits at the top level"
    );
}

#[test]
fn the_page_under_a_drawer_dims_and_blurs() {
    let backdrop = rule(".sheet-backdrop.show");
    assert!(
        backdrop.contains("background: var(--bg-overlay);"),
        "{backdrop}"
    );
    assert!(
        backdrop.contains("backdrop-filter: blur(6px);"),
        "{backdrop}"
    );
}

#[test]
fn menu_rows_sit_separate_a_small_gap_apart() {
    assert!(rule(":where(.menu-rows)").contains("gap: var(--space-2);"));
    let row = rule(
        ".menu-icons:not(:has(> .nav-trailing-row)),\n.menu-icons > .nav-trailing-row > .nav-trailing-group",
    );
    assert!(
        row.contains("grid-auto-columns: minmax(calc(var(--button-h) + var(--icon-gap-min)), calc(var(--button-h) + var(--icon-gap)));"),
        "the icon row is one icon gap apart, closing evenly to the least gap: {row}"
    );
    assert!(
        !rule(".menu-icons").contains("flex-wrap"),
        "the icon row never wraps"
    );
    assert!(
        CSS.contains("    .menu-square:not(.on):hover {"),
        "hover leaves a lit square lit"
    );
    assert!(rule(".menu-rows").contains("flex-direction: column;"));
    let row = rule(":where(.menu-row, .menu-rows > ul > li > a, .menu-rows > ul > li > button)");
    assert!(row.contains("height: 48px;"), "{row}");
    assert!(row.contains("border-radius: var(--chip-radius);"), "{row}");
    // The current row reads as the bar marks its link: accent text over a faint accent fill.
    let current = rule(
        ".menu-row.on,\n.menu-rows > ul > li > a[aria-current=\"page\"],\n.menu-rows > ul > li > button[aria-current=\"page\"]",
    );
    assert!(
        current.contains("background: color-mix(in srgb, var(--accent-primary) 12%, transparent);"),
        "{current}"
    );
    assert!(
        current.contains("color: var(--ink-accent-primary, var(--accent-primary));"),
        "{current}"
    );
    // The current icon square is lit in the accent.
    let square = rule(".menu-square.on");
    assert!(
        square.contains("background: var(--accent-primary);"),
        "{square}"
    );
    assert!(
        square.contains("color: var(--on-accent-primary);"),
        "{square}"
    );
}

#[test]
fn a_shown_side_drawer_has_no_transform_so_a_sheet_inside_it_is_fixed_to_the_window() {
    assert!(rule(".sheet-form-side > .bottom-sheet.show").contains("transform: none;"));
}

#[test]
fn a_menu_square_takes_a_44px_tap_and_rows_and_squares_ring_on_keyboard_focus() {
    let square = rule(".menu-square::before");
    assert!(square.contains("position: absolute;"), "{square}");
    assert!(square.contains("inset: -4px;"), "{square}");
    assert!(rule(".menu-square").contains("position: relative;"));
    let ring = rule(
        ".menu-row:focus-visible,\n.menu-square:focus-visible,\n.menu-rows > ul > li > a:focus-visible,\n.menu-rows > ul > li > button:focus-visible",
    );
    assert!(
        ring.contains("outline: 2px solid var(--accent-primary);"),
        "{ring}"
    );
}

#[test]
fn the_menu_drawer_stops_at_the_window_and_its_rows_scroll_under_an_edge_fade() {
    let sheet = rule(".sheet-form-side > .bottom-sheet:has(.menu-drawer-body)");
    assert!(sheet.contains("bottom: auto;"), "{sheet}");
    assert!(
        sheet.contains("max-height: calc(100dvh - env(safe-area-inset-top, 0px) - env(safe-area-inset-bottom, 0px) - var(--sheet-side-inset-top) - var(--sheet-side-inset));"),
        "the drawer ends inside the window, its insets kept: {sheet}"
    );
    let rows = rule(".menu-rows");
    assert!(rows.contains("overflow-y: auto;"), "{rows}");
    assert!(rows.contains("min-height: 0;"), "{rows}");
    let fade = "\n.scroll-fade-y,\n.menu-rows,\n.bottom-sheet > .sheet-content,\n";
    assert!(CSS.contains(fade), "the rows take the edge fade's mask");
    assert!(
        CSS.contains(&fade.replace('\n', "\n    ")),
        "and its scroll timelines"
    );
    assert!(
        orangui::SCROLL_FADE_JS.contains(", .menu-rows, "),
        "and the script that stands in for them"
    );
}
