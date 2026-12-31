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

const EASE: &str = include_str!("../src/theme_ease.rs");

/// The part of the script from `start` to `end`.
fn part(start: &str, end: &str) -> &'static str {
    let (_, rest) = EASE.split_once(start).expect(start);
    rest.split_once(end).expect(end).0
}

#[test]
fn the_marker_slides_before_the_colors_fade() {
    let pick = part("const held =", "\n});");
    assert!(
        pick.contains("slide ? slide.finished.then(turn, turn) : turn();"),
        "the fade waits for the slide, or starts at once without one: {pick}"
    );
    assert!(
        pick.contains(r#"!el.matches(".theme-rows .pref-row")"#),
        "the picked row is lit from the press, so the marker leaves at once: {pick}"
    );
}

#[test]
fn only_the_last_of_several_picks_fades() {
    let pick = part("const pick =", "\n});");
    assert!(
        pick.contains("pick === picks && news.size && ease()"),
        "{pick}"
    );
}

#[test]
fn a_mode_press_or_an_unseen_lit_row_skips_the_slide() {
    let slide = part("const markerSlide =", "\n};");
    assert!(
        slide.contains(r#"own.transitionProperty === "--marker-y""#),
        "no moving marker, no wait: {slide}"
    );
    assert!(
        slide.contains("list.contains(document.elementFromPoint(")
            && slide.contains("own.finish();"),
        "a marker out of sight is put on its row at once: {slide}"
    );
}

#[test]
fn reduced_motion_lands_with_no_slide_and_no_fade() {
    let now = part("(prefers-reduced-motion: reduce)", "const held =");
    assert!(now.contains("dress();\n        return;"), "{now}");
}

#[test]
fn a_press_during_the_fade_reaches_what_is_under_it() {
    let press = part("root.onpointerdown = root.onclick =", "\n};");
    for step in [
        "press.target !== root",
        "fade?.skipTransition();",
        "document.elementFromPoint(press.clientX, press.clientY)",
        "under.dispatchEvent(new PointerEvent(press.type, press))",
    ] {
        assert!(press.contains(step), "{step}: {press}");
    }
}

#[test]
fn a_scroll_during_the_slide_or_the_fade_is_not_lost() {
    let ease = part("const ease =", "\n};");
    assert!(
        ease.contains("if (scrolled === picks) return land();"),
        "no fade starts over a scroll: {ease}"
    );
    let scroll = part("const scroll =", "\n};");
    assert!(
        scroll.contains("fade?.skipTransition();") && scroll.contains("box.scrollTop += by;"),
        "a scroll the fade caught ends it and moves the box under it: {scroll}"
    );
    for start in ["root.onwheel =", "root.ontouchmove ="] {
        let own = part(start, "\n};");
        assert!(own.contains("scrolled = picks;"), "{own}");
        assert!(own.contains("scroll("), "{own}");
    }
}

const FONT: &str = include_str!("../src/font.rs");

/// The declarations of the rule in components.css that `selector` opens.
fn rule(selector: &str) -> &'static str {
    let (_, rest) = COMPONENTS
        .split_once(&format!("\n{selector} {{"))
        .expect(selector);
    rest.split_once('}').expect(selector).0
}

#[test]
fn a_font_pick_is_seen_on_html_and_on_the_themed_element() {
    let face = part("const face =", ";\n");
    let class = orangui::Font::IosevkaAile.class();
    assert!(
        face.contains("[root, target]")
            && face.contains(&format!(r#"classList.contains("{class}")"#)),
        "a web app marks html, a native app its themed element: {face}"
    );
    assert!(
        EASE.contains(r#"watch.observe(root, { attributeFilter: ["class"]"#),
        "html is outside the themed element"
    );
    let same = part("if (!next ||", "return;");
    assert!(same.contains("next === worn && !refaced()"), "{same}");
}

#[test]
fn a_font_fades_only_once_its_three_weights_are_in() {
    let load = part("const load =", "\n};");
    for weight in ["400", "500", "700"] {
        assert!(load.contains(weight), "{weight}: {load}");
    }
    assert!(
        load.contains("document.fonts.load(") && load.contains("setTimeout("),
        "a slow file has a limit: {load}"
    );
    let pick = part("const pick =", "\n});");
    assert!(
        pick.contains("if (!ready) scrolled = pick;"),
        "a face that is late or failed lands with no fade: {pick}"
    );
    assert!(
        pick.contains("faces ? faces.then(") && pick.contains(": go();"),
        "a theme pick waits for no font: {pick}"
    );
}

#[test]
fn a_font_pick_back_to_the_one_on_screen_leaves_nothing_to_fade() {
    let seen = part("new MutationObserver(", "const next =");
    assert!(
        seen.contains("last?.oldValue === root.className) news.delete(root);"),
        "the class written again as it stands is a pick back: {seen}"
    );
    let (_, mark) = FONT
        .split_once("pub(super) fn mark(picked: Font) {")
        .expect("the web's mark");
    let (mark, _) = mark.split_once("\n    }\n").expect("its end");
    assert!(
        mark.contains("root.set_class_name(&root.class_name());"),
        "a toggle that changes nothing writes nothing for the script to see: {mark}"
    );
}

#[test]
fn a_font_waiting_on_html_leaves_its_other_classes_alone() {
    let land = part("const land =", "\n};");
    assert!(
        land.contains(r#"el === root ? root.classList.toggle("font-aile", name)"#),
        "{land}"
    );
}

#[test]
fn only_a_theme_pick_replays_the_logo() {
    assert!(EASE.contains("if (picked && next !== worn) dioxus.send(true);"));
    let ease = part("const ease =", "\n};");
    assert!(
        ease.contains("if (theme(news.get(target)) !== worn) dioxus.send(true);"),
        "{ease}"
    );
}

#[test]
fn a_font_crossfades_and_a_theme_keeps_its_own_fade() {
    let land = part("const land =", "\n};");
    assert!(
        land.contains(r#"root.toggleAttribute("data-font-fade", theme() === worn && refaced());"#),
        "a theme landing with a font keeps the theme's timing: {land}"
    );
    let old = rule("html[data-font-fade]::view-transition-old(root)");
    let new = rule("html[data-font-fade]::view-transition-new(root)");
    assert!(
        old.contains("theme-ease 0.26s linear reverse both"),
        "{old}"
    );
    assert!(new.contains("theme-ease 0.26s linear both"), "{new}");
    for picture in [old, new] {
        assert!(
            picture.contains("mix-blend-mode: plus-lighter;"),
            "the two pictures add up to the page, so it never dims: {picture}"
        );
    }
    let page = rule("html[data-font-fade]::view-transition");
    assert!(page.contains("background: var(--bg-primary);"), "{page}");
    assert!(
        COMPONENTS.contains(
            "\n\n::view-transition-new(root) {\n    animation: theme-ease 0.2s linear;\n}"
        ),
        "a theme's own fade"
    );
}
