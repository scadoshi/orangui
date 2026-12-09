//! House rules: read-only chips are filled (line 11), every button is filled with no outline
//! (line 40), Show/Hide is a small filled button (line 69), a field's focus changes only its
//! border (line 68), the menu's icon squares rest at 6% (line 15), a full-bleed line sets the
//! header and the footer apart, a popout has no outline and wraps its text, and a settings row
//! wraps its value whole.

const COMPONENTS: &str = include_str!("../assets/components.css");
const APP: &str = include_str!("../assets/app.css");

/// The body of the first rule in `css` whose selector list is exactly `selector`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let head = format!("\n{selector} {{\n");
    css.split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

fn holds(body: &str, declaration: &str) -> bool {
    body.lines().any(|line| line.trim() == declaration)
}

#[test]
fn a_read_only_chip_is_a_tint_with_no_outline() {
    let tone = rule(COMPONENTS, ".tag,\n.stat-chip");
    assert!(holds(tone, "border: 1px solid transparent;"), "{tone}");
    assert!(!COMPONENTS.contains("--tone-edge"), "no tone outline left");
    for status in [".status-done", ".status-doing"] {
        let body = rule(COMPONENTS, status);
        assert!(!body.contains("border-color"), "{status}: {body}");
        assert!(body.contains("background-color"), "{status} is filled");
    }
}

#[test]
fn show_hide_and_a_panel_action_are_filled_gray_buttons() {
    for selector in [".password-toggle-btn", ".panel-action"] {
        let body = rule(COMPONENTS, selector);
        assert!(
            holds(
                body,
                "background-color: color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent);"
            ),
            "{selector}: {body}"
        );
        assert!(
            holds(body, "color: var(--text-primary);"),
            "{selector}: {body}"
        );
        assert!(
            !body.contains("var(--border-primary)"),
            "{selector} has no outline: {body}"
        );
    }
}

#[test]
fn a_focused_field_changes_only_its_border() {
    let focus = rule(APP, ".input:focus");
    assert!(
        holds(focus, "border-color: var(--accent-primary);"),
        "{focus}"
    );
    assert!(!focus.contains("background"), "no fill change: {focus}");
}

#[test]
fn the_menu_s_icon_squares_rest_at_6_percent() {
    let square = rule(COMPONENTS, ":where(.menu-square)");
    assert!(
        holds(
            square,
            "background: color-mix(in srgb, var(--text-primary) 6%, transparent);"
        ),
        "{square}"
    );
}

const SITE: &str = include_str!("../assets/site.css");

/// House rules, Header separation picked: the header sits on the page color with a full-bleed line
/// under it, and the same line runs above the footer.
#[test]
fn the_header_and_footer_are_set_apart_by_a_full_bleed_line() {
    for (css, selector, side) in [
        (COMPONENTS, ".nav-wrapper", "border-bottom"),
        (SITE, ".site-footer", "border-top"),
    ] {
        let body = rule(css, selector);
        assert!(
            body.contains(&format!("{side}: 1px solid var(--border-primary);")),
            "{selector}: {body}"
        );
        assert!(
            body.contains("background-color: var(--bg-primary);"),
            "on the page color, no fill of its own: {body}"
        );
        assert!(!body.contains("max-width"), "edge to edge: {body}");
    }
}

/// House rules, Popouts have no outline: a menu floats on the raised surface (lines 63 and 76) and
/// the float shadow alone.
#[test]
fn a_popout_has_no_outline() {
    let menu = rule(COMPONENTS, ".nav-dropdown-content");
    assert!(menu.contains("border: none;"), "{menu}");
    assert!(menu.contains("background: var(--bg-raised);"), "{menu}");
    assert!(menu.contains("box-shadow: var(--shadow-md);"), "{menu}");
    let item = rule(
        COMPONENTS,
        ".nav-dropdown-item,\na.nav-dropdown-item:visited",
    );
    for want in ["overflow-wrap: anywhere;", "box-sizing: border-box;"] {
        assert!(
            holds(item, want),
            "a long item wraps inside the menu: {item}"
        );
    }
    let hint = rule(APP, ".hint-line");
    assert!(holds(hint, "overflow-wrap: anywhere;"), "{hint}");
    let folded = rule(
        NAV_FOLD,
        ".nav-panel .nav-links .nav-dropdown-item,\n.nav-panel .nav-links a.nav-dropdown-item:visited",
    );
    assert!(
        holds(folded, "border: none;"),
        "a folded menu's rows are filled: {folded}"
    );
    assert!(
        holds(
            folded,
            "background-color: color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent);"
        ),
        "{folded}"
    );
}

const NAV_FOLD: &str = include_str!("../assets/nav_fold.css");

/// House rules, settings lists: a row keeps its label and value on one line whenever both fit, and
/// wraps the value whole onto a right-aligned second line only when they do not. A label too long
/// for the row wraps inside it.
#[test]
fn a_settings_row_wraps_its_value_whole_and_only_when_it_must() {
    let row = rule(APP, ".settings-row");
    assert!(holds(row, "flex-wrap: wrap;"), "{row}");
    let label = rule(APP, ".settings-row-label");
    assert!(holds(label, "min-width: 0;"), "{label}");
    assert!(holds(label, "overflow-wrap: anywhere;"), "{label}");
    assert!(
        !label.contains("opacity"),
        "in the text color (house rules 29): {label}"
    );
    let wide = rule(APP, "    .settings-row-label");
    assert!(
        holds(wide, "flex: 1 1 60%;") && holds(wide, "max-width: max-content;"),
        "on a wide screen a long label wraps beside its value: {wide}"
    );
    let value = rule(APP, ".settings-row-value");
    assert!(
        holds(value, "margin-left: auto;"),
        "a wrapped value sits on the right edge: {value}"
    );
}

#[test]
fn grouping_boxes_lose_their_frames() {
    for (css, selector) in [
        (COMPONENTS, ".panel-card"),
        (COMPONENTS, ".stats-strip .stat"),
        (COMPONENTS, ".release-card"),
        (APP, ".settings-list"),
        (SITE, ".gallery-nav"),
    ] {
        let body = rule(css, selector);
        assert!(!body.is_empty(), "a rule for {selector}");
        assert!(
            !body.lines().any(|line| {
                let line = line.trim();
                line.starts_with("border:")
                    && !line.contains("none")
                    && !line.contains("transparent")
                    || line.starts_with("border-top:")
                    || line.starts_with("border-bottom:")
            }),
            "{selector} draws no frame or rule: {body}"
        );
    }
    assert!(
        !COMPONENTS.contains(".release-card:hover"),
        "a release in a feed does not float"
    );
}

#[test]
fn a_release_s_notes_take_the_small_square_muted_bullet() {
    let bullet = rule(COMPONENTS, ".release-card-notes li::before");
    for want in [
        "content: \"\";",
        "width: 0.3rem;",
        "height: 0.3rem;",
        "background-color: var(--ink-text-muted, var(--text-muted));",
    ] {
        assert!(holds(bullet, want), "{want} in {bullet}");
    }
}

const DIALOG: &str = include_str!("../assets/dialog.css");

#[test]
fn a_hint_s_list_takes_the_small_square_muted_bullet() {
    assert!(holds(rule(APP, ".hint-bullets"), "list-style: none;"));
    let bullet = rule(APP, ".hint-bullets li::before");
    for want in [
        "width: 0.3rem;",
        "height: 0.3rem;",
        "background-color: var(--ink-text-muted, var(--text-muted));",
    ] {
        assert!(holds(bullet, want), "{want} in {bullet}");
    }
}

#[test]
fn a_dialog_grows_from_96_percent_in_240ms_and_leaves_in_180ms_with_its_dim() {
    let open = rule(DIALOG, ".alert-dialog[data-state=\"open\"]");
    assert!(
        holds(
            open,
            "animation: alert-dialog-grow 240ms cubic-bezier(0.2, 0.8, 0.3, 1) forwards;"
        ),
        "{open}"
    );
    let dim = rule(DIALOG, ".alert-dialog-overlay[data-state=\"open\"]");
    assert!(
        dim.contains("240ms cubic-bezier(0.2, 0.8, 0.3, 1)"),
        "the dim rides along: {dim}"
    );
    assert!(rule(DIALOG, ".alert-dialog[data-state=\"closed\"]").contains("180ms"));
    assert!(rule(DIALOG, ".alert-dialog-overlay[data-state=\"closed\"]").contains("180ms"));
    let grow = DIALOG
        .split_once("@keyframes alert-dialog-grow {")
        .map_or("", |(_, rest)| {
            rest.split_once("\n}").map_or("", |(body, _)| body)
        });
    assert!(grow.contains("scale: 0.96;"), "{grow}");
    assert!(
        !grow.contains("transform"),
        "the scale leaves the centering alone: {grow}"
    );
}
