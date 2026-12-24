//! A page that freezes past a press hold's 430ms delivers the presses sent during them once the
//! layer has left. Every hold hands its layer to one script that drops those by when they were
//! sent.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, NoOpDocument};
use dioxus::prelude::*;
use orangui::{
    AlertDialog, DialogAction, DialogHostView, use_dialog_host, use_overlay_back_stack,
    use_press_hold, use_sheet_keys,
};

/// Whether the dialog on the page is open.
static OPEN: GlobalSignal<bool> = Signal::global(|| false);

/// How the script that drops late presses starts.
const SENT: &str = "window.__oranguiHoldSent ||= ";

/// A page that keeps every script it is asked to run.
#[derive(Clone, Default)]
struct Page(Rc<RefCell<Vec<String>>>);

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        self.0.borrow_mut().push(js);
        NoOpDocument.eval(String::new())
    }
}

/// An app root with one dialog.
fn dialog() -> Element {
    let stack = use_overlay_back_stack();
    use_context_provider(|| stack);
    let host = use_dialog_host();
    use_context_provider(|| host);
    rsx! {
        AlertDialog {
            open: OPEN.signal(),
            title: "Delete counter",
            actions: vec![DialogAction::Dismiss("Cancel".into())],
            "Body"
        }
        DialogHostView {}
    }
}

/// A host's own popup.
fn popup() -> Element {
    use_press_hold(".year-close");
    rsx! {}
}

/// A host's own sheet.
fn sheet() -> Element {
    use_sheet_keys();
    rsx! {}
}

/// `app` on a page that keeps its scripts.
fn mount(app: fn() -> Element) -> (VirtualDom, Page) {
    let page = Page::default();
    let mut dom = VirtualDom::new(app);
    let document: Rc<dyn Document> = Rc::new(page.clone());
    dom.provide_root_context(document);
    dom.rebuild_in_place();
    (dom, page)
}

/// Every script the page runs as the dialog opens and closes.
fn dialog_scripts() -> Vec<String> {
    let (mut dom, page) = mount(dialog);
    for open in [true, false] {
        dom.in_runtime(|| *OPEN.write() = open);
        for _ in 0..8 {
            dom.process_events();
            dom.render_immediate(&mut NoOpMutations);
        }
    }
    page.0.take()
}

/// Asserts that a script holding a layer up calls the dropping script, which came before it.
fn drops_late_presses(scripts: &[String], call: &str) {
    let installed = scripts.iter().position(|js| js.starts_with(SENT));
    let called = scripts.iter().position(|js| js.contains(call));
    assert!(
        installed.is_some() && installed < called,
        "installed {installed:?}, called {called:?}: {scripts:?}"
    );
}

#[test]
fn a_closing_dialog_drops_late_presses_from_its_clock_s_start() {
    drops_late_presses(
        &dialog_scripts(),
        "window.__oranguiHoldSent(layer, clock.startTime);",
    );
}

#[test]
fn a_popup_and_a_sheet_drop_late_presses_from_the_closing_press() {
    for app in [popup, sheet] {
        let (_dom, page) = mount(app);
        let scripts = page.0.take();
        drops_late_presses(&scripts, "window.__oranguiHoldSent(hold, from);");
        let layers_up: usize = scripts
            .iter()
            .map(|js| js.matches("document.body.append(hold);").count())
            .sum();
        let handed: usize = scripts
            .iter()
            .map(|js| {
                js.matches("document.body.append(hold); window.__oranguiHoldSent(hold, from);")
                    .count()
            })
            .sum();
        assert_eq!(layers_up, handed, "a layer goes up alone: {scripts:?}");
    }
}

#[test]
fn a_press_is_dropped_by_when_it_was_sent() {
    let scripts = dialog_scripts();
    let script = scripts
        .iter()
        .find(|js| js.starts_with(SENT))
        .map_or("", String::as_str);
    for (part, why) in [
        ("const until = from + 430;", "as long as the layer"),
        ("const sent = e.timeStamp < until;", "by its own time"),
        (
            "if (e.type === 'pointerdown') held = sent;",
            "the rest of a press begun in the hold goes with it",
        ),
        (
            "if (e.type === 'click' && !e.detail) return;",
            "a key's click goes through",
        ),
        (
            "e.target.closest?.('.toast-container')",
            "a toast takes its press",
        ),
        (
            "window.removeEventListener(kind, drop, true)",
            "nothing stays on the page",
        ),
    ] {
        assert!(script.contains(part), "{why}, {part}: {script}");
    }
}
