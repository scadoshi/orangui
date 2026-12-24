//! A drag on the dim beside an open drawer leaves the page behind where it was, and the drawer's
//! own content still scrolls.

/// The body of the rule in the kit's sheet that starts with `head`.
fn rule(head: &str) -> &'static str {
    orangui::COMPONENTS_CSS
        .split_once(&format!("\n{head} {{\n"))
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn a_drag_on_the_dim_scrolls_nothing() {
    let dim = rule(".sheet-backdrop.show");
    assert!(dim.contains("touch-action: none;"), "{dim}");
}
