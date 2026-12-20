//! A preference row shows it is held: pressed, it takes the gray's press step, as a menu item
//! does, outside the hover gate so a touch screen shows it too. The row in use and a disabled row
//! answer the press as they answer hover, not at all.

const COMPONENTS: &str = include_str!("../assets/components.css");
const MORE_MENU: &str = include_str!("../assets/more_menu.css");

/// The declarations of the first rule whose selector list is exactly `selector`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let open = format!("\n{selector} {{");
    let body = css.split_once(open.as_str()).map_or("", |(_, rest)| rest);
    body.split_once('}').map_or("", |(rule, _)| rule)
}

/// The kit's press fill for a flat row, the one a menu item takes.
const PRESS_FILL: &str =
    "background-color: color-mix(in srgb, var(--text-primary) var(--gray-press), transparent);";

#[test]
fn a_pref_row_and_a_theme_row_take_the_menu_item_s_press_fill() {
    let press = rule(
        COMPONENTS,
        ".pref-row:not(:disabled, .selected):active,\n.pref-row:has(.theme-swatches, \
         .theme-thumb):not(:disabled, .selected):active",
    );
    assert!(press.contains(PRESS_FILL), "pref-row press: {press:?}");
    let menu = rule(MORE_MENU, ".more-menu-item:not(:disabled):active");
    assert!(menu.contains(PRESS_FILL), "menu item press: {menu:?}");
}

#[test]
fn the_press_comes_after_the_theme_row_s_hover_and_outside_the_hover_gate() {
    let hover = COMPONENTS
        .find(".pref-row:has(.theme-swatches, .theme-thumb):not(.selected):hover {")
        .unwrap_or(usize::MAX);
    let press = COMPONENTS
        .find(".pref-row:has(.theme-swatches, .theme-thumb):not(:disabled, .selected):active {")
        .unwrap_or(0);
    assert!(
        hover < press,
        "the press rule follows the hover it must outrank while held"
    );
    let before = COMPONENTS.get(..press).unwrap_or("");
    let opened = before.matches("@media (hover: hover)").count();
    let gate_start = before.rfind("@media (hover: hover)").unwrap_or(0);
    let since_gate = before.get(gate_start..).unwrap_or("");
    let depth = since_gate
        .matches('{')
        .count()
        .saturating_sub(since_gate.matches('}').count());
    assert!(
        opened > 0 && depth == 0,
        "the press rule sits outside @media (hover: hover)"
    );
}
