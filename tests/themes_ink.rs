//! The ink gate for `assets/themes.css`, per `context/development/styling.md`.
//!
//! Every theme block carries an `--ink-<tone>` for each chip tone. The ink reads at 4.5:1 or better
//! on everything a chip of that tone sits on: its 12% tint over `--bg-primary`, over `--bg-sink` and
//! over `--bg-raised` (a panel or a row), and each background bare. A hue that does not read as text
//! on those grounds carries an `--ink-hue-<hue>` that does. Inks are made for 4.6:1, a margin for the grounds a page paints
//! between these, so where the tone already reads at 4.6 the ink is the tone itself.

#![expect(clippy::string_slice, reason = "a test: a bad slice fails it")]

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{
    Block, THEMES as CSS, blocks, blocks_with_root, contrast, keeps_official_colors, mix,
};

/// The tones a chip, a tag or a stat takes its color from.
const TONES: [&str; 14] = [
    "accent-primary",
    "accent-secondary",
    "accent-tertiary",
    "palette-1",
    "palette-2",
    "palette-3",
    "palette-4",
    "palette-5",
    "palette-6",
    "text-muted",
    "color-money",
    "color-success",
    "color-warning",
    "color-error",
];

const TARGET: f64 = 4.5;

/// What the inks are made for: the target with a margin.
const MADE_FOR: f64 = 4.6;

/// What a chip of `tone` sits on in this block: its tint over each background, and each bare.
/// `--bg-sink` and `--bg-raised` are mixed as the sheet's derived rule mixes them.
fn grounds(block: &Block, tone: [f64; 3]) -> [[f64; 3]; 6] {
    let bg = block.color("bg-primary");
    let sink = if block.name.ends_with("-dark") {
        mix(bg, [0.0; 3], 0.85)
    } else {
        mix(bg, [1.0; 3], 0.65)
    };
    let raised = mix(block.color("text-primary"), bg, 0.06);
    [
        mix(tone, bg, 0.12),
        mix(tone, sink, 0.12),
        mix(tone, raised, 0.12),
        bg,
        sink,
        raised,
    ]
}

/// The hues a theme may name, each of which a job can draw as text.
const HUES: [&str; 7] = ["red", "orange", "yellow", "green", "aqua", "blue", "purple"];

#[test]
fn every_hue_reads_as_text_or_has_an_ink_that_does() {
    let mut failures = Vec::new();
    for block in &blocks() {
        if keeps_official_colors(&block.name) {
            continue;
        }
        for hue in HUES {
            let name = format!("hue-{hue}");
            if !block.has(&name) {
                continue;
            }
            let tone = block.color(&name);
            let ink_name = format!("ink-hue-{hue}");
            let ink = if block.has(&ink_name) {
                block.color(&ink_name)
            } else {
                tone
            };
            let reads = worst(block, ink, tone);
            if reads < TARGET {
                failures.push(format!("{} --{ink_name} reads {reads:.2}", block.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn worst(block: &Block, text: [f64; 3], tone: [f64; 3]) -> f64 {
    grounds(block, tone)
        .into_iter()
        .map(|ground| contrast(text, ground))
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn every_tone_has_an_ink_that_reads_on_its_tint() {
    let blocks = blocks();
    assert!(
        blocks.len() >= orangui::theme_classes().len(),
        "found {} theme blocks",
        blocks.len()
    );
    let mut failures = Vec::new();
    for block in &blocks {
        for tone_name in TONES {
            let tone = block.color(tone_name);
            let ink = block.color(&format!("ink-{tone_name}"));
            let reads = worst(block, ink, tone);
            // The six light themes keep their official colors and their contrast is judged by
            // eye, so their inks are the tones themselves and are not held to the floor.
            if reads < TARGET && !keeps_official_colors(&block.name) {
                failures.push(format!("{} --ink-{tone_name} reads {reads:.2}", block.name));
            }
            let same = block
                .raw(tone_name)
                .eq_ignore_ascii_case(block.raw(&format!("ink-{tone_name}")));
            if worst(block, tone, tone) >= MADE_FOR && !same {
                failures.push(format!(
                    "{} --ink-{tone_name} differs from a tone that already reads",
                    block.name
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_root_defaults_carry_every_ink() {
    let root = CSS
        .find(":root {")
        .and_then(|start| CSS[start..].find('}').map(|end| &CSS[start..start + end]))
        .unwrap_or_default();
    for tone in TONES {
        assert!(
            root.contains(&format!("--ink-{tone}:")),
            ":root has no --ink-{tone}"
        );
    }
}

/// The filled tones a button takes (a dialog's confirm, a red button, a dock's commit flash), each
/// with the ink drawn on it.
const FILLS: [(&str, &str); 4] = [
    ("accent-primary", "on-accent-primary"),
    ("color-error", "on-color-error"),
    ("color-success", "on-color-success"),
    ("color-warning", "on-color-warning"),
];

/// How far a filled button's hover and press move it toward its ink turned inside out, as
/// `dialog.css` mixes them.
const MOVES: [f64; 3] = [1.0, 0.88, 0.8];

#[test]
fn every_filled_tone_has_an_ink_that_reads_at_rest_on_hover_and_pressed() {
    let blocks = blocks();
    let mut failures = Vec::new();
    for block in &blocks {
        for (fill_name, ink_name) in FILLS {
            // The six light themes keep their official colors and their contrast is judged by
            // eye. Their accent is one of those colors, so its fill is not held to the floor.
            if fill_name == "accent-primary" && keeps_official_colors(&block.name) {
                continue;
            }
            let fill = block.color(fill_name);
            let ink = block.color(ink_name);
            let away = ink.map(|c| 1.0 - c);
            for share in MOVES {
                let reads = contrast(ink, mix(fill, away, share));
                if reads < TARGET {
                    failures.push(format!(
                        "{} --{ink_name} reads {reads:.2} on --{fill_name} at {share}",
                        block.name
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_filled_tone_s_ink_is_the_theme_s_own_page_or_text_color_where_that_reads() {
    let mut failures = Vec::new();
    for block in &blocks() {
        for (fill_name, ink_name) in FILLS {
            // The six light themes keep their official colors and their contrast is judged by
            // eye. Their accent is one of those colors, so its fill is not held to the floor.
            if fill_name == "accent-primary" && keeps_official_colors(&block.name) {
                continue;
            }
            let fill = block.color(fill_name);
            let ink = block.raw(ink_name);
            let own = ["bg-primary", "text-primary"]
                .into_iter()
                .any(|k| block.raw(k).eq_ignore_ascii_case(ink));
            let reads = |key: &str| {
                let c = block.color(key);
                let away = c.map(|v| 1.0 - v);
                MOVES
                    .into_iter()
                    .map(|share| contrast(c, mix(fill, away, share)))
                    .fold(f64::INFINITY, f64::min)
            };
            let theme_reads = reads("bg-primary").max(reads("text-primary")) >= MADE_FOR;
            if theme_reads && !own {
                failures.push(format!(
                    "{} --{ink_name} is {ink}, not its own color",
                    block.name
                ));
            }
            if !theme_reads && !["#000000", "#ffffff"].contains(&ink) {
                failures.push(format!(
                    "{} --{ink_name} is {ink}, not black or white",
                    block.name
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_root_defaults_carry_every_filled_tone_s_ink() {
    let root = CSS
        .find(":root {")
        .and_then(|start| CSS[start..].find('}').map(|end| &CSS[start..start + end]))
        .unwrap_or_default();
    for (_, ink) in FILLS {
        assert!(root.contains(&format!("--{ink}:")), ":root has no --{ink}");
    }
}

/// What a dialog's body text is drawn in, from `assets/dialog.css`.
fn dialog_body_color() -> Option<&'static str> {
    const DIALOG: &str = include_str!("../assets/dialog.css");
    DIALOG
        .match_indices(".alert-dialog-description {")
        .filter_map(|(at, _)| DIALOG.get(at..)?.split('}').next())
        .flat_map(str::lines)
        .find_map(|l| l.trim().strip_prefix("color:"))
        .map(|v| v.trim().trim_end_matches(';'))
}

#[test]
fn a_dialog_s_body_text_reads_on_its_raised_fill_in_every_theme() {
    assert_eq!(dialog_body_color(), Some("var(--text-primary)"));
    let blocks = blocks();
    assert!(
        blocks.len() >= orangui::theme_classes().len(),
        "found {} theme blocks",
        blocks.len()
    );
    let failures: Vec<String> = blocks
        .iter()
        // The six light themes keep their official colors and their contrast is judged by eye,
        // so their text is not held to the floor.
        .filter(|block| !keeps_official_colors(&block.name))
        .filter_map(|block| {
            let text = block.color("text-primary");
            // `--bg-raised`, as the sheet derives it.
            let raised = mix(text, block.color("bg-primary"), 0.06);
            let reads = contrast(text, raised);
            (reads < TARGET).then(|| format!("{} reads {reads:.2}", block.name))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The neutral fill of a dock or gray button and where it sits, as a share of `--text-primary`
/// over that ground: 12% at rest on the page or a raised sheet or dialog, 18% on hover and press
/// on the page, and on a raised surface 9% on hover and 6% pressed, easing toward the surface.
const NEUTRAL: [(&str, f64); 5] = [
    ("page", 0.12),
    ("raised", 0.12),
    ("page", 0.18),
    ("raised", 0.09),
    ("raised", 0.06),
];

#[test]
fn a_neutral_button_s_text_reads_on_its_gray_in_every_theme() {
    let blocks = blocks_with_root();
    assert!(
        blocks.len() >= orangui::theme_classes().len(),
        "found {} theme blocks",
        blocks.len()
    );
    let failures: Vec<String> = blocks
        .iter()
        // The six light themes keep their official colors and their contrast is judged by eye,
        // so their text is not held to the floor.
        .filter(|block| !keeps_official_colors(&block.name))
        .flat_map(|block| {
            let text = block.color("text-primary");
            let page = block.color("bg-primary");
            NEUTRAL.into_iter().filter_map(move |(on, share)| {
                // `--bg-raised` is the text 6% over the page.
                let ground = if on == "raised" {
                    mix(text, page, 0.06)
                } else {
                    page
                };
                let reads = contrast(text, mix(text, ground, share));
                (reads < TARGET).then(|| format!("{} {on} at {share}: {reads:.2}", block.name))
            })
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
