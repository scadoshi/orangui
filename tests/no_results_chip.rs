//! The kit owns the read-only no-results chip, `.chip-unselected`. The theme search's "No themes
//! match" is a plain muted line under the field instead (house rules: labels are not chips).

const COMPONENTS: &str = include_str!("../assets/components.css");
const THEME_SEARCH: &str = include_str!("../src/theme_search.rs");

#[test]
fn the_kit_owns_the_no_results_chip() {
    let rule = COMPONENTS
        .split_once("\n.chip-unselected {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    for declaration in [
        "display: inline-block;",
        "padding: var(--space-1) var(--space-2);",
        "background-color: color-mix(in srgb, var(--text-primary) var(--gray-rest), transparent);",
        "border: 1px solid transparent;",
        "border-radius: var(--chip-radius);",
        "font-size: 0.75rem;",
        "color: var(--text-primary);",
    ] {
        assert!(rule.contains(declaration), "{declaration} in {rule:?}");
    }
}

#[test]
fn no_themes_match_is_a_plain_line() {
    assert!(
        THEME_SEARCH.contains("p { class: \"theme-search-empty\", \"No themes match\" }"),
        "the theme search's empty line is plain text"
    );
    assert!(!THEME_SEARCH.contains("chip-unselected"), "not a chip");
}
