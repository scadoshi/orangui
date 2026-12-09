//! The alert dialog's rules live in their own sheet, so a site can draw the kit's dialogs without
//! the app shell, while an app keeps them through `APP_CSS`.

/// The app shell's own sheet, without the dialog.
const APP_SHEET: &str = include_str!("../assets/app.css");

#[test]
fn the_dialog_has_a_sheet_of_its_own() {
    for rule in [
        ".alert-dialog-overlay",
        ".alert-dialog {",
        ".alert-dialog-actions",
        "@keyframes alert-dialog-in",
    ] {
        assert!(orangui::DIALOG_CSS.contains(rule), "{rule}");
    }
    assert!(
        !APP_SHEET.contains(".alert-dialog"),
        "the dialog's rules have one home"
    );
}

#[test]
fn an_app_still_gets_the_dialog_from_app_css() {
    assert!(orangui::APP_CSS.contains(APP_SHEET));
    assert!(orangui::APP_CSS.contains(orangui::DIALOG_CSS));
}

/// The body of the last rule in the dialog sheet whose selector line is exactly `selector`, so a
/// selector that also closes a grouped list above finds its own rule.
fn rule(selector: &str) -> &'static str {
    let head = format!("\n{selector} {{\n");
    orangui::DIALOG_CSS
        .rsplit_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn a_confirm_floats_small_and_left_aligned_with_no_outline() {
    let dialog = rule(".alert-dialog");
    for want in [
        "max-width: 24rem;",
        "border: none;",
        "background: var(--bg-raised);",
        "box-shadow: var(--shadow-md);",
        "text-align: left;",
    ] {
        assert!(dialog.contains(want), "{want} in {dialog}");
    }
    assert!(!orangui::DIALOG_CSS.contains("alert-dialog-close"), "no ×");
}

#[test]
fn a_confirm_s_buttons_split_the_row_evenly_and_only_danger_is_red() {
    let row = rule(".alert-dialog-actions");
    assert!(row.contains("grid-auto-columns: minmax(0, 1fr);"), "{row}");
    let buttons = rule(".alert-dialog-cancel,\n.alert-dialog-action,\n.alert-dialog-action-danger");
    assert!(
        buttons.contains(
            "background-color: color-mix(in srgb, var(--text-primary) 12%, transparent);"
        ) && buttons.contains("border: none;"),
        "each a filled neutral squircle: {buttons}"
    );
    assert!(
        rule(".alert-dialog-action-danger").contains("background-color: var(--color-error);"),
        "a destructive confirm fills red"
    );
}
