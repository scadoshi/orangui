//! Shadow levels shared by every theme, none cast sideways. `md` is the one shadow of the kit:
//! everything that floats over the page (dock buttons, toasts, banners, menus, hints, sheets,
//! drawers, dialogs) casts it, in three layers: a tight contact shadow, a halo with no offset so
//! the chrome lifts on every side, and a deep drop below. `lg` names the same value for hosts that
//! use it. `sm`, smaller and fainter, stays for the hosts. `control` is what a button or a
//! tappable chip casts where it lies on the page: a lit top edge, a contact shadow and a short
//! drop, from one rule, and never on the same class drawn as a plain label. A light theme's are
//! fainter than a dark one's.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: slices the stylesheets after matches it found and steps past them"
)]

const THEMES: &str = include_str!("../assets/themes.css");
const COMPONENTS: &str = include_str!("../assets/components.css");
const TOAST: &str = include_str!("../assets/toast.css");
const DIALOG: &str = include_str!("../assets/dialog.css");
const APP: &str = include_str!("../assets/app.css");
const SITE: &str = include_str!("../assets/site.css");
const NAV_FOLD: &str = include_str!("../assets/nav_fold.css");

/// The selector of the block every dark theme, and the default, takes its derived tokens from.
const DARK_BLOCK: &str =
    ":root,\n[class*=\"theme-\"][class*=\"-dark\"],\n[class*=\"theme-\"][class*=\"-light\"] {";
/// The selector of the block a light theme overrides them in, after its comment (the dark block's
/// selector list ends on the same line).
const LIGHT_BLOCK: &str = "*/\n[class*=\"theme-\"][class*=\"-light\"] {\n    --bg-sink";

/// The body of the first rule in `sheet` whose selector line, indented or not, is `selector`.
fn rule(sheet: &'static str, selector: &str) -> &'static str {
    let open = format!("{selector} {{");
    let mut at = 0;
    for line in sheet.split_inclusive('\n') {
        if line.trim() == open {
            let rest = &sheet[at + line.len()..];
            return rest.split_once('}').map_or("", |(body, _)| body);
        }
        at += line.len();
    }
    ""
}

/// The body of the block whose text starts with `opening`, which includes its `{`.
fn block(opening: &str) -> &'static str {
    let brace = opening.find('{').map_or(0, |at| at + 1);
    THEMES
        .find(opening)
        .and_then(|at| THEMES[at + brace..].split_once('}'))
        .map_or("", |(body, _)| body)
}

/// The value `token` is set to in `body`.
fn token<'body>(body: &'body str, token: &str) -> &'body str {
    let name = format!("{token}:");
    body.split(';')
        .find_map(|declaration| declaration.trim().strip_prefix(name.as_str()))
        .map_or("", str::trim)
}

/// One layer of a shadow: its offsets, blur and spread in px, and its alpha.
#[derive(Debug)]
struct Layer {
    x: f64,
    y: f64,
    blur: f64,
    spread: f64,
    alpha: f64,
}

/// `value`'s layers, each written `0 2px 4px rgb(0 0 0 / 0.2)`, with an optional spread after
/// the blur.
fn layers(value: &str) -> Vec<Layer> {
    value
        .split("),")
        .map(|layer| {
            let (lengths, color) = layer.split_once("rgb(").unwrap_or_default();
            let px: Vec<f64> = lengths
                .split_whitespace()
                .map(|length| length.trim_end_matches("px").parse().unwrap_or(f64::NAN))
                .collect();
            let alpha = color.split_once('/').map_or(f64::NAN, |(_, a)| {
                a.trim_end_matches(')').trim().parse().unwrap_or(f64::NAN)
            });
            assert!(
                px.len() == 3 || px.len() == 4,
                "x, y, blur and maybe spread: {layer:?}"
            );
            Layer {
                x: px[0],
                y: px[1],
                blur: px[2],
                spread: px.get(3).copied().unwrap_or(0.0),
                alpha,
            }
        })
        .collect()
}

/// The two levels in `body`, `sm` then `md`.
fn scale(body: &str) -> [Vec<Layer>; 2] {
    ["--shadow-sm", "--shadow-md"].map(|name| {
        let value = token(body, name);
        assert!(!value.is_empty(), "{name} is set in {body:?}");
        layers(value)
    })
}

/// The largest of `pick` over `layers`.
fn most(layers: &[Layer], pick: fn(&Layer) -> f64) -> f64 {
    layers.iter().map(pick).fold(0.0, f64::max)
}

#[test]
fn every_theme_takes_one_shared_scale() {
    // Vantablack's page is #000, so md alone is set once more, to give it an edge.
    for (name, times) in [("--shadow-sm:", 2), ("--shadow-md:", 3)] {
        assert_eq!(
            THEMES.matches(name).count(),
            times,
            "{name} is set for dark themes and for light ones, and md once more for Vantablack's edge"
        );
    }
    assert_eq!(
        THEMES.matches("--shadow-lg:").count(),
        1,
        "lg is set once, as md"
    );
    assert_eq!(token(block(DARK_BLOCK), "--shadow-lg"), "var(--shadow-md)");
}

#[test]
fn the_float_shadow_is_a_contact_shadow_a_halo_and_a_deep_drop() {
    for (mode, body) in [("dark", block(DARK_BLOCK)), ("light", block(LIGHT_BLOCK))] {
        let [sm, md] = scale(body);
        let [contact, halo, drop] = md.as_slice() else {
            panic!("{mode}: three layers: {md:?}");
        };
        assert!(
            contact.y > 0.0 && contact.blur < halo.blur,
            "{mode}: tight and just below: {contact:?}"
        );
        assert!(
            halo.y == 0.0 && halo.spread == 0.0,
            "{mode}: lifts on every side: {halo:?}"
        );
        assert!(
            drop.y > contact.y && drop.blur > halo.blur && drop.spread < 0.0,
            "{mode}: deep below, pulled in at the sides: {drop:?}"
        );
        assert!(
            most(&md, |l| l.blur) > most(&sm, |l| l.blur),
            "{mode}: md is larger than sm: {md:?} against {sm:?}"
        );
        for layer in sm.iter().chain(&md) {
            assert_eq!(layer.x, 0.0, "{mode}: never cast sideways: {layer:?}");
        }
    }
}

#[test]
fn the_float_shadow_takes_the_house_values_exactly() {
    assert_eq!(
        token(block(DARK_BLOCK), "--shadow-md"),
        "0 1px 3px rgb(0 0 0 / 0.4), 0 0 18px rgb(0 0 0 / 0.42), 0 12px 30px -4px rgb(0 0 0 / 0.65)"
    );
    assert_eq!(
        token(block(LIGHT_BLOCK), "--shadow-md"),
        "0 1px 3px rgb(0 0 0 / 0.16), 0 0 18px rgb(0 0 0 / 0.12), 0 12px 30px -4px rgb(0 0 0 / 0.26)"
    );
}

#[test]
fn vantablack_adds_an_edge_to_the_float_shadow_and_changes_nothing_else() {
    let edge = block("[class*=\"theme-\"][class~=\"theme-vantablack-dark\"] {");
    assert_eq!(
        token(edge, "--shadow-md"),
        format!(
            "0 0 0 1px var(--border-muted), {}",
            token(block(DARK_BLOCK), "--shadow-md")
        )
    );
}

#[test]
fn a_light_theme_s_shadows_are_fainter_layer_for_layer() {
    let dark = scale(block(DARK_BLOCK));
    let light = scale(block(LIGHT_BLOCK));
    for (d, l) in dark.iter().flatten().zip(light.iter().flatten()) {
        assert!(l.alpha < d.alpha, "{l:?} against {d:?}");
    }
}

#[test]
fn each_floating_surface_casts_the_float_shadow() {
    let surfaces: [(&str, &'static str, &str); 7] = [
        ("components", COMPONENTS, ".action-dock-btn"),
        ("toast", TOAST, ".toast-container [role=\"alertdialog\"]"),
        ("components", COMPONENTS, ".banner"),
        ("components", COMPONENTS, ".nav-dropdown-content"),
        ("components", COMPONENTS, ".bottom-sheet"),
        (
            "components",
            COMPONENTS,
            ".nav-wrapper:has(.nav-panel-open)",
        ),
        ("dialog", DIALOG, ".alert-dialog"),
    ];
    for (file, sheet, selector) in surfaces {
        let body = rule(sheet, selector);
        assert!(
            body.contains("box-shadow: var(--shadow-md);"),
            "{file}: {selector} floats: {body:?}"
        );
    }
}

#[test]
fn nothing_on_the_page_casts_a_shadow() {
    for (name, sheet) in [
        ("components", COMPONENTS),
        ("dialog", DIALOG),
        ("app", APP),
        ("site", SITE),
        ("nav_fold", NAV_FOLD),
    ] {
        assert!(
            !sheet.contains("var(--shadow-sm)") && !sheet.contains("var(--shadow-lg)"),
            "{name}: only md, and only on what floats"
        );
    }
}

#[test]
fn a_dock_inside_a_sheet_casts_a_control_s_shadow_since_the_sheet_floats() {
    assert!(
        rule(COMPONENTS, ".sheet-dock .action-dock-btn")
            .contains("box-shadow: var(--shadow-control);")
    );
    assert!(
        !COMPONENTS.contains(".sheet-dock .action-dock-btn:disabled"),
        "a disabled dock button keeps the shadow"
    );
}

/// The one rule that lifts the kit's pressed controls: the classes, then the elements that can
/// be pressed, then the one state that casts nothing.
const PRESSED: &str = ":is(.chip, .tag, .btn, .btn-xs, .btn-action, .gallery-nav, .link-btn, .stepper-btn, .password-toggle-btn, .panel-action, .info-button, .banner-dismiss, .input-clear-btn, .sheet-close, .hint-close, .nav-toggle, .nav-cta-icon, .menu-square, .page-header-corner, .alert-dialog-cancel, .alert-dialog-action, .alert-dialog-action-neutral, .alert-dialog-action-danger, .hint-foot > *):where(button, a, [role=\"button\"]):where(:not(:active))";

#[test]
fn a_control_s_shadow_is_one_token_fainter_on_a_light_theme() {
    assert_eq!(
        THEMES.matches("--shadow-control:").count(),
        2,
        "set once for dark themes and once for light ones, never in a theme's own block"
    );
    assert_eq!(
        token(block(DARK_BLOCK), "--shadow-control"),
        "inset 0 1px 0 rgb(255 255 255 / 0.1), 0 1px 1px rgb(0 0 0 / 0.55), 0 3px 7px rgb(0 0 0 / 0.45)"
    );
    assert_eq!(
        token(block(LIGHT_BLOCK), "--shadow-control"),
        "inset 0 1px 0 rgb(255 255 255 / 0.35), 0 1px 1px rgb(0 0 0 / 0.2), 0 3px 7px rgb(0 0 0 / 0.14)"
    );
}

#[test]
fn what_can_be_pressed_casts_the_control_shadow_and_a_label_stays_flat() {
    assert!(
        rule(COMPONENTS, PRESSED).contains("box-shadow: var(--shadow-control);"),
        "the pressed controls' rule"
    );
    let (classes, _) = PRESSED.split_once("):where(").unwrap_or_default();
    for read_only in [".stat-chip", ".status-tag", ".chip-unselected", ".hint-key"] {
        assert!(
            !classes.contains(read_only),
            "{read_only} is read-only and stays flat"
        );
    }
    assert_eq!(
        COMPONENTS.matches("var(--shadow-control)").count(),
        2,
        "the pressed controls' rule and a sheet's dock, nowhere else"
    );
    for sheet in [TOAST, DIALOG, APP, SITE, NAV_FOLD] {
        assert!(!sheet.contains("var(--shadow-control)"));
    }
}
