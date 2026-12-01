//! Whatever opens over the page, a dialog or a sheet shown as a modal or a side drawer, takes the
//! strong border, `--border-primary`, as toasts and banners do. Their inner rules
//! stay soft.

const COMPONENTS: &str = include_str!("../assets/components.css");
const DIALOG: &str = include_str!("../assets/dialog.css");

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
fn a_dialog_takes_the_strong_border() {
    assert!(
        rule(DIALOG, "\n.alert-dialog").contains("border: 1px solid var(--border-primary);"),
        "the dialog's edge"
    );
    assert!(
        rule(DIALOG, "\n.alert-dialog-rule").contains("var(--border-secondary)"),
        "its inner rule stays soft"
    );
}

#[test]
fn a_modal_or_drawer_sheet_takes_the_strong_border() {
    // Both sit in the wide-screen media query, four spaces in.
    for selector in [
        "\n    .sheet-form-modal > .bottom-sheet",
        "\n    .sheet-form-drawer > .bottom-sheet",
    ] {
        assert!(
            rule(COMPONENTS, selector).contains("border: 1px solid var(--border-primary);"),
            "{}'s edge",
            selector.trim()
        );
    }
}
