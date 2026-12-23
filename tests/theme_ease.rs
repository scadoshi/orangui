//! The theme ease (`use_theme_ease`): words read on both sides of the step between dark and
//! light, and only a theme change draws a view transition.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::{blocks, contrast, keeps_official_colors};

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The least a word reads beside the step.
const FLOOR: f64 = 3.0;

/// Colors drawn as words on the page.
const TEXTS: [&str; 5] = [
    "text-primary",
    "text-muted",
    "ink-text-muted",
    "ink-accent-primary",
    "ink-color-error",
];

/// How much of the new theme shows just before the step and just after it.
fn step() -> [f64; 2] {
    let (_, flip) = COMPONENTS
        .split_once("@keyframes theme-flip {")
        .expect("the flip's keyframes");
    let mut shown = flip
        .split("opacity: ")
        .skip(2)
        .filter_map(|rest| rest.split(';').next()?.parse().ok());
    [(); 2].map(|()| shown.next().expect("an opacity on each side of the step"))
}

#[test]
fn words_read_on_both_sides_of_the_step_between_dark_and_light() {
    let blocks = blocks();
    let mut low = Vec::new();
    let mut pairs = 0;
    for light in blocks.iter().filter(|b| b.name.ends_with("-light")) {
        if keeps_official_colors(&light.name) {
            continue;
        }
        let dark = format!("{}-dark", light.name.trim_end_matches("-light"));
        let dark = blocks.iter().find(|b| b.name == dark).expect("a dark half");
        pairs += 1;
        for text in TEXTS {
            if ![dark, light]
                .iter()
                .all(|b| b.has(text) && b.raw(text).starts_with('#'))
            {
                continue;
            }
            for (from, to) in [(dark, light), (light, dark)] {
                for shown in step() {
                    let mix = |name| {
                        let (a, b) = (from.color(name), to.color(name));
                        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * shown)
                    };
                    let reads = contrast(mix(text), mix("bg-primary"));
                    if reads < FLOOR {
                        low.push(format!(
                            "{} to {} at {shown}: --{text} {reads:.2}",
                            from.name, to.name
                        ));
                    }
                }
            }
        }
    }
    assert!(pairs > 10, "themes with both modes: {pairs}");
    assert!(low.is_empty(), "{low:#?}");
}
