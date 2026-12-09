//! The kit gallery: every state of every orangui element on one page, drawn by the real
//! components with the kit's own sheets and nothing else. One section per element group, each
//! anchored, and `?section=N` shows one alone. `?theme=gruvbox&mode=dark|light` sets the theme
//! through the kit's `ThemeConfig`, and `?frame=...` draws one nav case on its own for the
//! page's frames. Run it with `dx serve --platform web --port 8099` from this folder.

use dioxus::prelude::*;
use orangui::{
    APP_CSS, COMPONENTS_CSS, FontFaces, NAV_GLIDE_JS, SITE_CSS, THEMES_CSS, ThemeConfig,
};

mod header_nav;
mod host;

use host::{SECTIONS, query};

/// The gallery's own layout, over the kit's sheets.
const GALLERY_CSS: &str = include_str!("../assets/gallery.css");

fn main() {
    dioxus::launch(App);
}

/// The theme and mode the query names, `gruvbox` dark by default.
fn queried_theme() -> ThemeConfig {
    ThemeConfig {
        name: query("theme").unwrap_or_else(|| "gruvbox".to_owned()),
        is_dark: query("mode").is_none_or(|m| m != "light"),
    }
    .resolve()
}

#[component]
fn App() -> Element {
    let theme = use_signal(queried_theme);
    let css_class = theme.read().css_class();
    let frame = query("frame");
    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        FontFaces {}
        document::Style { {THEMES_CSS} }
        document::Style { {COMPONENTS_CSS} }
        document::Style { {SITE_CSS} }
        // The apps' sheet too: the inputs, hints and settings rows are styled there.
        document::Style { {APP_CSS} }
        document::Style { {GALLERY_CSS} }
        document::Script { {NAV_GLIDE_JS} }
        if let Some(frame) = frame {
            div { class: "theme-wrapper frame-page {css_class}",
                header_nav::NavFrame { case: frame, theme }
            }
        } else {
            div { class: "theme-wrapper {css_class}", Gallery { theme } }
        }
    }
}

/// The page: the index of sections, then the sections, or the one `?section=N` names.
#[component]
fn Gallery(theme: Signal<ThemeConfig>) -> Element {
    let only: Option<usize> = query("section").and_then(|s| s.parse().ok());
    let shown = |n: usize| only.is_none_or(|o| o == n);
    let name = theme.read().name.clone();
    let mode = if theme.read().is_dark {
        "dark"
    } else {
        "light"
    };
    rsx! {
        nav { class: "gallery-index",
            for (n, (id, title)) in SECTIONS.iter().enumerate() {
                a { key: "{id}", href: "?section={n + 1}&theme={name}&mode={mode}#{id}", "{n + 1} {title}" }
            }
            a { href: "?theme={name}&mode={mode}", "all" }
        }
        if shown(1) {
            header_nav::HeaderNav { theme: name.clone(), mode: mode.to_owned() }
        }
        for (n, (id, title)) in SECTIONS.iter().enumerate().skip(1) {
            if shown(n + 1) {
                section { key: "{id}", class: "gallery-section", id: "{id}",
                    h2 { "{title}" }
                    p { class: "gallery-lede", "Not built yet." }
                }
            }
        }
    }
}
