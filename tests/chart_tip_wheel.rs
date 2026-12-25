//! A mouse wheel turned over a chart that scrolls sideways puts a new point under the pointer
//! while the chart still moves. The hover label's glide to that point ends with the next scroll,
//! so its place and its shift land together. These read the label's script.

const SOURCE: &str = include_str!("../src/chart_tip.rs");

/// What the script does to the glide when the label is placed, up to where it sets the shift.
fn glide_step() -> &'static str {
    let (_, step) = SOURCE
        .split_once("if (glides) room.style.removeProperty('--tip-glide');")
        .unwrap();
    let (step, _) = step.split_once("setProperty('--tip-shift'").unwrap();
    step
}

#[test]
fn a_scroll_finishes_a_glide_before_the_shift_lands() {
    let step = glide_step();
    let (_, held) = step.split_once("else {").unwrap();
    assert!(held.contains("setProperty('--tip-glide', '0s')"), "{held}");
    assert!(held.contains("of tip.getAnimations()"), "{held}");
    assert!(held.contains("glide.finish()"), "{held}");
}

#[test]
fn the_fade_in_is_left_to_run() {
    let step = glide_step();
    assert!(
        step.contains("if (glide.transitionProperty) glide.finish()"),
        "{step}"
    );
}
