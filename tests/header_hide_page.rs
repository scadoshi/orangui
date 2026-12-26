//! The sites' header that hides: `NavBar`'s `hides_on_scroll` marks the bar, and the script and
//! the kit's sheet move, fade and settle that bar as the page itself scrolls.

use dioxus::prelude::*;
use orangui::{COMPONENTS_CSS, HEADER_HIDE_JS, NavBar};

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
fn the_script_and_the_sheet_name_one_bar() {
    for name in ["nav-hides", "nav-settling", "nav-away", "--header-fade"] {
        assert!(HEADER_HIDE_JS.contains(name), "the script lacks {name}");
        assert!(COMPONENTS_CSS.contains(name), "the sheet lacks {name}");
    }
    assert!(
        COMPONENTS_CSS.contains(".nav-wrapper.nav-hides {\n    opacity: var(--header-fade, 1);")
    );
}

#[test]
fn the_bar_hides_only_where_the_hamburger_shows() {
    assert!(HEADER_HIDE_JS.contains("if (!folded(bar)) continue;"));
    assert!(HEADER_HIDE_JS.contains(r#"getComputedStyle(toggle).display !== "none""#));
}

#[test]
fn a_rest_partway_eases_to_an_end_once_the_finger_is_off() {
    assert!(HEADER_HIDE_JS.contains("if (touching) return;"));
    assert!(HEADER_HIDE_JS.contains("rest = setTimeout(settle, 140);"));
    assert!(COMPONENTS_CSS.contains(
        "transform 220ms cubic-bezier(0.2, 0.8, 0.3, 1),\n        opacity 220ms linear;"
    ));
}

#[test]
fn an_open_drawer_the_keyboard_and_a_short_page_keep_the_bar() {
    assert!(
        HEADER_HIDE_JS.contains(r#"pageBottom() < height || bar.querySelector(":focus-visible")"#)
    );
    assert_eq!(
        HEADER_HIDE_JS
            .matches("document.querySelector(open)")
            .count(),
        3,
        "a screen's scroll, the page's scroll and the settle each ask"
    );
    assert!(COMPONENTS_CSS.contains(
        ".nav-wrapper.nav-hides:has(.bottom-sheet.show) {\n    transform: none !important;"
    ));
}

#[test]
fn a_hidden_bar_takes_no_presses_and_reduced_motion_only_fades() {
    assert!(COMPONENTS_CSS.contains(".nav-wrapper.nav-away {\n    pointer-events: none;"));
    assert!(COMPONENTS_CSS.contains(
        "@media (prefers-reduced-motion: reduce) {\n    .nav-wrapper.nav-hides {\n        transform: none !important;"
    ));
}
