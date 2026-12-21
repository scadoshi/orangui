//! A chip takes a tap 44px across on a touch screen, through a clear box that reaches out from
//! its face and changes nothing it paints. A chip that follows another reaches neither left nor
//! up, so it never lies over an earlier chip's face however close the two sit, and a mouse sees
//! no reach at all.

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The body of the first `@media (pointer: coarse)` block that holds `needle`, or `""`.
fn coarse_block_with(needle: &str) -> &'static str {
    COMPONENTS
        .split("@media (pointer: coarse) {")
        .skip(1)
        .map(|rest| rest.split_once("\n}").map_or(rest, |(block, _)| block))
        .find(|block| block.contains(needle))
        .unwrap_or("")
}

/// The declarations of the first rule in `css` whose selector is exactly `selector`, or `""`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let head = format!("\n    {selector} {{");
    css.split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

#[test]
fn on_a_touch_screen_a_chip_reaches_to_44px_centered_on_its_face() {
    let block = coarse_block_with(".chip::before {");
    assert!(
        !block.is_empty(),
        "no coarse-pointer block holds the chip's reach"
    );
    assert!(
        rule(block, ".chip").contains("position: relative;"),
        "the chip holds its reach: {block}"
    );
    let reach = rule(block, ".chip::before");
    assert!(reach.contains("content: \"\";"), "{reach}");
    assert!(reach.contains("position: absolute;"), "{reach}");
    assert!(
        reach.contains("inset: min(0px, calc((100% - 2.75rem) / 2));"),
        "half of what 2.75rem needs each way, and none on a chip already that big: {reach}"
    );
    assert!(
        !reach.contains("background") && !reach.contains("shadow") && !reach.contains("border"),
        "the reach paints nothing: {reach}"
    );
}

#[test]
fn a_chip_after_a_chip_reaches_neither_left_nor_up_and_keeps_its_44px_downward() {
    let block = coarse_block_with(".chip::before {");
    let later = rule(block, ".chip ~ .chip::before");
    assert!(
        later.contains("left: 0;"),
        "no reach back along the row: {later}"
    );
    assert!(
        later.contains("top: 0;"),
        "no reach up into the row above: {later}"
    );
    assert!(
        later.contains("bottom: min(0px, calc(100% - 2.75rem));"),
        "the whole 2.75rem downward: {later}"
    );
    let at = |selector: &str| block.find(selector).unwrap_or(usize::MAX);
    assert!(
        at(".chip::before {") < at(".chip ~ .chip::before {"),
        "the later chip's rule follows the reach it trims"
    );
}

#[test]
fn a_mouse_sees_no_reach() {
    let outside: String = COMPONENTS
        .split("@media (pointer: coarse) {")
        .enumerate()
        .map(|(n, part)| {
            if n == 0 {
                part
            } else {
                part.split_once("\n}").map_or("", |(_, rest)| rest)
            }
        })
        .collect();
    assert!(
        !outside.contains(".chip::before") && !outside.contains(".chip ~ .chip::before"),
        "the chip's reach lives only under a coarse pointer"
    );
}
