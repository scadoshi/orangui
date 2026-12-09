//! A drawer floats on its shadow alone, the page-color form drawer as much as the raised menu drawer, and its action row sits inside the drawer's padding at the sides and foot, with no rule above it and no strip under it. A confirm dialog floats with no outline too (`tests/dialog_sheet.rs`).

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The declarations of the first rule whose whole selector is `selector`, not one selector in a
/// list, at the start of a line.
fn rule<'css>(sheet: &'css str, selector: &str) -> &'css str {
    let head = format!("\n{selector} {{");
    let (at, _) = sheet
        .match_indices(head.as_str())
        .find(|(at, _)| !sheet.get(..*at).is_some_and(|before| before.ends_with(',')))
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let rest = sheet.get(at..).unwrap_or_default();
    let (_, rest) = rest.split_once('{').unwrap_or_default();
    let (body, _) = rest
        .split_once('}')
        .unwrap_or_else(|| panic!("no end for {selector}"));
    body
}

#[test]
fn a_drawer_lifts_by_its_shadow_with_no_outline() {
    let sheet = rule(COMPONENTS, ".bottom-sheet");
    assert!(sheet.contains("border: 0;"), "{sheet}");
    assert!(sheet.contains("box-shadow: var(--shadow-md);"), "{sheet}");
    assert!(
        !sheet.contains("border: 1px"),
        "no outline on the page-color drawer: {sheet}"
    );
}

#[test]
fn the_action_row_sits_inside_the_drawer_s_padding_with_no_rule() {
    let row = rule(COMPONENTS, ".bottom-sheet > .action-bar");
    assert!(row.contains("border-top: none;"), "{row}");
    assert!(
        row.contains("padding: 0 var(--panel-pad) var(--panel-pad);"),
        "the drawer's side padding at each side and its padding at the foot: {row}"
    );
    let children = rule(COMPONENTS, ".bottom-sheet > .action-bar > *");
    assert!(
        children.contains("margin-bottom: 0;"),
        "a full-width button's own margin leaves no strip under the row: {children}"
    );
}
