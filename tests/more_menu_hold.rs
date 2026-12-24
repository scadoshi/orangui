//! A double tap that closes the more options menu presses nothing behind it: the menu names its
//! dim and its items to the press hold as it mounts, and the hold's own script comes with them.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::document::{Document, Eval, NoOpDocument};
use dioxus::prelude::*;
use orangui::{MoreMenu, MoreMenuItem, use_overlay_back_stack};

/// A page that keeps every script it is asked to run.
#[derive(Clone, Default)]
struct Page(Rc<RefCell<Vec<String>>>);

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        self.0.borrow_mut().push(js);
        NoOpDocument.eval(String::new())
    }
}

/// An app root with one menu.
fn app() -> Element {
    let stack = use_overlay_back_stack();
    use_context_provider(|| stack);
    rsx! {
        MoreMenu {
            id: "demo-more",
            items: vec![MoreMenuItem::new("Rename", Callback::new(|()| {}))],
        }
    }
}

/// Every script the page runs as the menu mounts.
fn scripts() -> Vec<String> {
    let page = Page::default();
    let mut dom = VirtualDom::new(app);
    let document: Rc<dyn Document> = Rc::new(page.clone());
    dom.provide_root_context(document);
    dom.rebuild_in_place();
    page.0.take()
}

#[test]
fn the_menu_holds_after_its_dim_and_an_item() {
    let scripts = scripts();
    let held: Vec<&String> = scripts
        .iter()
        .filter(|js| js.starts_with("(window.__oranguiHoldClosers"))
        .collect();
    for closer in [".more-menu-backdrop", ".more-menu-item"] {
        assert!(
            held.iter().any(|js| js.contains(closer)),
            "{closer}: {held:?}"
        );
    }
}

#[test]
fn the_hold_is_on_the_page_without_a_sheet_or_a_menu_drawer() {
    let scripts = scripts();
    assert!(
        scripts
            .iter()
            .any(|js| js.starts_with("if (!window.__oranguiMenuHold)")),
        "{scripts:?}"
    );
}
