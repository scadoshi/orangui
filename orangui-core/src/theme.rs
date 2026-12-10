//! A theme: a name from [`ALLOWED_THEMES`] and a light or dark mode, mapped to
//! the class the host puts on its themed element. The themes in
//! [`DARK_ONLY_THEMES`] have no light mode and draw dark in either. The palettes themselves are
//! in orangui's `assets/themes.css`, which a test there holds to this list; a host that persists a user's theme elsewhere (a
//! server, a settings store) keeps its own copy of this list and checks it
//! against this one in a test.

use serde::{Deserialize, Serialize};

/// The theme slugs orangui's `assets/themes.css` defines, alphabetical, each with a
/// `-dark` block and, unless it is one of [`DARK_ONLY_THEMES`], a `-light` one.
pub const ALLOWED_THEMES: &[&str] = &[
    "achromatopsia",
    "ayu",
    "catppuccin",
    "deuteranopia",
    "dracula",
    "everforest",
    "github",
    "github-high-contrast",
    "gruvbox",
    "kanagawa",
    "kanagawa-dragon",
    "matte-black",
    "miasma",
    "monokai-pro-ristretto",
    "neovim",
    "nord",
    "one-dark",
    "osaka-jade",
    "protanopia",
    "rose-pine",
    "solarized",
    "tokyo-night",
    "tritanopia",
    "vantablack",
    "vscode",
];

/// A section of the theme pickers: a label and the themes under it,
/// alphabetical. The sections sort by look, warm to cool to neutral, so
/// someone who has never heard of a theme finds one by the color they want.
/// Variants of one family sit wherever their own look puts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThemeGroup {
    /// The section's heading.
    pub label: &'static str,
    /// The slugs under it, alphabetical.
    pub themes: &'static [&'static str],
}

/// Every allowed theme, once, in the order the pickers show them.
pub const THEME_GROUPS: &[ThemeGroup] = &[
    ThemeGroup {
        label: "Warm & earthy",
        themes: &[
            "gruvbox",
            "kanagawa-dragon",
            "miasma",
            "monokai-pro-ristretto",
        ],
    },
    ThemeGroup {
        label: "Cool & blue",
        themes: &["ayu", "github", "neovim", "nord", "solarized"],
    },
    ThemeGroup {
        label: "Green & teal",
        themes: &["everforest", "osaka-jade"],
    },
    ThemeGroup {
        label: "Purple & pink",
        themes: &[
            "catppuccin",
            "dracula",
            "kanagawa",
            "rose-pine",
            "tokyo-night",
        ],
    },
    ThemeGroup {
        label: "Black & gray",
        themes: &["matte-black", "one-dark", "vantablack", "vscode"],
    },
    ThemeGroup {
        label: "High contrast & color blind",
        themes: &[
            "achromatopsia",
            "deuteranopia",
            "github-high-contrast",
            "protanopia",
            "tritanopia",
        ],
    },
];

/// Retired slugs, ones [`ALLOWED_THEMES`] does not list, each mapped to the
/// theme its users move to: a renamed theme to its new slug, a removed one to the
/// closest look. A host that stores slugs applies the same map and checks it
/// against this one in a test.
pub const RETIRED_THEMES: &[(&str, &str)] = &[
    ("ristretto", "monokai-pro-ristretto"),
    ("visual-studio", "vscode"),
];

/// The listed slug a stored one stands for: itself when still listed, its
/// replacement when retired, `None` when it names no theme.
#[must_use]
pub fn current_theme(slug: &str) -> Option<&'static str> {
    let slug = RETIRED_THEMES
        .iter()
        .find(|(from, _)| *from == slug)
        .map_or(slug, |(_, to)| *to);
    ALLOWED_THEMES.iter().copied().find(|t| *t == slug)
}

/// The themes with a dark palette and no light one, alphabetical. Everything that
/// offers, stores or draws a mode asks [`is_dark_only`], so the list is read here alone.
pub const DARK_ONLY_THEMES: &[&str] = &[
    "matte-black",
    "miasma",
    "monokai-pro-ristretto",
    "nord",
    "vantablack",
];

/// Whether the theme `slug` stands for has no light mode. A retired slug answers for its
/// replacement, and one that names no theme has both modes, as the default theme it falls
/// back to does.
#[must_use]
pub fn is_dark_only(slug: &str) -> bool {
    current_theme(slug).is_some_and(|listed| DARK_ONLY_THEMES.contains(&listed))
}

/// Every theme class `assets/themes.css` defines, in [`ALLOWED_THEMES`]' order, a theme's
/// dark class before its light one.
#[must_use]
pub fn theme_classes() -> Vec<String> {
    ALLOWED_THEMES
        .iter()
        .flat_map(|slug| {
            let modes: &[&str] = if is_dark_only(slug) {
                &["dark"]
            } else {
                &["dark", "light"]
            };
            modes.iter().map(move |mode| format!("theme-{slug}-{mode}"))
        })
        .collect()
}

/// The themes with palettes adjusted for color-vision deficiency. Every theme
/// picker groups these in their own section at the bottom, so the list lives
/// here once.
pub const COLORBLIND_THEMES: &[&str] =
    &["protanopia", "deuteranopia", "tritanopia", "achromatopsia"];

/// Human-readable label for a theme slug: title-cased words, with the
/// accents and brand casings that title-casing cannot produce special-cased.
#[must_use]
pub fn display_theme_name(slug: &str) -> String {
    match slug {
        "rose-pine" => return "Rosé Pine".to_string(),
        "vscode" => return "VS Code".to_string(),
        "github" => return "GitHub".to_string(),
        "github-high-contrast" => return "GitHub High Contrast".to_string(),
        _ => {}
    }
    slug.split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The theme a host displays. Serializable so a host can keep the last pick
/// in local storage and theme its first paint before anything else loads.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Theme identifier, one of [`ALLOWED_THEMES`].
    pub name: String,
    /// Whether dark mode is active. A theme with no light mode draws dark
    /// whatever this holds (see [`ThemeConfig::in_supported_mode`]).
    pub is_dark: bool,
}

impl ThemeConfig {
    /// The class to put on the themed element: `theme-{name}-{dark|light}`,
    /// always `dark` for a theme with no light mode, so the class is one
    /// `assets/themes.css` defines.
    #[must_use]
    pub fn css_class(&self) -> String {
        let mode = if self.is_dark || self.is_dark_only() {
            "dark"
        } else {
            "light"
        };
        format!("theme-{}-{}", self.name, mode)
    }

    /// Whether this theme has no light mode (see [`is_dark_only`]).
    #[must_use]
    pub fn is_dark_only(&self) -> bool {
        is_dark_only(&self.name)
    }

    /// This theme in a mode it has: dark when it has no light mode, else as it is.
    #[must_use]
    pub fn in_supported_mode(self) -> Self {
        let is_dark = self.is_dark || self.is_dark_only();
        Self { is_dark, ..self }
    }

    /// This theme under its listed slug (see [`current_theme`]), in a mode it
    /// has. A slug that names no theme, a cut one included, falls back to the
    /// default theme in the same mode, so a stored pick never puts a class
    /// with no palette on the page and a light pick stays light. A stored
    /// light pick of a theme with no light mode reads as that theme in dark.
    #[must_use]
    pub fn resolve(self) -> Self {
        let name = current_theme(&self.name)
            .unwrap_or(DEFAULT_THEME)
            .to_string();
        Self { name, ..self }.in_supported_mode()
    }
}

/// The theme a host shows when nothing is stored, and the one a stored slug
/// that names no theme falls back to.
pub const DEFAULT_THEME: &str = "gruvbox";

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: DEFAULT_THEME.to_string(),
            is_dark: true,
        }
    }
}

/// One section of the theme pickers as a search leaves it: its label and the themes under it
/// that match, in the order the pickers show them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FoundGroup {
    /// The section's heading.
    pub label: &'static str,
    /// The slugs under it that match, never empty.
    pub themes: Vec<&'static str>,
}

/// The pickers' sections and themes that match `query`, in the order the pickers show them: a
/// theme matches when its name or slug holds the query, and every theme in a section matches
/// when the section's label does, so `blue` finds the cool themes. Case and the spaces around the
/// query don't count. An empty query matches everything. Sections with no match are left out.
#[must_use]
pub fn filter_theme_groups(query: &str) -> Vec<FoundGroup> {
    let query = query.trim().to_lowercase();
    let holds = |text: &str| text.to_lowercase().contains(&query);
    THEME_GROUPS
        .iter()
        .filter_map(|group| {
            let whole = holds(group.label);
            let themes: Vec<&'static str> = group
                .themes
                .iter()
                .copied()
                .filter(|slug| {
                    whole
                        || holds(slug)
                        || holds(&slug.replace('-', " "))
                        || holds(&display_theme_name(slug))
                })
                .collect();
            (!themes.is_empty()).then_some(FoundGroup {
                label: group.label,
                themes,
            })
        })
        .collect()
}

/// The theme a search lands on first, the one Enter applies: the first match as drawn.
#[must_use]
pub fn top_theme(found: &[FoundGroup]) -> Option<&'static str> {
    found
        .first()
        .and_then(|group| group.themes.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_search_finds_every_theme_in_its_section() {
        let found = filter_theme_groups("  ");
        assert_eq!(found.len(), THEME_GROUPS.len());
        for (got, want) in found.iter().zip(THEME_GROUPS) {
            assert_eq!(got.label, want.label);
            assert_eq!(got.themes, want.themes);
        }
    }

    #[test]
    fn a_search_finds_a_theme_by_name_in_any_case() {
        let found = filter_theme_groups(" NoRd ");
        assert_eq!(
            found,
            vec![FoundGroup {
                label: "Cool & blue",
                themes: vec!["nord"],
            }]
        );
        assert_eq!(top_theme(&found), Some("nord"));
    }

    #[test]
    fn a_search_finds_a_theme_by_its_shown_name_or_its_slug() {
        let shown = filter_theme_groups("rosé");
        assert_eq!(top_theme(&shown), Some("rose-pine"), "{shown:?}");
        let slug = filter_theme_groups("rose");
        assert_eq!(top_theme(&slug), Some("rose-pine"), "{slug:?}");
        let spaced = filter_theme_groups("tokyo night");
        assert_eq!(top_theme(&spaced), Some("tokyo-night"), "{spaced:?}");
        let spaced = filter_theme_groups("one dark");
        assert_eq!(top_theme(&spaced), Some("one-dark"), "{spaced:?}");
    }

    #[test]
    fn a_search_for_a_color_finds_its_whole_section() {
        let found = filter_theme_groups("blue");
        let cool = THEME_GROUPS
            .iter()
            .find(|g| g.label == "Cool & blue")
            .map(|g| g.themes.to_vec());
        assert_eq!(found.first().map(|g| g.themes.clone()), cool);
        assert_eq!(top_theme(&found), cool.and_then(|t| t.first().copied()));
    }

    #[test]
    fn a_search_with_no_match_finds_nothing() {
        let found = filter_theme_groups("zzqx");
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(top_theme(&found), None);
    }

    #[test]
    fn every_retired_theme_is_unlisted_and_moves_to_a_listed_one() {
        for (from, to) in RETIRED_THEMES {
            assert!(
                !ALLOWED_THEMES.contains(from),
                "{from} is retired but listed"
            );
            assert!(ALLOWED_THEMES.contains(to), "{from} moves to unlisted {to}");
        }
    }

    #[test]
    fn a_stored_slug_resolves_to_a_listed_theme() {
        assert_eq!(current_theme("nord"), Some("nord"));
        assert_eq!(current_theme("visual-studio"), Some("vscode"));
        assert_eq!(current_theme("ristretto"), Some("monokai-pro-ristretto"));
        assert_eq!(current_theme("no-such-theme"), None);

        let stored = ThemeConfig {
            name: "visual-studio".to_string(),
            is_dark: false,
        };
        assert_eq!(stored.resolve().css_class(), "theme-vscode-light");
    }

    /// The themes cut from the list.
    const CUT: [&str; 25] = [
        "bluloco",
        "darcula",
        "docs-rs",
        "eclipse",
        "ethereal",
        "flexoki",
        "hackerman",
        "material",
        "melange",
        "modus",
        "monokai",
        "monokai-pro",
        "monokai-pro-machine",
        "monokai-pro-octagon",
        "monokai-pro-spectrum",
        "night-owl",
        "nightfox",
        "oxocarbon",
        "poimandres",
        "powershell",
        "rustbox",
        "synthwave-84",
        "terafox",
        "xcode",
        "zenburn",
    ];

    #[test]
    fn a_saved_cut_theme_falls_back_to_gruvbox_in_its_own_mode() {
        assert_eq!(ALLOWED_THEMES.len(), 25, "25 families");
        for slug in CUT {
            assert!(!ALLOWED_THEMES.contains(&slug), "{slug} is cut");
            assert_eq!(current_theme(slug), None, "{slug}");
            for is_dark in [true, false] {
                let stored = ThemeConfig {
                    name: slug.to_string(),
                    is_dark,
                };
                let mode = if is_dark { "dark" } else { "light" };
                assert_eq!(
                    stored.resolve().css_class(),
                    format!("theme-gruvbox-{mode}"),
                    "{slug}"
                );
            }
        }
    }

    #[test]
    fn theme_names_title_case_and_keep_brand_spellings() {
        assert_eq!(display_theme_name("tokyo-night"), "Tokyo Night");
        assert_eq!(display_theme_name("gruvbox"), "Gruvbox");
        assert_eq!(display_theme_name("rose-pine"), "Rosé Pine");
        assert_eq!(display_theme_name("vscode"), "VS Code");
        assert_eq!(
            display_theme_name("github-high-contrast"),
            "GitHub High Contrast"
        );
        assert_eq!(
            display_theme_name("monokai-pro-ristretto"),
            "Monokai Pro Ristretto"
        );
        assert_eq!(display_theme_name("kanagawa-dragon"), "Kanagawa Dragon");
    }

    #[test]
    fn every_theme_sits_in_exactly_one_group() {
        let mut seen: Vec<&str> = Vec::new();
        for group in THEME_GROUPS {
            for slug in group.themes {
                assert!(ALLOWED_THEMES.contains(slug), "{slug}");
                assert!(!seen.contains(slug), "{slug} is in two groups");
                seen.push(slug);
            }
        }
        assert_eq!(seen.len(), ALLOWED_THEMES.len());
    }

    #[test]
    fn no_group_holds_fewer_than_two_themes() {
        for group in THEME_GROUPS {
            assert!(
                group.themes.len() >= 2,
                "{} holds {:?}",
                group.label,
                group.themes
            );
        }
    }

    #[test]
    fn groups_are_alphabetical_inside() {
        for group in THEME_GROUPS {
            let mut sorted = group.themes.to_vec();
            sorted.sort_unstable();
            assert_eq!(sorted, group.themes, "{}", group.label);
        }
    }

    #[test]
    fn the_colorblind_themes_share_the_last_group() {
        for slug in COLORBLIND_THEMES {
            assert!(
                THEME_GROUPS.last().is_some_and(|g| g.themes.contains(slug)),
                "{slug}"
            );
        }
    }

    #[test]
    fn every_colorblind_theme_is_allowed() {
        for slug in COLORBLIND_THEMES {
            assert!(ALLOWED_THEMES.contains(slug), "{slug}");
        }
    }

    #[test]
    fn every_allowed_theme_has_a_non_empty_label() {
        for slug in ALLOWED_THEMES {
            assert!(!display_theme_name(slug).is_empty(), "{slug}");
        }
    }

    #[test]
    fn allowed_themes_are_alphabetical() {
        let mut sorted = ALLOWED_THEMES.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, ALLOWED_THEMES);
    }

    #[test]
    fn default_is_gruvbox_dark() {
        let theme = ThemeConfig::default();
        assert_eq!(theme.name, "gruvbox");
        assert!(theme.is_dark);
        assert_eq!(theme.css_class(), "theme-gruvbox-dark");
    }

    #[test]
    fn light_mode_class() {
        let theme = ThemeConfig {
            name: "github".to_string(),
            is_dark: false,
        };
        assert_eq!(theme.css_class(), "theme-github-light");
    }

    #[test]
    fn five_themes_are_dark_only_and_osaka_jade_keeps_both_modes() {
        assert_eq!(
            DARK_ONLY_THEMES,
            [
                "matte-black",
                "miasma",
                "monokai-pro-ristretto",
                "nord",
                "vantablack"
            ]
        );
        for slug in DARK_ONLY_THEMES {
            assert!(ALLOWED_THEMES.contains(slug), "{slug}");
            assert!(is_dark_only(slug), "{slug}");
        }
        assert!(!is_dark_only("osaka-jade"));
        assert!(!is_dark_only("gruvbox"));
        assert!(!is_dark_only("no-such-theme"));
        assert!(
            is_dark_only("ristretto"),
            "a retired slug answers for its replacement"
        );
    }

    #[test]
    fn a_stored_light_pick_of_a_dark_only_theme_reads_as_that_theme_in_dark() {
        for slug in DARK_ONLY_THEMES {
            let stored = ThemeConfig {
                name: (*slug).to_string(),
                is_dark: false,
            };
            assert_eq!(
                stored.css_class(),
                format!("theme-{slug}-dark"),
                "the class is a defined one before any resolve"
            );
            let read = stored.resolve();
            assert_eq!(read.name, *slug);
            assert!(read.is_dark, "{slug}");
        }
        let retired = ThemeConfig {
            name: "ristretto".to_string(),
            is_dark: false,
        };
        assert_eq!(
            retired.resolve().css_class(),
            "theme-monokai-pro-ristretto-dark"
        );
        let jade = ThemeConfig {
            name: "osaka-jade".to_string(),
            is_dark: false,
        };
        assert_eq!(jade.resolve().css_class(), "theme-osaka-jade-light");
    }

    #[test]
    fn a_theme_has_a_light_class_unless_it_is_dark_only() {
        let classes = theme_classes();
        assert_eq!(
            classes.len(),
            ALLOWED_THEMES.len() * 2 - DARK_ONLY_THEMES.len()
        );
        for slug in ALLOWED_THEMES {
            assert!(classes.contains(&format!("theme-{slug}-dark")), "{slug}");
            assert_eq!(
                classes.contains(&format!("theme-{slug}-light")),
                !is_dark_only(slug),
                "{slug}"
            );
        }
    }
}
