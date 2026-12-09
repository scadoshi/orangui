//! Section 1: the header and nav, the plain links, the icon squares, the search field and the
//! footer, each state beside its caption.

use dioxus::prelude::*;
use orangui::icons::{self, ExternalArrow};
use orangui::{NavBar, NavCtaIcon, NavFold, TextInput, ThemeConfig, ThemePicker};

use crate::host::{FrameSpecimen, Section, Specimen};

/// A link that goes nowhere, so a click in the gallery leaves the page where it is.
fn stay(event: &MouseEvent) {
    event.prevent_default();
}

/// The nav the page's frames draw, one case each: `bar` (the full bar), `panel` and
/// `panel-open` (the hamburger with the drop panel), `drawer` and `drawer-open` (the hamburger
/// with the side drawer). The width of the frame decides whether the bar folds.
#[component]
pub(crate) fn NavFrame(case: String, theme: Signal<ThemeConfig>) -> Element {
    let open = use_signal(|| case.ends_with("-open"));
    let drawer = case.starts_with("drawer");
    let fold = if drawer {
        NavFold::Drawer
    } else {
        NavFold::Panel
    };
    let theme_open = use_signal(|| false);
    rsx! {
        NavBar {
            open,
            fold,
            brand: rsx! {
                a { class: "nav-brand", href: "#", onclick: |e| stay(&e), "orangui" }
            },
            links: rsx! {
                li {
                    a { href: "#", onclick: |e| stay(&e), "Projects" }
                }
                li {
                    a { class: "active", href: "#", "aria-current": "page", onclick: |e| stay(&e), "Changelog" }
                }
                if !drawer {
                    li { class: "nav-cta-item",
                        NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
                    }
                }
            },
            persistent: rsx! {
                NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
            },
            trailing: rsx! {
                if drawer {
                    NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
                }
                ThemePicker { theme, open: theme_open }
            },
        }
    }
}

/// Section 1 of the gallery.
#[component]
pub(crate) fn HeaderNav(theme: String, mode: String) -> Element {
    let empty = use_signal(String::new);
    let filled = use_signal(|| "gruvbox".to_owned());
    rsx! {
        Section {
            id: "header-nav",
            title: "1 Header and nav, footer",
            lede: "Real NavBar, links, icon squares, TextInput with its clear x, and the footer a host builds. Hover and Tab on any of them: the states are live.",
            FrameSpecimen { caption: "Full bar, 1200 wide, the line under it", frame: "bar", width: 1200, height: 64, theme: theme.clone(), mode: mode.clone() }
            FrameSpecimen { caption: "Hamburger, shut, 390 wide", frame: "panel", width: 390, height: 64, theme: theme.clone(), mode: mode.clone() }
            FrameSpecimen { caption: "Hamburger, open (drop panel), 390 wide", frame: "panel-open", width: 390, height: 360, theme: theme.clone(), mode: mode.clone() }
            FrameSpecimen { caption: "Hamburger, shut, side-drawer fold", frame: "drawer", width: 390, height: 64, theme: theme.clone(), mode: mode.clone() }
            FrameSpecimen { caption: "Hamburger, open (side drawer), 390 wide", frame: "drawer-open", width: 390, height: 520, theme: theme.clone(), mode: mode.clone() }

            Specimen { caption: "Plain nav links: rest | current (class active). Hover and focus by mouse and Tab.",
                ul { class: "nav-links", id: "plain-links",
                    li {
                        a { href: "#", onclick: |e| stay(&e), "Projects" }
                    }
                    li {
                        a { class: "active", href: "#", "aria-current": "page", onclick: |e| stay(&e), "Changelog" }
                    }
                }
            }
            Specimen { caption: "Icon squares: rest | current (a.active on the same link)",
                ul { class: "nav-links", id: "icon-squares",
                    li {
                        NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
                    }
                    li {
                        a {
                            class: "nav-cta nav-cta-icon active",
                            href: "#",
                            "aria-label": "GitHub, current",
                            onclick: |e| stay(&e),
                            svg { view_box: "0 0 24 24", "aria-hidden": "true", path { d: icons::GITHUB } }
                        }
                    }
                }
            }
            Specimen { caption: "Theme button: the palette icon square",
                div { id: "theme-square",
                    ThemePicker { theme: use_signal(|| ThemeConfig { name: theme.clone(), is_dark: mode != "light" }) }
                }
            }
            Specimen { caption: "Search field, empty: no glass in the kit, clear x hidden",
                div { id: "search-empty",
                    TextInput { value: empty, placeholder: "Search", on_clear: |()| {} }
                }
            }
            Specimen { caption: "Search field, filled: clear x shown (filled squircle)",
                div { id: "search-filled",
                    TextInput { value: filled, placeholder: "Search", on_clear: |()| {} }
                }
            }
            Specimen { caption: "Footer as the portfolio builds it: line above, copyright, icon squares, plain links, note", bare: true,
                footer { class: "site-footer", id: "footer",
                    div { class: "footer-row",
                        p { class: "footer-copy", "\u{00a9} 2026 Scotty Fermo" }
                        div { class: "footer-links",
                            NavCtaIcon { href: "#", label: "GitHub", path: icons::GITHUB }
                            a { href: "#", onclick: |e| stay(&e), "Contribute" }
                        }
                    }
                    p { class: "site-footer-note",
                        a { href: "#", onclick: |e| stay(&e), "This site" ExternalArrow {} }
                        " is Rust, compiled to WebAssembly with Dioxus."
                    }
                }
            }
        }
    }
}
