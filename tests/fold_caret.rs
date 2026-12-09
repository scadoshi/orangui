//! A fold's caret is the back caret's chevron in a 22px square with a 3px stroke on screen, round caps and joins, pointing right while shut and turned down while open.

use orangui::icons::CHEVRON_LEFT;

const COMPONENTS: &str = include_str!("../assets/components.css");
const GOLDEN: &str = include_str!("html/collapse_one_shut.html");

/// The body of the first rule in `css` whose selector is exactly `selector`.
fn body<'css>(css: &'css str, selector: &str) -> Option<&'css str> {
    let at = css.find(&format!("\n{selector} {{"))?;
    let rest = css.get(at..)?;
    let open = rest.find('{')?;
    let close = rest.find('}')?;
    rest.get(open.checked_add(1)?..close)
}

#[test]
fn the_caret_draws_the_back_chevron() {
    assert!(
        GOLDEN.contains(&format!(
            "<svg class=\"collapse-caret-glyph\" viewBox=\"0 0 24 24\" xmlns=\"http://www.w3.org/2000/svg\" aria-hidden=\"true\"><path d=\"{CHEVRON_LEFT}\"></path></svg>"
        )),
        "{GOLDEN}"
    );
}

#[test]
fn the_chevron_is_a_22px_square_stroked_round() {
    let glyph = body(COMPONENTS, ".collapse-caret-glyph").expect("the glyph's rule");
    for part in [
        "width: 1.375rem;",
        "height: 1.375rem;",
        "fill: none;",
        "stroke: currentColor;",
        "stroke-width: 3;",
        "stroke-linecap: round;",
        "stroke-linejoin: round;",
    ] {
        assert!(glyph.contains(part), "the glyph has {part}: {glyph}");
    }
}

#[test]
fn the_stroke_is_3_screen_pixels_whatever_the_drawing_scale() {
    let path = body(COMPONENTS, ".collapse-caret-glyph path").expect("the glyph path's rule");
    assert!(
        path.contains("vector-effect: non-scaling-stroke;"),
        "the path keeps its stroke in screen pixels: {path}"
    );
}

#[test]
fn the_chevron_points_right_while_shut_and_down_while_open() {
    let shut = body(COMPONENTS, ".collapse-caret-glyph").expect("the glyph's rule");
    assert!(shut.contains("transform: rotate(180deg);"), "{shut}");
    let open = body(
        COMPONENTS,
        ".collapse-caret[aria-expanded=\"true\"] .collapse-caret-glyph",
    )
    .expect("the open glyph's rule");
    assert!(open.contains("transform: rotate(270deg);"), "{open}");
}
