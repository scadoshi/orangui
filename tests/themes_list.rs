//! The list gate: `assets/themes.css` defines exactly the themes
//! [`orangui::ALLOWED_THEMES`] lists, a dark block each and a light one unless
//! the theme is dark only, and no palette for a retired one.

const CSS: &str = include_str!("../assets/themes.css");

#[test]
fn every_retired_theme_has_no_palette() {
    for (from, _) in orangui::RETIRED_THEMES {
        assert!(
            !CSS.contains(&format!(".theme-{from}-dark")),
            "{from} is retired but still has a palette"
        );
    }
}

#[test]
fn every_theme_class_has_its_block_in_the_stylesheet() {
    for class in orangui::theme_classes() {
        let head = format!(".{class} {{");
        assert!(CSS.contains(&head), "{head} missing from themes.css");
    }
}

#[test]
fn a_dark_only_theme_has_no_light_block() {
    for slug in orangui::DARK_ONLY_THEMES {
        assert!(
            CSS.contains(&format!(".theme-{slug}-dark {{")),
            "{slug} keeps its dark block"
        );
        assert!(
            !CSS.contains(&format!("theme-{slug}-light")),
            "{slug} is dark only but themes.css still names its light class"
        );
    }
    assert!(CSS.contains(".theme-osaka-jade-light {"));
}

#[test]
fn every_stylesheet_theme_is_allowed() {
    for line in CSS.lines() {
        let Some(rest) = line.trim().strip_prefix(".theme-") else {
            continue;
        };
        let Some(slug) = rest
            .strip_suffix("-dark {")
            .or_else(|| rest.strip_suffix("-light {"))
        else {
            continue;
        };
        assert!(
            orangui::ALLOWED_THEMES.contains(&slug),
            "{slug} is in themes.css but not ALLOWED_THEMES"
        );
        let class = line.trim().trim_end_matches(" {").trim_start_matches('.');
        assert!(
            orangui::theme_classes().iter().any(|c| c == class),
            "{class} is in themes.css but is no theme's class"
        );
    }
}
