//! A chip takes a tap a little past its face on a touch screen, through a clear box that reaches
//! out the same `--chip-reach` on every side and changes nothing it paints. The reach is half the
//! regular gap between chips, so neighbors' reaches meet in the middle of the gap and a tap goes
//! to the nearer chip. A mouse sees no reach at all.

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
fn on_a_touch_screen_a_chip_reaches_the_same_on_every_side() {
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
        reach.contains("inset: calc(-1 * var(--chip-reach, calc(var(--space-2) / 2)));"),
        "one reach on all four sides, --chip-reach or else half the regular 8px gap: {reach}"
    );
    for side in ["top:", "right:", "bottom:", "left:", "width:", "height:"] {
        assert!(
            !reach.contains(side),
            "no side reaches farther than another ({side}): {reach}"
        );
    }
    assert!(
        !reach.contains("background") && !reach.contains("shadow") && !reach.contains("border"),
        "the reach paints nothing: {reach}"
    );
}

#[test]
fn a_host_sets_the_reach_and_the_kit_only_falls_back() {
    assert!(
        !COMPONENTS.contains("--chip-reach:"),
        "the kit never sets --chip-reach, so a host's value wins wherever its sheet loads"
    );
}

#[test]
fn no_chip_reaches_differently_for_where_it_sits() {
    let trims: Vec<&str> = COMPONENTS
        .lines()
        .map(str::trim)
        .filter(|line| {
            line.ends_with(['{', ',']) && line.contains(".chip") && line.contains("::before")
        })
        .filter(|line| *line != ".chip::before {")
        .collect();
    assert!(
        trims.is_empty(),
        "a chip's reach is the same wherever it sits in its group, so no rule trims it: {trims:?}"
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
        !outside.contains(".chip::before"),
        "the chip's reach lives only under a coarse pointer"
    );
}
