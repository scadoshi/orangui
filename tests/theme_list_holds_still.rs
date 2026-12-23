//! The theme list stays where the reader left it while the marker glides to a new pick.

use orangui::COMPONENTS_CSS;

#[test]
fn the_browser_never_scrolls_the_list_along_with_the_marker() {
    let marker = COMPONENTS_CSS
        .split_once("\n.theme-marker {\n")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body);
    assert!(
        marker.contains("overflow-anchor: none;"),
        "scroll anchoring lets go of the marker: {marker}"
    );
}
