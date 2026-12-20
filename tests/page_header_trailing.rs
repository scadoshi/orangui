//! A page header can carry the host's own buttons at its right end, while a header that passes
//! none renders exactly the markup it did before the slot existed.

use dioxus::prelude::*;
use orangui::PageHeader;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_header_with_no_trailing_keeps_its_markup() {
    let html = render(|| {
        rsx! {
            PageHeader { title: "Decks", leading: rsx! { button { class: "page-header-support", "i" } } }
            PageHeader {
                title: "Decks",
                leading: rsx! { button { class: "page-header-support", "i" } },
                on_hint: |()| {},
            }
        }
    });
    assert_eq!(
        html,
        r#"<header class="page-header"><button class="page-header-support">i</button><h1>Decks</h1></header><header class="page-header"><button class="page-header-support">i</button><h1>Decks</h1><button class="btn-action page-header-corner" style="">?</button></header>"#
    );
}

#[test]
fn a_trailing_slot_follows_the_hint_in_one_row() {
    let html = render(|| {
        rsx! {
            PageHeader {
                title: "Cairn",
                leading: rsx! {},
                on_hint: |()| {},
                trailing: rsx! { button { class: "menu", "=" } },
            }
            PageHeader {
                title: "Cairn",
                leading: rsx! {},
                trailing: rsx! { button { class: "menu", "=" } },
            }
        }
    });
    assert_eq!(
        html,
        r#"<header class="page-header"><h1>Cairn</h1><div class="page-header-trailing"><button class="btn-action page-header-corner" style="">?</button><button class="menu">=</button></div></header><header class="page-header"><h1>Cairn</h1><div class="page-header-trailing"><button class="menu">=</button></div></header>"#
    );
}
