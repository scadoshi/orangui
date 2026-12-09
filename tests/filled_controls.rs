//! Chips and buttons are filled, never outlined, and draw their label in the ink made for their
//! fill: a chip at rest and a secondary button on the neutral gray in the text color, a selected
//! chip and the primary button on the accent in `--on-accent-primary`, a destructive button on
//! the error red in `--on-color-error`. `themes_ink.rs` holds each of those pairs at 4.5:1 in
//! every theme, so pinning the rules to them carries that check to the controls. A sheet's header
//! leads with its title and ends on a plain ×.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

const COMPONENTS: &str = include_str!("../assets/components.css");
const APP: &str = include_str!("../assets/app.css");

const GRAY: &str = "color-mix(in srgb, var(--text-primary) 12%, transparent)";

/// The body of the first rule whose selector line is exactly `selector`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let head = format!("\n{selector} {{\n");
    let start = css
        .find(&head)
        .unwrap_or_else(|| panic!("no rule {selector}"))
        + head.len();
    let end = start + css[start..].find("\n}").unwrap();
    &css[start..end]
}

/// The value `property` takes in `body`.
fn value<'css>(body: &'css str, property: &str) -> &'css str {
    body.lines()
        .find_map(|l| l.trim().strip_prefix(&format!("{property}:")))
        .map_or_else(
            || panic!("no {property} in {body}"),
            |v| v.trim().trim_end_matches(';'),
        )
}

#[test]
fn a_chip_is_gray_at_rest_and_the_accent_when_selected() {
    let chip = rule(COMPONENTS, ".chip");
    assert_eq!(value(chip, "background-color"), GRAY);
    assert_eq!(value(chip, "color"), "var(--text-primary)");
    assert_eq!(value(chip, "border"), "1px solid transparent");

    let selected = rule(COMPONENTS, ".chip.selected");
    assert_eq!(value(selected, "background-color"), "var(--accent-primary)");
    assert_eq!(
        value(selected, "color"),
        "var(--on-accent-primary, var(--bg-primary))"
    );
}

#[test]
fn each_button_draws_its_fill_and_the_ink_made_for_it() {
    for class in [".btn", ".btn-xs", ".btn-action"] {
        let body = rule(COMPONENTS, class);
        assert_eq!(value(body, "background-color"), "var(--fill)", "{class}");
        assert_eq!(value(body, "color"), "var(--on-fill)", "{class}");
        assert_eq!(value(body, "border"), "1px solid transparent", "{class}");
    }

    let primary = COMPONENTS
        .match_indices("\n.btn {\n")
        .map(|(at, _)| &COMPONENTS[at + 1..])
        .find_map(|rest| {
            rest.split("\n}")
                .next()
                .filter(|b| b.contains("    --fill:"))
        })
        .unwrap();
    assert_eq!(value(primary, "--fill"), "var(--accent-primary)");
    assert_eq!(
        value(primary, "--on-fill"),
        "var(--on-accent-primary, var(--bg-primary))"
    );

    let secondary = rule(COMPONENTS, ".btn-xs,\n.btn-action");
    assert_eq!(value(secondary, "--fill"), GRAY);
    assert_eq!(value(secondary, "--on-fill"), "var(--text-primary)");

    let danger = rule(COMPONENTS, ".btn-danger,\n.btn-action-danger");
    assert_eq!(value(danger, "--fill"), "var(--color-error)");
    assert_eq!(
        value(danger, "--on-fill"),
        "var(--on-color-error, var(--bg-primary))"
    );
}

#[test]
fn a_sheet_header_leads_with_a_bold_title_and_ends_on_a_plain_close() {
    let header = rule(COMPONENTS, ".sheet-header");
    assert_eq!(value(header, "justify-content"), "flex-start");

    let title = rule(COMPONENTS, ".sheet-title");
    assert_eq!(value(title, "font-weight"), "700");
    assert_eq!(value(title, "color"), "var(--text-primary)");

    let close = rule(COMPONENTS, ".sheet-close");
    assert_eq!(value(close, "margin"), "0 0 0 auto");
    assert_eq!(value(close, "order"), "1");
    assert_eq!(value(close, "background"), "none");
    assert_eq!(value(close, "border"), "none");
}

#[test]
fn a_label_sits_left_in_the_text_color_in_normal_case() {
    let label = rule(APP, ":where(.label)");
    assert_eq!(value(label, "text-align"), "left");
    assert_eq!(value(label, "color"), "var(--text-primary)");
    assert_eq!(value(label, "letter-spacing"), "0");
    assert_eq!(
        value(rule(APP, ":where(.label-hint)"), "justify-content"),
        "flex-start"
    );
}
