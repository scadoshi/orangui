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
        "width: max-content;",
        "min-width: min(24rem, 100% - var(--space-7));",
        "border: none;",
        "background: var(--bg-raised);",
        "box-shadow: var(--shadow-md);",
        "text-align: left;",
    ] {
        assert!(dialog.contains(want), "{want} in {dialog}");
    }
    assert!(!orangui::DIALOG_CSS.contains("alert-dialog-close"), "no ×");
    let text = rule(".alert-dialog-title,\n.alert-dialog-description");
    assert!(
        text.contains("contain: inline-size;"),
        "the action row sets the width, not the text: {text}"
    );
}

#[test]
fn a_confirm_s_text_buttons_split_the_row_evenly_and_an_icon_keeps_its_square() {
    assert!(rule(".alert-dialog-actions").contains("display: flex;"));
    let button = rule(".alert-dialog-actions > *");
    assert!(button.contains("flex: 1 1 0;"), "{button}");
    assert!(
        !button.contains("min-width: 0"),
        "a button never shrinks under its one-line label: {button}"
    );
    let icon = rule(".alert-dialog-actions > .alert-dialog-icon");
    assert!(
        icon.contains("flex: 0 0 auto;") && icon.contains("aspect-ratio: 1;"),
        "{icon}"
    );
}

/// The rule every action button shares.
fn buttons() -> &'static str {
    rule(
        ".alert-dialog-cancel,\n.alert-dialog-action,\n.alert-dialog-action-neutral,\n.alert-dialog-action-danger",
    )
}

#[test]
fn every_action_is_a_filled_squircle_that_grows_with_a_wrapping_label() {
    let buttons = buttons();
    assert!(
        buttons.contains(
            "background-color: color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent);"
        ) && buttons.contains("border: none;"),
        "{buttons}"
    );
    assert!(buttons.contains("min-height: 2.75rem;"), "{buttons}");
    assert!(
        !buttons.contains("\n    height:"),
        "a fixed height clips a second line"
    );
}

#[test]
fn the_confirm_fills_with_the_accent_and_its_ink() {
    let confirm = rule(".alert-dialog-action");
    assert!(
        confirm.contains("--fill: var(--accent-primary);"),
        "{confirm}"
    );
    assert!(
        confirm.contains("--on-fill: var(--on-accent-primary"),
        "{confirm}"
    );
    assert!(
        confirm.contains("background-color: var(--fill);")
            && confirm.contains("color: var(--on-fill);"),
        "{confirm}"
    );
}

#[test]
fn a_destructive_confirm_is_the_error_ink_on_an_error_tint_that_deepens() {
    let danger = rule(".alert-dialog-action-danger");
    assert!(
        danger.contains(
            "background-color: color-mix(in srgb, var(--color-error) 16%, var(--bg-primary));"
        ),
        "{danger}"
    );
    assert!(
        danger.contains("color: var(--ink-color-error, var(--color-error));"),
        "{danger}"
    );
    assert!(
        !danger.contains("--on-color-error") && !danger.contains("var(--fill)"),
        "no solid red: {danger}"
    );
    let hover = orangui::DIALOG_CSS
        .split_once(".alert-dialog-actions > .alert-dialog-action-danger:not(:disabled):hover {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(
        hover.contains("var(--color-error) 24%, var(--bg-primary)"),
        "{hover}"
    );
    let press = rule(".alert-dialog-actions > .alert-dialog-action-danger:not(:disabled):active");
    assert!(
        press.contains("var(--color-error) 30%, var(--bg-primary)"),
        "{press}"
    );
    let bold = rule(".alert-dialog-action,\n.alert-dialog-action-danger");
    assert!(bold.contains("font-weight: 700;"), "{bold}");
}

#[test]
fn a_disabled_action_never_answers_hover_or_press_and_an_enabled_one_does_both() {
    let css = orangui::DIALOG_CSS;
    for line in css
        .lines()
        .filter(|l| l.contains(":hover") || l.contains(":active"))
    {
        if line.contains("alert-dialog-") {
            assert!(line.contains(":not(:disabled"), "{line}");
        }
    }
    for state in [":hover", ":active"] {
        for class in [
            ".alert-dialog-cancel",
            ".alert-dialog-action:",
            ".alert-dialog-action-danger:",
        ] {
            assert!(
                css.lines().any(|l| l.contains(state) && l.contains(class)),
                "{class} has {state}"
            );
        }
    }
}

#[test]
fn a_colored_fill_moves_away_from_its_ink_only_where_the_browser_can_say_so() {
    let css = orangui::DIALOG_CSS;
    let (_, gated) = css
        .split_once("@supports (color: rgb(from red calc(255 - r) g b)) {")
        .unwrap();
    assert!(
        gated.contains(
            "--away: rgb(from var(--on-fill) calc(255 - r) calc(255 - g) calc(255 - b));"
        )
    );
    assert_eq!(css.matches("var(--away)").count(), 2, "hover and press");
    let before = css.split_once("@supports (color: rgb(from").unwrap().0;
    assert!(!before.contains("var(--away)"));
}

#[test]
fn a_hint_footer_keeps_its_own_hover_because_the_confirm_s_states_stay_in_its_row() {
    for line in orangui::DIALOG_CSS
        .lines()
        .filter(|l| l.contains(":hover") || l.contains(":active"))
        .filter(|l| l.contains(".alert-dialog-action") || l.contains(".alert-dialog-cancel"))
    {
        assert!(
            line.trim_start().starts_with(".alert-dialog-actions > "),
            "{line}"
        );
    }
}

#[test]
fn the_escape_button_never_shows() {
    assert!(rule(".alert-dialog-escape").contains("display: none;"));
}

#[test]
fn a_dialog_s_paragraphs_sit_a_small_gap_apart_over_a_host_margin_reset() {
    assert!(rule(".alert-dialog-description > p").contains("margin: 0;"));
    assert!(rule(".alert-dialog-description > p + p").contains("margin-top: var(--space-2);"));
}
