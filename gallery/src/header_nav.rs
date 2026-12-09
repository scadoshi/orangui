//! Section 1: the header and nav, the plain links, the icon squares, the search field and the
//! footer. One row per element, every state a cell with a plain caption.

use dioxus::prelude::*;
use orangui::icons::{self, ExternalArrow};
use orangui::{NavBar, NavFold, TextInput, ThemePicker};

use crate::host::{FrameSpecimen, GithubIcon, Look, NavCase, Row, Section, Specimen, StayLink};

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

/// A search field holding `text`, with the clear x the kit puts beside it. The text comes
/// back a moment after the x clears it, so the cell keeps matching its caption.
#[component]
fn SearchField(text: &'static str) -> Element {
    let mut value = use_signal(|| text.to_owned());
    rsx! {
        TextInput {
            value,
            placeholder: "Search",
            on_clear: move |()| {
                spawn(async move {
                    let mut wait = document::eval("setTimeout(() => dioxus.send(true), 1500);");
                    let _ = wait.recv::<bool>().await;
                    value.set(text.to_owned());
                });
            },
        }
    }
}

/// Section 1 of the gallery.
#[component]
pub(crate) fn HeaderNav() -> Element {
    rsx! {
        Section { n: 0,
            Row { title: "Header", id: "row-header",
                Specimen {
                    caption: "Window wide, with the line under it",
                    bleed: true,
                    div { class: "header-host",
                        NavFrame { case: NavCase::Bar }
                    }
                }
            }
            Row { title: "Hamburger", id: "row-hamburger",
                FrameSpecimen { caption: "Shut", case: NavCase::Panel, height: 61 }
                FrameSpecimen { caption: "Hover", case: NavCase::Panel, height: 61, force: "hover" }
                FrameSpecimen { caption: "Keyboard focus", case: NavCase::Panel, height: 61, force: "focus-visible" }
                FrameSpecimen { caption: "Pressed", case: NavCase::Panel, height: 61, force: "active" }
                FrameSpecimen { caption: "Open", case: NavCase::PanelOpen, height: 380 }
                FrameSpecimen { caption: "Open, row hover", case: NavCase::PanelOpen, height: 380, force: "hover", target: ".nav-links a" }
                FrameSpecimen { caption: "Open, side drawer", case: NavCase::DrawerOpen, height: 520 }
            }
            Row { title: "Plain links", id: "row-links",
                Specimen { caption: "Rest",
                    LinkCell { current: false }
                }
                Specimen { caption: "Hover", force: "hover",
                    LinkCell { current: false }
                }
                Specimen { caption: "Keyboard focus", force: "focus-visible",
                    LinkCell { current: false }
                }
                Specimen { caption: "Pressed", force: "active",
                    LinkCell { current: false }
                }
                Specimen { caption: "The page you are on",
                    LinkCell { current: true }
                }
                Specimen { caption: "The page you are on, hover", force: "hover",
                    LinkCell { current: true }
                }
            }
            Row { title: "Icon squares", id: "row-icons",
                Specimen { caption: "Rest",
                    SquareCell {}
                }
                Specimen { caption: "Hover", force: "hover",
                    SquareCell {}
                }
                Specimen { caption: "Keyboard focus", force: "focus-visible",
                    SquareCell {}
                }
                Specimen { caption: "Pressed", force: "active",
                    SquareCell {}
                }
                Specimen { caption: "The page you are on",
                    CurrentIconSquare {}
                }
                Specimen { caption: "Theme button, rest",
                    ThemeSquare {}
                }
                Specimen { caption: "Theme button, hover", force: "hover",
                    ThemeSquare {}
                }
                Specimen { caption: "Theme button, pressed", force: "active",
                    ThemeSquare {}
                }
                Specimen { caption: "Theme button, keyboard focus", force: "focus-visible",
                    ThemeSquare {}
                }
            }
            Row { title: "Search field and clear x", id: "row-search",
                Specimen { caption: "Empty",
                    SearchField { text: "" }
                }
                Specimen { caption: "Empty, hover", force: "hover", target: "input",
                    SearchField { text: "" }
                }
                Specimen { caption: "Empty, focus", force: "focus", target: "input",
                    SearchField { text: "" }
                }
                Specimen { caption: "With text",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "With text, focus", force: "focus", target: "input",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, hover", force: "hover", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, keyboard focus", force: "focus-visible", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
                Specimen { caption: "Clear x, pressed", force: "active", target: ".input-clear-btn",
                    SearchField { text: "gruvbox" }
                }
            }
            Row { title: "Footer link", id: "row-footer-link",
                Specimen { caption: "Rest",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Hover", force: "hover",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Keyboard focus", force: "focus-visible",
                    StayLink { "Contribute" }
                }
                Specimen { caption: "Pressed", force: "active",
                    StayLink { "Contribute" }
                }
            }
            Row { title: "Footer", id: "row-footer",
                Specimen {
                    caption: "Window wide, with the line above it",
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
