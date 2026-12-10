//! The foundation's shared rules: a skeleton ghost keeps its control's own color, and a modal's
//! backdrop dims toward the page and blurs it.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

const COMPONENTS: &str = include_str!("../assets/components.css");
const DIALOG: &str = include_str!("../assets/dialog.css");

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

#[test]
fn a_ghost_box_keeps_its_own_fill_and_border() {
    let ghost = rule(COMPONENTS, ".ghost-box");
    for own in ["background", "border"] {
        assert!(
            !ghost.contains(own),
            "the control's own {own} stays: {ghost}"
        );
    }
    assert!(ghost.contains("color: transparent;"), "{ghost}");
    assert!(
        rule(COMPONENTS, ":where(.ghost-box)").contains("background-color:"),
        "an unfilled control still shows its shape"
    );
    assert!(rule(COMPONENTS, ".ghost-box > *").contains("visibility: hidden;"));
}

#[test]
fn a_modal_s_backdrop_dims_toward_the_page_and_blurs_it() {
    for body in [
        rule(COMPONENTS, ".sheet-backdrop.show"),
        rule(DIALOG, ".alert-dialog-overlay"),
    ] {
        assert!(body.contains("background: var(--bg-overlay);"), "{body}");
        assert!(body.contains("    backdrop-filter: blur(6px);"), "{body}");
        assert!(
            body.contains("-webkit-backdrop-filter: blur(6px);"),
            "{body}"
        );
    }
}

#[test]
fn one_variable_sizes_the_dock_buttons_and_the_toasts_clear_them_by_it() {
    let button = rule(COMPONENTS, ":where(.action-dock-btn)");
    for side in ["width", "height"] {
        assert!(
            button.contains(&format!("{side}: var(--dock-button-size, var(--button-h));")),
            "{button}"
        );
    }
    assert!(
        include_str!("../assets/toast.css").contains(
            "--toast-dock-clear: calc(var(--dock-button-size, var(--button-h)) + var(--space-2));"
        )
    );
}

#[test]
fn a_sheet_header_s_question_mark_is_filled_like_every_other_and_lights_with_its_hint() {
    let body = |head: &str| {
        orangui::COMPONENTS_CSS
            .split_once(head)
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(body, _)| body)
    };
    let corner = ".bottom-sheet .sheet-header > .page-header-corner";
    let base = body(&format!("{corner} {{"));
    assert!(base.contains("opacity: 1;"), "{base}");
    // The fill steps aside for .hint-lit, so the ? lights while its hint is open.
    assert!(!base.contains("background"), "{base}");
    for (state, fill) in [("", "var(--gray-rest)"), (":hover", "var(--gray-hover)")] {
        let rule = body(&format!("{corner}:not(.hint-lit){state} {{"));
        assert!(
            rule.contains(&format!(
                "background: color-mix(in srgb, var(--text-primary) {fill}, transparent);"
            )),
            "{state}: {rule}"
        );
    }
}

#[test]
fn a_ghost_box_hides_its_letters_whatever_color_a_host_gives_it() {
    let rule = orangui::COMPONENTS_CSS
        .split_once("\n.ghost-box {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(
        rule.contains("-webkit-text-fill-color: transparent;"),
        "{rule}"
    );
}

#[test]
fn chips_buttons_and_a_form_s_main_button_stand_at_three_heights() {
    let root = rule(COMPONENTS, ":root");
    for token in [
        "--chip-h: 1.625rem;",
        "--button-h: 2.25rem;",
        "--button-main-h: 2.875rem;",
    ] {
        assert!(root.contains(token), "{token} in {root}");
    }
    for (controls, height) in [
        (
            ":where(.chip, .chip-unselected, .tag, .stat-chip, .status-tag, .stepper-btn, .password-toggle-btn)",
            "--chip-h",
        ),
        (":where(.btn-xs, .btn-action)", "--button-h"),
        (":where(.btn)", "--button-main-h"),
    ] {
        let soft = rule(COMPONENTS, controls);
        assert!(
            soft.contains(&format!("--control-h: var({height});")),
            "{controls}: {soft}"
        );
    }
    let stands = rule(
        COMPONENTS,
        ":is(.chip, .chip-unselected, .tag, .stat-chip, .status-tag, .stepper-btn, .password-toggle-btn, .btn, .btn-xs, .btn-action)",
    );
    for want in [
        "box-sizing: border-box;",
        "min-height: var(--control-h);",
        "align-content: center;",
    ] {
        assert!(stands.contains(want), "{want} in {stands}");
    }
    // The height is the one above, so no control's own rule pads it up or down.
    for selector in [
        ".chip-unselected",
        ".chip",
        ":where(.tag)",
        ":where(.stat-chip)",
        ".status-tag",
        ".stepper-btn",
        ".password-toggle-btn",
        ".btn",
        ".btn-xs",
        ".btn-action",
    ] {
        let own = rule(COMPONENTS, selector);
        assert!(own.contains("    padding: 0 var(--space-"), "{selector}: {own}");
        assert!(!own.contains("height"), "{selector}: {own}");
    }
    let icon = rule(COMPONENTS, ".btn-icon");
    for side in ["width", "height"] {
        assert!(
            icon.contains(&format!("{side}: var(--button-h);")),
            "a square icon button is a button tall: {icon}"
        );
    }
}
