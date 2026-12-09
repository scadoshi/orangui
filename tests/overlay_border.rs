//! Every sheet takes the strong border, `--border-primary`, but the raised menu drawer. A
//! confirm dialog floats with no outline (`tests/dialog_sheet.rs`).

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The declarations of the first rule written `selector {`, at any indent.
fn rule<'css>(sheet: &'css str, selector: &str) -> &'css str {
    let head = format!("{selector} {{");
    let (_, rest) = sheet
        .split_once(head.as_str())
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let (body, _) = rest
        .split_once('}')
        .unwrap_or_else(|| panic!("no end for {selector}"));
    body
}

#[test]
fn a_sheet_takes_the_strong_border() {
    assert!(
        rule(COMPONENTS, "\n.bottom-sheet").contains("border: 1px solid var(--border-primary);")
    );
}
