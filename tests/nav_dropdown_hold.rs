//! A double tap that closes the nav dropdown presses nothing behind it: the menu names its dim and
//! its rows to the press hold as it mounts, and the hold's own script comes with them.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::document::{Document, Eval, NoOpDocument};
use dioxus::prelude::*;
use orangui::NavDropdown;

/// A page that keeps every script it is asked to run.
#[derive(Clone, Default)]
struct Page(Rc<RefCell<Vec<String>>>);

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        self.0.borrow_mut().push(js);
        NoOpDocument.eval(String::new())
    }
}

/// A nav with one menu, shut.
fn app() -> Element {
    let open = use_signal(|| false);
    rsx! {
        NavDropdown { open, label: "Projects",
            a { class: "nav-dropdown-item", href: "/one", "One" }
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
fn the_menu_holds_after_its_dim_and_a_row() {
    let scripts = scripts();
    let held: Vec<&String> = scripts
        .iter()
        .filter(|js| js.starts_with("(window.__oranguiHoldClosers"))
        .collect();
    for closer in [
        ".nav-dropdown-backdrop",
        ".nav-dropdown-rows .nav-dropdown-item",
    ] {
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
