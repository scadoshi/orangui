//! The sites' header that hides: `NavBar`'s `hides_on_scroll` marks the bar, and the kit's
//! sheet fades it, eases it to an end and lets presses through once it is hidden.

use dioxus::prelude::*;
use orangui::{COMPONENTS_CSS, NavBar};

#[component]
fn Bar(hides_on_scroll: bool) -> Element {
    let open = use_signal(|| false);
    rsx! {
        NavBar {
            open,
            brand: rsx! { a { "Brand" } },
            links: rsx! { li { a { href: "/decks", "Decks" } } },
            hides_on_scroll,
        }
    }
}

#[component]
fn PlainBar() -> Element {
    let open = use_signal(|| false);
    rsx! {
        NavBar { open, brand: rsx! { a { "Brand" } }, links: rsx! { li { "Decks" } } }
    }
}

#[test]
fn a_bar_hides_only_when_its_host_asks() {
    let hides = dioxus_ssr::render_element(rsx! { Bar { hides_on_scroll: true } });
    assert!(
        hides.contains(r#"class="nav-wrapper nav-hides""#),
        "{hides}"
    );
    for stays in [
        dioxus_ssr::render_element(rsx! { Bar { hides_on_scroll: false } }),
        dioxus_ssr::render_element(rsx! { PlainBar {} }),
    ] {
        assert!(stays.contains(r#"class="nav-wrapper""#), "{stays}");
    }
}

#[test]
fn the_sheet_fades_the_bar_and_eases_it_to_an_end() {
    assert!(
        COMPONENTS_CSS.contains("@media (max-width: 767px) {\n    .nav-wrapper.nav-hides {\n        opacity: var(--header-fade, 1);")
    );
    assert!(COMPONENTS_CSS.contains(
        "transform 220ms cubic-bezier(0.2, 0.8, 0.3, 1),\n            opacity 220ms linear;"
    ));
}

#[test]
fn a_bar_holding_an_open_sheet_holds_still() {
    assert!(COMPONENTS_CSS.contains(
        ".nav-wrapper.nav-hides:has(.bottom-sheet.show) {\n        transform: none !important;"
    ));
}

#[test]
fn a_hidden_bar_takes_no_presses_and_reduced_motion_only_fades() {
    assert!(COMPONENTS_CSS.contains(".nav-wrapper.nav-away {\n        pointer-events: none;"));
    assert!(COMPONENTS_CSS.contains(
        "@media (max-width: 767px) and (prefers-reduced-motion: reduce) {\n    .nav-wrapper.nav-hides {\n        transform: none !important;"
    ));
}
