//! The nav's links are plain text (weight 500, no outline, no fill at rest, a faint fill under a
//! mouse, the page you are on in the accent over half that fill) and its icon buttons are
//! filled 36px squares (6% fill, 14% hover, no outline, 20px icons, 2px apart), its hamburger and
//! its icon calls to action included (house rules, Nav). A footer's call to action is the same
//! plain link. Every link's ink reads at 4.5:1 on the faint fill, and an icon at 3:1 on the hover
//! fill, in every theme.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

mod support;

use support::{blocks_with_root, contrast, mix};

const COMPONENTS: &str = include_str!("../assets/components.css");
const NAV_FOLD: &str = include_str!("../assets/nav_fold.css");

/// The head of the rule that declares the nav's fills: the root and every element that carries a
/// theme class.
const THEMED_FILLS: &str =
    ":root,\n[class*=\"theme-\"][class*=\"-dark\"],\n[class*=\"theme-\"][class*=\"-light\"] {";

/// The body of the first rule in `css` whose selector list starts with `selector`, a line of its
/// own.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let head = format!("\n{selector}");
    let at = css
        .find(&head)
        .unwrap_or_else(|| panic!("a rule for {selector}"));
    let rest = &css[at..];
    let open = rest.find('{').unwrap_or_else(|| panic!("{selector} opens"));
    let close = rest
        .find("\n}")
        .unwrap_or_else(|| panic!("{selector} closes"));
    &rest[open + 1..close]
}

fn holds(body: &str, declaration: &str) -> bool {
    body.lines().any(|line| line.trim() == declaration)
}

#[test]
fn a_nav_link_is_plain_text_with_a_faint_fill_on_hover_and_when_current() {
    let link = rule(
        COMPONENTS,
        ".nav-links > li > a,\n.nav-links > li > button.nav-link {",
    );
    for want in [
        "background-color: transparent;",
        "border: none;",
        "font-weight: 500;",
        "height: var(--nav-square);",
    ] {
        assert!(holds(link, want), "{want} in {link}");
    }
    let active = rule(COMPONENTS, ".nav-links > li > a.active,");
    assert!(
        holds(
            active,
            "color: var(--ink-accent-primary, var(--accent-primary));"
        ),
        "{active}"
    );
    assert!(
        holds(active, "background-color: var(--nav-current);"),
        "{active}"
    );
    let root = rule(COMPONENTS, ":root {");
    let fills = rule(COMPONENTS, THEMED_FILLS);
    assert!(
        holds(
            fills,
            "--nav-faint: color-mix(in srgb, var(--text-primary) 6%, transparent);"
        ),
        "a faint fill is the text at 6%"
    );
    assert!(
        holds(
            fills,
            "--nav-current: color-mix(in srgb, var(--text-primary) 3%, transparent);"
        ),
        "the current page's fill is half that, so its accent reads"
    );
    assert!(holds(root, "--nav-square: 2.25rem;"), "a 36px nav row");
}

#[test]
fn a_call_to_action_and_the_theme_trigger_are_plain_links_too() {
    for selector in [".nav-cta,\n.nav-cta:visited {", ".nav-dropdown-trigger {"] {
        let body = rule(COMPONENTS, selector);
        for want in [
            "background-color: transparent;",
            "border: none;",
            "font-weight: 500;",
        ] {
            assert!(holds(body, want), "{want} in {selector}");
        }
    }
}

#[test]
fn nav_icon_buttons_are_filled_36px_squares_2px_apart_at_full_strength() {
    let icon = rule(COMPONENTS, ".nav-icon {");
    for want in [
        "width: var(--nav-square);",
        "height: var(--nav-square);",
        "border: none;",
        "--gray-rest: 6%;",
        "--gray-hover: 14%;",
    ] {
        assert!(holds(icon, want), "{want} in .nav-icon");
    }
    assert!(
        !icon.contains("opacity"),
        "a nav icon square is never faded: {icon}"
    );
    let glyph = rule(COMPONENTS, ".nav-icon .action-dock-icon,");
    assert!(holds(glyph, "width: 1.25rem;"), "a 20px icon: {glyph}");
    let toggle = rule(COMPONENTS, ".nav-toggle {");
    for want in [
        "width: var(--nav-square);",
        "height: var(--nav-square);",
        "border: none;",
        "background: color-mix(in srgb, var(--text-primary) 6%, transparent);",
    ] {
        assert!(holds(toggle, want), "{want} in .nav-toggle");
    }
    assert!(
        !toggle.contains("opacity"),
        "the hamburger is never faded: {toggle}"
    );
    let cta = rule(COMPONENTS, ".nav-cta-icon,");
    assert!(holds(cta, "width: var(--nav-square);"), "{cta}");
    assert!(
        holds(
            cta,
            "background-color: color-mix(in srgb, var(--text-primary) 6%, transparent);"
        ),
        "{cta}"
    );
    assert!(holds(
        rule(COMPONENTS, ":where(.nav-trailing-group) {"),
        "gap: 2px;"
    ));
    assert!(holds(rule(NAV_FOLD, ".nav-persistent {"), "gap: 2px;"));
}

#[test]
fn a_nav_link_s_ink_reads_on_the_faint_fill_and_an_icon_on_the_hover_fill_in_every_theme() {
    let failures: Vec<String> = blocks_with_root()
        .iter()
        .flat_map(|block| {
            let text = block.color("text-primary");
            let page = block.color("bg-primary");
            let faint = mix(text, page, 0.06);
            let current = mix(text, page, 0.03);
            let hover = mix(text, page, 0.14);
            let accent = block.color("ink-accent-primary");
            let cta = block.color("ink-palette-5");
            [
                ("current link", contrast(accent, current), 4.5),
                ("call to action", contrast(cta, faint), 4.5),
                ("call to action icon", contrast(cta, hover), 3.0),
            ]
            .into_iter()
            .filter(|(_, reads, floor)| reads < floor)
            .map(|(what, reads, _)| format!("{} {what}: {reads:.2}", block.name))
            .collect::<Vec<_>>()
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A theme class sits on an element under the root, and a custom property's `color-mix()` resolves
/// where it is declared. Declared on the root alone, the nav's fills would mix the root's text
/// color, the default dark theme's, under a light theme's links.
#[test]
fn the_nav_fills_mix_the_theme_class_s_own_text_color() {
    let fills = rule(COMPONENTS, THEMED_FILLS);
    for name in ["--nav-faint:", "--nav-current:"] {
        assert!(
            fills.contains(name),
            "{name} on every themed element: {fills}"
        );
        assert!(
            !rule(COMPONENTS, ":root {").contains(name),
            "{name} is not left on the root alone"
        );
    }
}
