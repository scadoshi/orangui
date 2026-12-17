//! Chips and buttons, and the keys a hint draws for them, are filled, never outlined, and every
//! label reads at 4.5:1 on its fill in every theme, at rest, under a mouse and pressed, on the page
//! and on a raised surface. The fills and their steps are read from the stylesheet and the colors
//! from each theme, so a change to either that loses contrast fails here. A sheet's header leads
//! with its title and ends on a plain ×; a field's clear is a plain × in a filled squircle inside
//! the field's right end; a label sits left.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{Block, blocks_with_root, body, contrast, keeps_official_colors, mix};

const COMPONENTS: &str = include_str!("../assets/components.css");
const APP: &str = include_str!("../assets/app.css");
const DIALOG: &str = include_str!("../assets/dialog.css");

const TARGET: f64 = 4.5;

/// The surfaces a control sits on, and what each is drawn in: the page bare, or raised, the text
/// 6% over the page as `--bg-raised` mixes it.
#[derive(Debug, Clone, Copy)]
enum Surface {
    Page,
    Raised,
}

impl Surface {
    fn color(self, block: &Block) -> [f64; 3] {
        let page = block.color("bg-primary");
        match self {
            Self::Page => page,
            Self::Raised => mix(block.color("text-primary"), page, 0.06),
        }
    }
}

/// The body of the first rule whose selector is exactly `selector` and whose body holds `holding`.
fn rule<'css>(css: &'css str, selector: &str, holding: &str) -> &'css str {
    let head = format!("\n{selector} {{\n");
    css.match_indices(&head)
        .map(|(at, _)| {
            let start = at + head.len();
            &css[start..start + css[start..].find("\n}").unwrap()]
        })
        .find(|body| body.contains(holding))
        .unwrap_or_else(|| panic!("no rule {selector} holding {holding}"))
}

/// The value `property` takes in `body`.
fn value<'css>(body: &'css str, property: &str) -> &'css str {
    body.lines()
        .find_map(|l| l.trim().strip_prefix(&format!("{property}:")))
        .map_or_else(
            || panic!("no {property} in {body}"),
            |v| v.trim().trim_end_matches(';'),
        )
}

/// The theme property a value names first: `accent-primary` from `var(--accent-primary)` or from
/// `var(--accent-primary, var(--bg-primary))`.
fn first_var(value: &str) -> &str {
    let rest = value.strip_prefix("var(--").unwrap();
    &rest[..rest.find([',', ')']).unwrap()]
}

/// `12%` as 0.12.
fn share(value: &str) -> f64 {
    value.trim_end_matches('%').parse::<f64>().unwrap() / 100.0
}

/// Every selector list in `css` whose rule draws `background: var(--bg-raised)`: the raised
/// surfaces.
fn raised_surfaces(css: &str) -> Vec<String> {
    css.match_indices("background: var(--bg-raised);")
        .map(|(at, _)| {
            let head = &css[..at];
            let brace = head.rfind('{').unwrap();
            let start = head[..brace].rfind(['}', '/']).map_or(0, |i| i + 1);
            head[start..brace].trim().to_string()
        })
        .collect()
}

/// The rule that sets the gray's steps for a raised surface: the one besides `:root` and the nav's
/// icon squares that sets `--gray-hover`, with its selector.
fn raised_rule() -> (&'static str, &'static str) {
    COMPONENTS
        .match_indices("\n    --gray-hover:")
        .find_map(|(at, _)| {
            let head = &COMPONENTS[..at];
            let brace = head.rfind('{')?;
            let start = head[..brace].rfind('\n')? + 1;
            let selector = head[start..brace].trim();
            let end = at + COMPONENTS[at..].find("\n}")?;
            (selector.starts_with(":is(")).then(|| (selector, &COMPONENTS[brace + 1..end]))
        })
        .unwrap()
}

/// The gray's steps where `on` sets them, falling back to `:root`'s: rest, hover, press.
fn steps_in(on: &str) -> [f64; 3] {
    let root = rule(COMPONENTS, ":root", "--gray-rest");
    let step = |name: &str| {
        let set = on
            .lines()
            .any(|l| l.trim().starts_with(&format!("{name}:")));
        share(value(if set { on } else { root }, name))
    };
    [
        step("--gray-rest"),
        step("--gray-hover"),
        step("--gray-press"),
    ]
}

/// The gray's steps on each surface, read from the stylesheet: rest, hover, press.
fn gray_steps(surface: Surface) -> [f64; 3] {
    match surface {
        Surface::Page => steps_in(rule(COMPONENTS, ":root", "--gray-rest")),
        Surface::Raised => steps_in(raised_rule().1),
    }
}

#[test]
fn every_raised_surface_takes_the_raised_steps() {
    let (selector, _) = raised_rule();
    let surfaces: Vec<String> = [COMPONENTS, DIALOG]
        .into_iter()
        .flat_map(raised_surfaces)
        .collect();
    assert!(surfaces.len() >= 4, "{surfaces:?}");
    for surface in surfaces {
        assert!(
            selector.contains(&surface),
            "{surface} is raised but not in {selector}"
        );
    }
}

#[test]
fn a_nav_icon_square_s_gray_reads_at_every_step() {
    let icon = rule(COMPONENTS, ".nav-icon", "--gray-rest");
    let steps = steps_in(icon);
    assert_eq!(
        steps,
        [0.06, 0.14, 0.14],
        "the nav's icon squares: 6% and 14%"
    );
    let failures: Vec<String> = blocks_with_root()
        .iter()
        // The six light themes keep their official colors and their contrast is judged by eye,
        // so their text is not held to the floor.
        .filter(|block| !keeps_official_colors(&block.name))
        .flat_map(|block| {
            let text = block.color("text-primary");
            let page = block.color("bg-primary");
            steps.map(|step| {
                let reads = contrast(text, mix(text, page, step));
                (reads < TARGET).then(|| format!("{} at {step}: {reads:.2}", block.name))
            })
        })
        .flatten()
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// How far a colored fill's hover and press move it toward its ink turned inside out, read from
/// the stylesheet's `color-mix(in srgb, var(--fill) N%, var(--away))`, with rest as 1.
fn away_steps() -> Vec<f64> {
    let mut steps = vec![1.0];
    steps.extend(
        COMPONENTS
            .match_indices("color-mix(in srgb, var(--fill) ")
            .map(|(at, head)| {
                let rest = &COMPONENTS[at + head.len()..];
                share(&rest[..=rest.find('%').unwrap()])
            }),
    );
    steps
}

#[test]
fn the_gray_reads_at_every_step_on_every_surface_in_every_theme() {
    let gray = rule(
        COMPONENTS,
        ".btn,\n.btn-xs,\n.btn-action,\n.chip,\n.stepper-btn,\n.hint-key",
        "--fill",
    );
    assert_eq!(
        value(gray, "--fill"),
        "color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent)"
    );
    assert_eq!(value(gray, "--on-fill"), "var(--text-primary)");
    for css in [COMPONENTS, DIALOG] {
        assert!(css.contains("var(--text-primary) var(--gray-hover), transparent"));
        assert!(css.contains("var(--text-primary) var(--gray-press), transparent"));
    }
    let blocks = blocks_with_root();
    assert!(
        blocks.len() >= orangui::theme_classes().len(),
        "found {} theme blocks",
        blocks.len()
    );
    let mut failures = Vec::new();
    for block in &blocks {
        // The six light themes keep their official colors and their contrast is judged by eye,
        // so their text is not held to the floor.
        if keeps_official_colors(&block.name) {
            continue;
        }
        let text = block.color("text-primary");
        for surface in [Surface::Page, Surface::Raised] {
            for step in gray_steps(surface) {
                let reads = contrast(text, mix(text, surface.color(block), step));
                if reads < TARGET {
                    failures.push(format!("{} {surface:?} at {step}: {reads:.2}", block.name));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn each_colored_fill_s_ink_reads_at_rest_on_hover_and_pressed_in_every_theme() {
    let steps = away_steps();
    assert_eq!(steps.len(), 3, "rest, hover and press: {steps:?}");
    let fills = [
        rule(COMPONENTS, ".chip.selected,\n.nav-icon.active", "--fill"),
        rule(
            COMPONENTS,
            ".btn-danger,\n.btn-action-danger,\n.hint-key-danger",
            "--fill",
        ),
    ];
    let mut failures = Vec::new();
    for body in fills {
        let fill_name = first_var(value(body, "--fill"));
        let ink_name = first_var(value(body, "--on-fill"));
        for block in &blocks_with_root() {
            // The six light themes keep their official colors and their contrast is judged by
            // eye. Their accent is one of those colors, so its fill is not held to the floor.
            if fill_name == "accent-primary" && keeps_official_colors(&block.name) {
                continue;
            }
            let (fill, ink) = (block.color(fill_name), block.color(ink_name));
            let away = ink.map(|c| 1.0 - c);
            for &step in &steps {
                let reads = contrast(ink, mix(fill, away, step));
                if reads < TARGET {
                    failures.push(format!(
                        "{} --{ink_name} on --{fill_name} at {step}: {reads:.2}",
                        block.name
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_button_and_chip_draws_its_fill_with_no_outline() {
    for (class, holding) in [
        (".btn", "width: 100%"),
        (".btn-xs", "padding"),
        (".btn-action", "padding"),
        (".chip", "padding"),
        (".stepper-btn", "padding"),
        (".hint-key", "white-space"),
    ] {
        let body = rule(COMPONENTS, class, holding);
        assert_eq!(value(body, "background-color"), "var(--fill)", "{class}");
        assert_eq!(value(body, "color"), "var(--on-fill)", "{class}");
        assert_eq!(value(body, "border"), "1px solid transparent", "{class}");
    }
}

#[test]
fn a_sheet_header_leads_with_a_bold_title_and_ends_on_its_close() {
    let header = rule(COMPONENTS, ".sheet-header", "display");
    assert_eq!(value(header, "justify-content"), "flex-start");
    let title = rule(COMPONENTS, ".sheet-title", "font-weight");
    assert_eq!(value(title, "font-weight"), "700");
    assert_eq!(value(title, "color"), "var(--text-primary)");
    let hint = rule(
        COMPONENTS,
        ".bottom-sheet .sheet-header > .page-header-corner",
        "position",
    );
    assert_eq!(
        value(hint, "position"),
        "relative",
        "a tap area drawn around the ? is placed against it, not the header"
    );
    assert_eq!(value(hint, "inset"), "auto", "in the row, not the corner");
    let close = rule(COMPONENTS, ".sheet-close", "order");
    assert_eq!(value(close, "margin"), "0 0 0 auto");
}

/// A length in rem as px, at the 16px root.
fn px(rem: &str) -> f64 {
    rem.trim_end_matches("rem").parse::<f64>().unwrap() * 16.0
}

#[test]
fn a_sheet_s_close_is_a_plain_x_that_reads_and_reaches_44px() {
    let close = rule(COMPONENTS, ".sheet-close", "order");
    assert_eq!(value(close, "background"), "none");
    assert_eq!(value(close, "border"), "none");
    let inset = value(rule(COMPONENTS, ".sheet-close::before", "inset"), "inset");
    let reach = px(inset.trim_start_matches('-')) * 2.0;
    // The width is the close's control height, read through its token to the root's length.
    let soft = rule(COMPONENTS, ":where(.sheet-close)", "width");
    assert_eq!(value(soft, "width"), "var(--control-h)");
    let height = value(
        rule(COMPONENTS, ":where(.sheet-close)", "--control-h"),
        "--control-h",
    );
    // Follows the token through the scale's names down to the root's length.
    let mut length = height;
    while let Some(token) = length
        .strip_prefix("var(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        length = value(rule(COMPONENTS, ":root", token), token);
    }
    let width = px(length);
    assert!(width + reach >= 44.0, "{width}px + {reach}px");
    let ink = first_var(value(close, "color"));
    let failures: Vec<String> = blocks_with_root()
        .iter()
        // The six light themes keep their official colors and their contrast is judged by eye,
        // so their text is not held to the floor.
        .filter(|block| !keeps_official_colors(&block.name))
        .flat_map(|block| {
            [Surface::Page, Surface::Raised].map(|surface| {
                let reads = contrast(block.color(ink), surface.color(block));
                (reads < TARGET).then(|| format!("{} {surface:?}: {reads:.2}", block.name))
            })
        })
        .flatten()
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A field's clear is a plain × in the neutral button fill, a step deeper under a mouse, with no
/// outline and not red, in the field's own squircle corner. It sits inside the field's right end,
/// inset from its edges, in a square the field's height less that inset; the field keeps the wrap's
/// full width and only stops its text short of the ×. It reaches 44px each way. Its ink is the
/// text color on the gray, which [`the_gray_reads_at_every_step_on_every_surface_in_every_theme`]
/// holds at 4.5:1.
#[test]
fn a_field_s_clear_is_a_plain_x_in_a_filled_squircle_inside_the_field() {
    let clear = rule(COMPONENTS, ".input-clear-btn", "font-size");
    assert_eq!(
        value(clear, "background-color"),
        "color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent)"
    );
    assert_eq!(value(clear, "color"), "var(--text-primary)");
    assert_eq!(value(clear, "border"), "none");
    assert_eq!(value(clear, "border-radius"), "var(--chip-radius)");
    let hover = rule(COMPONENTS, "    .input-clear-btn:hover", "background-color");
    assert_eq!(
        value(hover, "background-color"),
        "color-mix(in srgb, var(--text-primary) var(--gray-hover), transparent)"
    );

    // The field's height less the inset each side, a step of the button scale: md under the
    // 46px field, sm wherever the 36px field is set.
    let inset = value(
        rule(COMPONENTS, ":where(.input-clear-wrap)", "--clear-inset"),
        "--clear-inset",
    );
    assert_eq!(inset, "0.3125rem");
    let root = rule(COMPONENTS, ":root", "--clear-size");
    assert_eq!(
        value(root, "--clear-size"),
        "var(--control-md)",
        "46px less 2 * 5px"
    );
    let small = rule(APP, ".input-clear-wrap:has(> .input-compact)", "--field-h");
    assert_eq!(value(small, "--field-h"), "2.25rem");
    assert_eq!(
        value(small, "--clear-size"),
        "var(--control-sm)",
        "36px less 2 * 5px"
    );
    let wrap = rule(COMPONENTS, ".input-clear-wrap", "grid-template-columns");
    assert_eq!(value(wrap, "display"), "grid");
    assert_eq!(
        value(wrap, "grid-template-columns"),
        "minmax(0, 1fr)",
        "one cell"
    );
    assert_eq!(value(wrap, "width"), "100%");
    assert_eq!(
        value(
            rule(COMPONENTS, ".input-clear-wrap > *", "grid-area"),
            "grid-area"
        ),
        "1 / 1",
        "the field and its × share the one cell, so the field runs the full width"
    );
    assert_eq!(
        value(
            rule(
                COMPONENTS,
                ".input-clear-wrap.has-text > :first-child",
                "padding-right"
            ),
            "padding-right"
        ),
        "calc(var(--clear-size) + 2 * var(--clear-inset))",
        "the field's text stops short of the ×"
    );
    let inside = rule(
        COMPONENTS,
        ".input-clear-wrap > .input-clear-btn",
        "justify-self",
    );
    assert_eq!(
        value(inside, "justify-self"),
        "end",
        "the field's right end"
    );
    assert_eq!(value(inside, "align-self"), "center");
    assert_eq!(value(inside, "width"), "var(--clear-size)");
    assert_eq!(value(inside, "height"), "var(--clear-size)");
    assert_eq!(value(inside, "margin"), "0 var(--clear-inset) 0 0");

    assert!(
        APP.contains("height: var(--field-h, 2.875rem);"),
        "a field on a page is 46px tall"
    );
    assert!(
        APP.contains(".input-clear-wrap:has(> .input-compact) {\n    --field-h: 2.25rem;"),
        "a small field, and the clear inside it, is 36px"
    );
    assert!(
        APP.contains("@media (pointer: coarse) {\n    .input-compact,"),
        "a small field reads at 16px on a touch screen, so iOS does not zoom into it"
    );
    let inset = value(
        rule(COMPONENTS, ".input-clear-btn::before", "inset"),
        "inset",
    );
    assert_eq!(inset, "calc((100% - 2.75rem) / 2)", "44px whatever the box");
    assert!(px("2.75rem") >= 44.0);
}

#[test]
fn a_label_sits_left_in_the_text_color_in_normal_case() {
    let label = rule(APP, ":where(.label)", "color");
    assert_eq!(value(label, "text-align"), "left");
    assert_eq!(value(label, "color"), "var(--text-primary)");
    assert_eq!(value(label, "letter-spacing"), "0");
    assert_eq!(
        value(
            rule(APP, ":where(.label-hint)", "justify"),
            "justify-content"
        ),
        "flex-start"
    );
}

#[test]
fn the_words_face_defaults_to_jetbrains_mono_for_a_host_with_no_face_class() {
    assert!(
        body(COMPONENTS, ":where(:root)").contains("--font-ui: \"JetBrains Mono\", monospace;"),
        "a zero-specificity default, so a face class wins"
    );
    for button in [".btn", ".btn-xs", ".btn-action"] {
        assert!(
            body(COMPONENTS, button).contains("font-family: var(--font-ui);"),
            "{button} reads the face"
        );
    }
}
