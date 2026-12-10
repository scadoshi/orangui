//! The foundation's shared rules: the iOS squircle mask lands on controls alone and leaves what
//! draws outside its box (a float shadow, a ring) unmasked, a skeleton ghost keeps its control's
//! own color, and a modal's backdrop dims toward the page and blurs it.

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

/// The iOS fallback block: its selector and its declarations.
fn mask() -> (&'static str, &'static str) {
    let start = COMPONENTS
        .find("@supports (-webkit-mask-box-image: none)")
        .unwrap();
    let block = &COMPONENTS[start..];
    let open = block.find("{\n    :is(").unwrap() + 6;
    let brace = block[open..].find(" {\n").unwrap() + open;
    let end = block[brace..].find("\n    }").unwrap() + brace;
    (&block[open..brace], &block[brace..end])
}

/// Whether an element with `class` matches the mask's class selectors, read the way the
/// browser reads `.chip`, `[class$="-chip"]` and `[class*="-chip "]`.
fn masked_class(class: &str) -> bool {
    let (selector, _) = mask();
    assert!(selector.contains(r#"[class$="-chip"]"#), "{selector}");
    assert!(selector.contains(r#"[class*="-chip "]"#), "{selector}");
    assert!(
        selector.contains(".chip-unselected, .chip-xs"),
        "{selector}"
    );
    assert!(
        !selector.contains(r#"[class*="-chip"]"#),
        "a bare contains also takes -chips rows: {selector}"
    );
    class
        .split_whitespace()
        .any(|c| ["chip", "chip-unselected", "chip-xs"].contains(&c))
        || class.ends_with("-chip")
        || class.contains("-chip ")
}

#[test]
fn the_ios_mask_takes_a_dialog_link_drawn_as_a_button() {
    let (selector, _) = mask();
    assert!(selector.contains("a.alert-dialog-cancel"), "{selector}");
}

#[test]
fn the_ios_mask_takes_chips_but_never_a_row_of_them() {
    for chip in [
        "chip",
        "stat-chip",
        "role-chip active",
        "chip chip-on",
        "chip-unselected",
        "chip-xs",
    ] {
        assert!(masked_class(chip), "{chip}");
    }
    for row in ["keyword-chips", "deck-row-chips", "web-screen-chips gap"] {
        assert!(!masked_class(row), "{row}");
    }
}

#[test]
fn the_ios_mask_leaves_out_whatever_draws_past_its_box() {
    let (selector, _) = mask();
    let (_, except) = selector.rsplit_once(":not(").unwrap();
    for left_out in [
        ".action-dock-btn",
        ".gallery-nav",
        ".round",
        ":focus-visible",
    ] {
        assert!(except.contains(left_out), "{left_out} in {selector}");
    }
}

#[test]
fn the_ios_mask_leaves_bordered_fields_alone() {
    let (selector, _) = mask();
    let words: Vec<&str> = selector
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .collect();
    for field in ["input", "select", "textarea"] {
        assert!(!words.contains(&field), "{field} in {selector}");
    }
}

#[test]
fn the_ios_mask_image_has_a_size_for_its_slices_to_cut() {
    let (_, body) = mask();
    assert!(
        body.contains("width='30' height='30' viewBox='0 0 30 30'"),
        "{body}"
    );
    assert!(
        body.contains(") 14 fill / var(--chip-radius) stretch"),
        "the middle slice shows: {body}"
    );
    assert!(
        body.contains("border-radius: 0;"),
        "the mask draws the corner: {body}"
    );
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
