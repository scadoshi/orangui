//! A chart wider than a phone scrolls sideways, and its hover label stays inside the part that
//! shows. The label's page runs one script as it mounts, which measures that part and shifts the
//! label into it; the stylesheet applies the shift. These read the script and the rule.

#![expect(
    clippy::string_slice,
    reason = "a test: a missing rule or script fails it"
)]

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, NoOpDocument};
use dioxus::prelude::*;
use orangui::ChartTip;

const CSS: &str = include_str!("../assets/components.css");

/// A page that keeps every script it is asked to run.
#[derive(Clone, Default)]
struct Page(Rc<RefCell<Vec<String>>>);

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        self.0.borrow_mut().push(js);
        NoOpDocument.eval(String::new())
    }
}

/// The one script a mounted label runs.
fn script() -> String {
    fn app() -> Element {
        rsx! {
            ChartTip { text: "8 clients", left: 49.0, top: 20.0 }
        }
    }
    let page = Page::default();
    let mut dom = VirtualDom::new(app);
    let document: Rc<dyn Document> = Rc::new(page.clone());
    dom.provide_root_context(document);
    dom.rebuild_in_place();
    dom.process_events();
    dom.render_immediate(&mut NoOpMutations);
    let ran = page.0.borrow();
    assert_eq!(ran.len(), 1, "scripts run: {ran:?}");
    ran[0].clone()
}

#[test]
fn the_label_is_measured_against_the_part_that_shows() {
    let js = script();
    for want in [
        "room.closest('.chart-scroll')",
        "scroller.getBoundingClientRect()",
        "fade('--fade-left')",
        "fade('--fade-right')",
        "setProperty('--tip-shift'",
        "hold(hold(clear, from, to), 0, end) - rest",
    ] {
        assert!(js.contains(want), "{want} is missing: {js}");
    }
}

#[test]
fn it_is_measured_again_on_a_scroll_a_resize_and_a_new_point() {
    let js = script();
    for want in [
        "scroller.addEventListener('scroll', follow",
        "new ResizeObserver(follow)",
        "new MutationObserver(() => place(true))",
    ] {
        assert!(js.contains(want), "{want} is missing: {js}");
    }
}

#[test]
fn the_stylesheet_applies_the_shift() {
    let start = CSS.find("\n.chart-tip {").unwrap();
    let rule = &CSS[start..];
    let rule = &rule[..rule.find("\n}").unwrap()];
    for want in [
        "\n    translate: var(--tip-shift, 0px);",
        "translate var(--tip-glide, 0.12s) ease-out",
    ] {
        assert!(rule.contains(want), "{want} is missing: {rule}");
    }
}
