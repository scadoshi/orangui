//! Section 1: the header and nav, the plain links, the icon squares, the search field and the
//! footer. One row per element, every state a cell with a plain caption.

use dioxus::prelude::*;
use orangui::icons::{self, ExternalArrow};
use orangui::{NavBar, NavFold, TextInput, ThemePicker};

use crate::host::{
    ColorMode, FrameSpecimen, GithubIcon, Look, NavCase, Row, Section, Specimen, StayLink, Themed,
};

/// The nav the page and its frames draw, one case each. The window's width, or the frame's,
/// decides whether the bar folds.
#[component]
pub(crate) fn NavFrame(case: NavCase) -> Element {
    let open = use_signal(|| case.opens());
    let fold = if case.drawer() {
        NavFold::Drawer
    } else {
        NavFold::Panel
    };
    let config = use_context::<Look>().config();
    let theme = use_signal(|| config);
    let theme_open = use_signal(|| false);
    rsx! {
        NavBar {
            open,
            fold,
            brand: rsx! {
                StayLink { class: "nav-brand", "orangui" }
            },
            links: rsx! {
                li {
                    StayLink { "Projects" }
                }
                li {
                    StayLink { current: true, "Changelog" }
                }
                if !case.drawer() {
                    li { class: "nav-cta-item",
                        GithubIcon {}
                    }
                }
            },
            persistent: rsx! {
                GithubIcon {}
            },
            trailing: rsx! {
                if case.drawer() {
                    GithubIcon {}
                }
                ThemePicker { theme, open: theme_open }
            },
        }
    }
}

/// A one-link nav list, for the states of a plain link.
#[component]
fn LinkCell(current: bool) -> Element {
    rsx! {
        ul { class: "nav-links",
            li {
                StayLink { current, if current { "Changelog" } else { "Projects" } }
            }
        }
    }
}

/// The icon square the nav draws for the page on view: the same link marked current.
#[component]
fn CurrentIconSquare() -> Element {
    rsx! {
        ul { class: "nav-links",
            li {
                StayLink { current: true, class: "nav-cta nav-cta-icon",
                    svg { view_box: "0 0 24 24", "aria-hidden": "true", path { d: icons::GITHUB } }
                }
            }
        }
    }
}

/// An icon square on its own in the nav's list.
#[component]
fn SquareCell() -> Element {
    rsx! {
        ul { class: "nav-links",
            li {
                GithubIcon {}
            }
        }
    }
}

/// The palette icon square that opens the theme list.
#[component]
fn ThemeSquare() -> Element {
    let config = use_context::<Look>().config();
    let theme = use_signal(|| config);
    rsx! {
        ThemePicker { theme }
    }
}

/// A search field holding `text`, with the clear x the kit puts beside it.
#[component]
fn SearchField(text: &'static str) -> Element {
    let value = use_signal(|| text.to_owned());
    rsx! {
        TextInput { value, placeholder: "Search", on_clear: |()| {} }
    }
}

/// Section 1 of the gallery.
#[component]
pub(crate) fn HeaderNav() -> Element {
    rsx! {
        Section { n: 0,
            Row { title: "Header", id: "row-header",
                Specimen {
                    caption: "Window wide, with the line under it. Below 960 wide it is the hamburger bar.",
                    bleed: true,
                    div { class: "header-host",
                        NavFrame { case: NavCase::Bar }
                    }
                }
            }
            Row { title: "Hamburger", id: "row-hamburger",
                FrameSpecimen { caption: "Shut", case: NavCase::Panel, height: 64 }
                FrameSpecimen { caption: "Hover (forced)", case: NavCase::Panel, height: 64, force: "hover" }
                FrameSpecimen { caption: "Keyboard focus (forced)", case: NavCase::Panel, height: 64, force: "focus-visible" }
                FrameSpecimen { caption: "Pressed (forced)", case: NavCase::Panel, height: 64, force: "active" }
                FrameSpecimen { caption: "Open, the panel drops from the bar", case: NavCase::PanelOpen, height: 380 }
                FrameSpecimen { caption: "Open, the side drawer", case: NavCase::DrawerOpen, height: 520 }
            }
            Row { title: "Plain links", id: "row-links",
                Specimen { caption: "Rest",
                    LinkCell { current: false }
                }
                Specimen { caption: "Hover (forced)", force: "hover",
                    LinkCell { current: false }
                }
                Specimen { caption: "Keyboard focus (forced)", force: "focus-visible",
                    LinkCell { current: false }
                }
                Specimen { caption: "Pressed (forced)", force: "active",
                    LinkCell { current: false }
                }
                Specimen { caption: "The page you are on",
                    LinkCell { current: true }
                }
                Specimen { caption: "The page you are on, hover (forced)", force: "hover",
                    LinkCell { current: true }
                }
                Specimen { caption: "Hover (forced), dark theme", force: "hover",
                    Themed { mode: ColorMode::Dark,
                        LinkCell { current: false }
                    }
                }
                Specimen { caption: "Hover (forced), light theme: the fill is not visible, kit finding",
                    force: "hover",
                    Themed { mode: ColorMode::Light,
                        LinkCell { current: false }
                    }
                }
                Specimen { caption: "The page you are on, dark theme",
                    Themed { mode: ColorMode::Dark,
                        LinkCell { current: true }
                    }
                }
                Specimen { caption: "The page you are on, light theme: the fill is not visible, kit finding",
                    Themed { mode: ColorMode::Light,
                        LinkCell { current: true }
                    }
                }
            }
            Row { title: "Icon squares", id: "row-icons",
                Specimen { caption: "Rest",
                    SquareCell {}
                }
                Specimen { caption: "Hover (forced)", force: "hover",
                    SquareCell {}
                }
                Specimen { caption: "Keyboard focus (forced)", force: "focus-visible",
                    SquareCell {}
                }
                Specimen { caption: "Pressed (forced)", force: "active",
                    SquareCell {}
                }
                Specimen { caption: "The page you are on: not lit yet, kit gap",
                    CurrentIconSquare {}
                }
                Specimen { caption: "Theme button, rest",
                    ThemeSquare {}
                }
                Specimen { caption: "Theme button, hover (forced)", force: "hover",
                    ThemeSquare {}
                }
                Specimen { caption: "Theme button, keyboard focus (forced)", force: "focus-visible",
                    ThemeSquare {}
                }
            }
            Row { title: "Search field and clear x", id: "row-search",
                Specimen { caption: "Empty. The kit has no glass; the clear x is hidden",
                    SearchField { text: "" }
                }
                Specimen { caption: "Empty, hover (forced)", force: "hover", target: "input",
                    SearchField { text: "" }
                }
                Specimen { caption: "Empty, focused (forced)", force: "focus", target: "input",
                    SearchField { text: "" }
                }
                Specimen { caption: "With text: the clear x shows",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "With text, focused (forced)", force: "focus", target: "input",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, hover (forced)", force: "hover", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, keyboard focus (forced)", force: "focus-visible", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, pressed (forced)", force: "active", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
            }
            Row { title: "Footer link", id: "row-footer-link",
                Specimen { caption: "Rest",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Hover (forced)", force: "hover",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Keyboard focus (forced)", force: "focus-visible",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Pressed (forced)", force: "active",
                    StayLink { "Contribute" }
                }
            }
            Row { title: "Footer", id: "row-footer",
                Specimen {
                    caption: "Window wide, with the line above it: copyright, icon square, plain link, note",
                    bleed: true,
                    footer { class: "site-footer",
                        div { class: "footer-row",
                            p { class: "footer-copy", "\u{00a9} 2026 Scotty Fermo" }
                            div { class: "footer-links",
                                GithubIcon {}
                                StayLink { "Contribute" }
                            }
                        }
                        p { class: "site-footer-note",
                            StayLink { "This site" ExternalArrow {} }
                            " is Rust, compiled to WebAssembly with Dioxus."
                        }
                    }
                }
            }
        }
    }
}
