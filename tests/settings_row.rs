//! A settings row keeps its label and value on one line whenever both fit, and wraps the value
//! whole onto a right-aligned second line only when they do not (house rules, settings lists). A
//! group that still needs two lines splits them evenly rather than leaving one chip alone.

const APP: &str = include_str!("../assets/app.css");

/// The declarations of the first rule whose selector is exactly `selector`.
fn rule(selector: &str) -> &'static str {
    let open = format!("\n{selector} {{");
    let body = APP.split_once(open.as_str()).map_or("", |(_, rest)| rest);
    body.split_once('}').map_or("", |(rule, _)| rule)
}

#[test]
fn the_row_wraps_its_value_whole_and_only_when_it_must() {
    let row = rule(".settings-row");
    assert!(row.contains("flex-wrap: wrap;"), "{row}");
    let label = rule(".settings-row-label");
    assert!(
        label.contains("min-width: 0;"),
        "a long label shrinks to the row: {label}"
    );
    assert!(label.contains("overflow-wrap: anywhere;"), "{label}");
    assert!(!label.contains("flex-shrink: 0"), "{label}");
    let value = rule(".settings-row-value");
    assert!(
        value.contains("margin-left: auto;"),
        "a wrapped value sits on the right edge: {value}"
    );
}
