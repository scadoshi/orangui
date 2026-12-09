//! Chips and buttons are filled, never outlined, and every label reads at 4.5:1 on its fill in
//! every theme, at rest, under a mouse and pressed, on the page and on a raised surface. The fills
//! and their steps are read from the stylesheet and the colors from each theme, so a change to
//! either that loses contrast fails here. A sheet's header leads with its title and ends on a plain
//! ×; a label sits left.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

mod support;

use support::{Block, blocks, contrast, mix};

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

/// The gray's steps on each surface, read from the stylesheet: rest, hover, press.
fn gray_steps(surface: Surface) -> [f64; 3] {
    let root = rule(COMPONENTS, ":root", "--gray-rest");
    let raised = rule(
        COMPONENTS,
        ":is(.sheet-form-side > .bottom-sheet, .banner, .alert-dialog, .hint-popover)",
        "--gray-hover",
    );
    let on = match surface {
        Surface::Page => root,
        Surface::Raised => raised,
    };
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
        ".btn,\n.btn-xs,\n.btn-action,\n.chip,\n.stepper-btn",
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
    let blocks = blocks();
    assert!(blocks.len() >= 100, "found {} theme blocks", blocks.len());
    let mut failures = Vec::new();
    for block in &blocks {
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
        rule(
            COMPONENTS,
            ".btn-primary,\n.chip.selected,\n.nav-icon.active",
            "--fill",
        ),
        rule(COMPONENTS, ".btn-danger,\n.btn-action-danger", "--fill"),
    ];
    let mut failures = Vec::new();
    for body in fills {
        let fill_name = first_var(value(body, "--fill"));
        let ink_name = first_var(value(body, "--on-fill"));
        for block in &blocks() {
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
    ] {
        let body = rule(COMPONENTS, class, holding);
        assert_eq!(value(body, "background-color"), "var(--fill)", "{class}");
        assert_eq!(value(body, "color"), "var(--on-fill)", "{class}");
        assert_eq!(value(body, "border"), "1px solid transparent", "{class}");
    }
}

#[test]
fn a_sheet_header_leads_with_a_bold_title_and_ends_on_a_plain_close_that_reads() {
    let header = rule(COMPONENTS, ".sheet-header", "display");
    assert_eq!(value(header, "justify-content"), "flex-start");
    let title = rule(COMPONENTS, ".sheet-title", "font-weight");
    assert_eq!(value(title, "font-weight"), "700");
    assert_eq!(value(title, "color"), "var(--text-primary)");
    let close = rule(COMPONENTS, ".sheet-close", "order");
    assert_eq!(value(close, "margin"), "0 0 0 auto");
    assert_eq!(value(close, "background"), "none");
    assert_eq!(value(close, "border"), "none");

    let ink = first_var(value(close, "color"));
    let failures: Vec<String> = blocks()
        .iter()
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
