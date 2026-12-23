//! The theme ease (`use_theme_ease`): text stays readable between any theme's dark and light, the
//! controls' own color transitions stand down while the colors move, and no page snapshot is taken.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{Block, blocks, body, contrast, uncommented};

const SCRIPT: &str = include_str!("../src/theme_ease.rs");
const COMPONENTS: &str = include_str!("../assets/components.css");
const NAV_FOLD: &str = include_str!("../assets/nav_fold.css");
const NAV_GLIDE: &str = include_str!("../assets/nav-glide.js");

/// How light the page is, of 255, when the text turns over.
const EVEN: f64 = 125.0;

/// The least any text reads halfway, where it would read higher at both ends.
const FLOOR: f64 = 3.5;

/// Text drawn on the page, as the script tells it from fills.
const TEXTS: [&str; 9] = [
    "text-primary",
    "text-muted",
    "ink-accent-primary",
    "ink-accent-secondary",
    "ink-palette-1",
    "ink-text-muted",
    "ink-color-error",
    "syntax-keyword",
    "syntax-string",
];

fn linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn encoded(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn dot(row: [f64; 3], v: [f64; 3]) -> f64 {
    row.iter().zip(v).map(|(a, b)| a * b).sum()
}

/// `share` of the way from `a` to `b` in OKLab, as the script's `color-mix(in oklab, ..)` mixes.
fn oklab_mix(a: [f64; 3], b: [f64; 3], share: f64) -> [f64; 3] {
    let lab = |c: [f64; 3]| {
        let c = c.map(linear);
        let lms = [
            [0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9],
            [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
            [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
        ]
        .map(|row| dot(row, c).cbrt());
        [
            [0.210_454_255_3, 0.793_617_785, -0.004_072_046_8],
            [1.977_998_495_1, -2.428_592_205, 0.450_593_709_9],
            [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766],
        ]
        .map(|row| dot(row, lms))
    };
    let (a, b) = (lab(a), lab(b));
    let mid = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share);
    let lms = [
        [1.0, 0.396_337_777_4, 0.215_803_757_3],
        [1.0, -0.105_561_345_8, -0.063_854_172_8],
        [1.0, -0.089_484_177_5, -1.291_485_548],
    ]
    .map(|row| dot(row, mid).powi(3));
    [
        [4.076_741_662_1, -3.307_711_591_3, 0.230_969_929_2],
        [-1.268_438_004_6, 2.609_757_401_1, -0.341_319_396_5],
        [-0.004_196_086_3, -0.703_418_614_7, 1.707_614_701],
    ]
    .map(|row| encoded(dot(row, lms)))
}

/// The least `text` reads on the page at any of 48 steps from `from` to `to`, whose modes differ.
fn least(from: &Block, to: &Block, text: &str) -> f64 {
    let (page, next) = (from.color("bg-primary"), to.color("bg-primary"));
    let to_light = to.name.ends_with("-light");
    let light = |c| 255.0 * dot([0.2126, 0.7152, 0.0722], c);
    let middle = (EVEN - light(page)) / (light(next) - light(page));
    let (white, black) = ([1.0; 3], [0.0; 3]);
    let (before, after) = if to_light {
        (white, black)
    } else {
        (black, white)
    };
    (0..=48)
        .flat_map(|step| {
            let at = f64::from(step) / 48.0;
            // Both looks count at the turn itself.
            let mut seen = Vec::new();
            if at <= 0.5 {
                let ground = oklab_mix(page, next, middle * at * 2.0);
                seen.push(contrast(
                    oklab_mix(from.color(text), before, at * 2.0),
                    ground,
                ));
            }
            if at >= 0.5 {
                let gone = at * 2.0 - 1.0;
                let ground = oklab_mix(page, next, middle + (1.0 - middle) * gone);
                seen.push(contrast(
                    oklab_mix(to.color(text), after, 1.0 - gone),
                    ground,
                ));
            }
            seen
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn text_reads_all_the_way_between_dark_and_light() {
    let blocks = blocks();
    let mut low = Vec::new();
    let mut pairs = 0;
    for dark in blocks.iter().filter(|b| b.name.ends_with("-dark")) {
        let name = dark.name.trim_end_matches("-dark");
        let Some(light) = blocks.iter().find(|b| b.name == format!("{name}-light")) else {
            continue;
        };
        pairs += 1;
        for text in TEXTS {
            for (from, to) in [(dark, light), (light, dark)] {
                // A theme may leave a text to another token, which is here on its own.
                if [from, to]
                    .iter()
                    .any(|b| !b.has(text) || !b.raw(text).starts_with('#'))
                {
                    continue;
                }
                let ends = contrast(from.color(text), from.color("bg-primary"))
                    .min(contrast(to.color(text), to.color("bg-primary")));
                let least = least(from, to, text);
                if least < FLOOR.min(ends * 0.98) {
                    low.push(format!("{} to {}: --{text} {least:.2}", from.name, to.name));
                }
            }
        }
    }
    assert!(pairs > 15, "themes with both modes: {pairs}");
    assert!(low.is_empty(), "{low:#?}");
    assert!(
        SCRIPT.contains("const EVEN = 125;"),
        "the script turns its text where this test does"
    );
}

#[test]
fn controls_take_the_colors_as_they_come() {
    let rule = body(
        COMPONENTS,
        "html[data-theme-ease] *, html[data-theme-ease] *::before, html[data-theme-ease] *::after",
    );
    assert!(
        rule.contains("transition-property:") && rule.contains("!important"),
        "{rule}"
    );
    for color in ["color", "background", "border", "shadow", "all"] {
        assert!(
            !rule.contains(color),
            "{color} still eases on its own: {rule}"
        );
    }
    for moving in ["transform", "opacity", "--marker-y"] {
        assert!(rule.contains(moving), "{moving} stops mid-ease: {rule}");
    }
}

#[test]
fn a_theme_change_takes_no_page_snapshot() {
    for (name, source) in [
        ("theme_ease.rs", SCRIPT),
        ("components.css", COMPONENTS),
        ("nav_fold.css", NAV_FOLD),
        ("nav-glide.js", NAV_GLIDE),
    ] {
        let source = uncommented(source);
        for word in [
            "view-transition",
            "startViewTransition",
            "data-wip",
            "wiping",
        ] {
            assert!(!source.contains(word), "{name}: {word}");
        }
    }
}
