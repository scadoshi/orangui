//! A hint's × steps to the press gray while a mouse holds it. Hover and press weigh the same, so the
//! press rule has to come after every hover rule.

#[test]
fn a_held_close_shows_the_press_over_the_hover() {
    let css = orangui::DIALOG_CSS;
    let hover = css.rfind(".hint-close:hover {");
    let press = css.rfind("\n.hint-close:active {");
    assert!(hover.is_some() && press > hover, "{hover:?} {press:?}");
    let body = press
        .and_then(|at| css.get(at..))
        .and_then(|rest| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(body.contains("var(--gray-press)"), "{body}");
}
