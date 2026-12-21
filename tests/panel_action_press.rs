//! A panel's action button shows it is held: pressed, it takes the gray's press step a button
//! takes, outside the hover gate so a touch screen shows it too, and the darker brightness every
//! pressed control takes still reaches it. A disabled one answers no press.

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The declarations of the first rule whose selector list is exactly `selector`, or `""`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let open = format!("\n{selector} {{");
    let body = css.split_once(open.as_str()).map_or("", |(_, rest)| rest);
    body.split_once('}').map_or("", |(rule, _)| rule)
}

/// The kit's press fill for a gray button.
const PRESS_FILL: &str =
    "background-color: color-mix(in srgb, var(--text-primary) var(--gray-press), transparent);";

const PRESS: &str = ".panel-action:not(:disabled, [aria-disabled=\"true\"]):active";

#[test]
fn a_panel_action_takes_a_button_s_press_fill() {
    let press = rule(COMPONENTS, PRESS);
    assert!(press.contains(PRESS_FILL), "panel-action press: {press:?}");
    let button = rule(
        COMPONENTS,
        ":is(.btn, .btn-xs, .btn-action, .chip, .stepper-btn):not(:disabled, \
         [aria-disabled=\"true\"], .disabled, .selected, .active, .btn-danger, \
         .btn-action-danger):active",
    );
    assert!(button.contains(PRESS_FILL), "button press: {button:?}");
}

#[test]
fn the_press_follows_the_hover_outside_the_hover_gate() {
    let hover = COMPONENTS
        .find("    .panel-action:hover {")
        .unwrap_or(usize::MAX);
    let press = COMPONENTS.find(&format!("\n{PRESS} {{")).unwrap_or(0);
    assert!(
        hover < press,
        "the press rule follows the hover it outranks"
    );
    let before = COMPONENTS.get(..press).unwrap_or("");
    let gate_start = before.rfind("@media (hover: hover)").unwrap_or(0);
    let since_gate = before.get(gate_start..).unwrap_or("");
    let depth = since_gate
        .matches('{')
        .count()
        .saturating_sub(since_gate.matches('}').count());
    assert!(
        gate_start > 0 && depth == 0,
        "the press rule sits outside @media (hover: hover)"
    );
}

#[test]
fn a_pressed_panel_action_also_darkens() {
    let (head, body) = COMPONENTS
        .split_once(":where(:not(:disabled, [aria-disabled=\"true\"])):active {")
        .unwrap_or_default();
    let selector = head.rsplit_once('\n').map_or(head, |(_, line)| line);
    assert!(
        selector.contains(".panel-action,"),
        "the shared pressed brightness names .panel-action: {selector}"
    );
    assert!(
        body.split_once('}')
            .is_some_and(|(rule, _)| rule.contains("brightness(var(--control-press-brightness))")),
        "and darkens it"
    );
}
