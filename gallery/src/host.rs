//! The gallery's host pieces: the section frame, an element row, a specimen with its caption,
//! the look (theme and mode) the page was opened with, and the small parts every specimen reuses.

use dioxus::prelude::*;
use orangui::{NavCtaIcon, ThemeConfig, icons};

/// The six sections, in page order: the anchor, the title and the line under the title.
pub(crate) const SECTIONS: [(&str, &str, &str); 6] = [
    (
        "header-nav",
        "Header and nav, footer",
        "The header and its line, the hamburger, plain links, icon squares, the search field and the footer, as a host builds them. Hover and Tab on any of them: the states are live. In the renders, the cells marked forced show the state held on.",
    ),
    ("buttons-chips", "Buttons and chips", "Not built yet."),
    ("inputs-popouts", "Inputs and popouts", "Not built yet."),
    ("drawers-dialogs", "Drawers and dialogs", "Not built yet."),
    ("lists", "Lists", "Not built yet."),
    (
        "settings-toasts",
        "Settings rows, toasts, hints, theme picker, Font option",
        "Not built yet.",
    ),
];

/// Light or dark, as the query names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColorMode {
    Dark,
    Light,
}

impl ColorMode {
    /// The query's word for the mode.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// The theme and mode the page was opened with: every frame and link carries them on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
    pub(crate) theme: String,
    pub(crate) mode: ColorMode,
}

impl Look {
    /// The look the query names, `gruvbox` dark by default.
    pub(crate) fn from_query() -> Self {
        Self {
            theme: query("theme").unwrap_or_else(|| "gruvbox".to_owned()),
            mode: if query("mode").is_some_and(|m| m == "light") {
                ColorMode::Light
            } else {
                ColorMode::Dark
            },
        }
    }

    /// The kit's config for this look.
    pub(crate) fn config(&self) -> ThemeConfig {
        ThemeConfig {
            name: self.theme.clone(),
            is_dark: self.mode == ColorMode::Dark,
        }
        .resolve()
    }

    /// The query string that carries the look on.
    pub(crate) fn query_string(&self) -> String {
        format!("theme={}&mode={}", self.theme, self.mode.as_str())
    }
}

/// The nav cases the page's frames draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavCase {
    Bar,
    Panel,
    PanelOpen,
    Drawer,
    DrawerOpen,
}

impl NavCase {
    /// The case's word in the `frame` query.
    pub(crate) fn slug(self) -> &'static str {
        match self {
            Self::Bar => "bar",
            Self::Panel => "panel",
            Self::PanelOpen => "panel-open",
            Self::Drawer => "drawer",
            Self::DrawerOpen => "drawer-open",
        }
    }

    /// The case a `frame` query names.
    pub(crate) fn parse(slug: &str) -> Option<Self> {
        [
            Self::Bar,
            Self::Panel,
            Self::PanelOpen,
            Self::Drawer,
            Self::DrawerOpen,
        ]
        .into_iter()
        .find(|case| case.slug() == slug)
    }

    /// Whether the case starts with its menu open.
    pub(crate) fn opens(self) -> bool {
        matches!(self, Self::PanelOpen | Self::DrawerOpen)
    }

    /// Whether the hamburger opens the side drawer rather than the drop panel.
    pub(crate) fn drawer(self) -> bool {
        matches!(self, Self::Drawer | Self::DrawerOpen)
    }
}

/// The page's query string without its `?`, empty off the browser.
#[cfg(target_arch = "wasm32")]
fn raw_query() -> String {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default()
        .trim_start_matches('?')
        .to_owned()
}

/// The page's query string without its `?`, empty off the browser.
#[cfg(not(target_arch = "wasm32"))]
fn raw_query() -> String {
    String::new()
}

/// The value of `key` in the page's query string.
pub(crate) fn query(key: &str) -> Option<String> {
    raw_query()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_owned())
}

/// Section `n` (counted from 0): its anchored heading and lede from [`SECTIONS`], then its rows.
#[component]
pub(crate) fn Section(n: usize, children: Element) -> Element {
    let (id, title, lede) = SECTIONS.get(n).copied().unwrap_or_default();
    rsx! {
        section { class: "gallery-section", id,
            h2 { "{n + 1} {title}" }
            p { class: "gallery-lede", "{lede}" }
            {children}
        }
    }
}

/// One element with all its states side by side.
#[component]
pub(crate) fn Row(title: &'static str, id: Option<&'static str>, children: Element) -> Element {
    rsx! {
        div { class: "element-row", id,
            h3 { "{title}" }
            div { class: "specimens", {children} }
        }
    }
}

/// One state of one element with its plain caption.
///
/// - `force` names a pseudo state (hover, focus, active) the renders hold on the element
///   inside, found by `target` (a selector, the first link, button or field by default).
/// - `bare` drops the stage's padding and edge, for a frame.
/// - `bleed` runs the stage out to the window's edges, for the header and footer lines.
#[component]
pub(crate) fn Specimen(
    caption: &'static str,
    id: Option<&'static str>,
    force: Option<&'static str>,
    target: Option<&'static str>,
    #[props(default)] bare: bool,
    #[props(default)] bleed: bool,
    children: Element,
) -> Element {
    let class = match (bleed, bare) {
        (true, _) => "specimen specimen-bleed",
        (false, true) => "specimen specimen-bare",
        (false, false) => "specimen",
    };
    rsx! {
        figure { class, id,
            div { class: "specimen-stage", "data-force": force, "data-target": target, {children} }
            figcaption { class: "specimen-caption", "{caption}" }
        }
    }
}

/// A nav case in a page of its own, at a phone's width or the column's, so it folds whatever the
/// window is. The look rides along in the frame's address.
#[component]
pub(crate) fn FrameSpecimen(
    caption: &'static str,
    case: NavCase,
    height: u32,
    force: Option<&'static str>,
) -> Element {
    let look = use_context::<Look>();
    let query_string = look.query_string();
    rsx! {
        Specimen { caption, bare: true, force, target: ".nav-toggle",
            iframe {
                title: caption,
                src: "?frame={case.slug()}&{query_string}",
                height: "{height}",
            }
        }
    }
}

/// A link that goes nowhere, so a click in the gallery leaves the page where it is. `current`
/// marks it as the page on view; `class` adds to the link's own.
#[component]
pub(crate) fn StayLink(
    #[props(default)] current: bool,
    class: Option<&'static str>,
    children: Element,
) -> Element {
    // No class attribute at all on a bare link, which is how a host's plain link rule finds it.
    let class = match (current, class) {
        (true, Some(extra)) => Some(format!("active {extra}")),
        (true, None) => Some("active".to_owned()),
        (false, extra) => extra.map(str::to_owned),
    };
    rsx! {
        a {
            class,
            href: "#",
            "aria-current": current.then_some("page"),
            onclick: |event| event.prevent_default(),
            {children}
        }
    }
}

/// The GitHub icon square, the one the nav and the footer carry.
#[component]
pub(crate) fn GithubIcon() -> Element {
    rsx! {
        NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
    }
}

/// `children` under a themed wrapper of its own, in `mode`, whatever the page is in: for a
/// state set beside the same state in the other mode.
#[component]
pub(crate) fn Themed(mode: ColorMode, children: Element) -> Element {
    let look = use_context::<Look>();
    let class = Look {
        theme: look.theme,
        mode,
    }
    .config()
    .css_class();
    rsx! {
        div { class: "theme-wrapper themed-cell {class}", {children} }
    }
}
