//! A gallery's previous and next buttons carry the kit's drawn arrows.

use dioxus::prelude::*;
use orangui::GalleryFrame;
use orangui::icons::{ARROW_LEFT, ARROW_RIGHT};

/// A gallery of `total` items, as HTML.
fn gallery(total: usize) -> String {
    let mut dom = VirtualDom::new_with_props(Shown, ShownProps { total });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn Shown(total: usize) -> Element {
    let index = use_signal(|| 0usize);
    rsx! {
        GalleryFrame { index, total, noun: "shot", "media" }
    }
}

#[test]
fn previous_and_next_are_drawn_arrows() {
    let html = gallery(2);
    let (previous, next) = html
        .split_once("Next shot")
        .expect("a gallery of two has a next button");
    assert!(previous.contains("Previous shot"), "{html}");
    assert!(previous.contains(ARROW_LEFT), "{html}");
    assert!(next.contains(ARROW_RIGHT), "{html}");
    assert!(!html.contains(['\u{2190}', '\u{2192}']), "{html}");
}

#[test]
fn one_item_has_no_arrows() {
    assert!(!gallery(1).contains("gallery-nav"));
}
