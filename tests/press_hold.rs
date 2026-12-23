//! After a dialog closes, a clear layer takes every press for the double-click window, so the
//! second press of a double tap never lands on what was under the dialog, and a press half a
//! second later does.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use orangui::{AlertDialog, DialogAction, DialogHostView, use_dialog_host, use_overlay_back_stack};

/// Whether the dialog on the page is open.
static OPEN: GlobalSignal<bool> = Signal::global(|| false);

/// An app root with one dialog.
fn app() -> Element {
    let stack = use_overlay_back_stack();
    use_context_provider(|| stack);
    let host = use_dialog_host();
    use_context_provider(|| host);
    rsx! {
        Owner {}
        DialogHostView {}
    }
}

#[component]
fn Owner() -> Element {
    rsx! {
        AlertDialog {
            open: OPEN.signal(),
            title: "Delete counter",
            actions: vec![DialogAction::Dismiss("Cancel".into())],
            "Body"
        }
    }
}

/// The page after the dialog's `open` turns to `open`.
fn page(dom: &mut VirtualDom, open: bool) -> String {
    dom.in_runtime(|| *OPEN.write() = open);
    for _ in 0..8 {
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(dom)
}

#[test]
fn the_layer_comes_with_the_close_and_not_before() {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let shut = page(&mut dom, false);
    assert!(!shut.contains("press-hold"), "nothing has closed: {shut}");
    let open = page(&mut dom, true);
    assert!(
        open.contains("Cancel") && !open.contains("press-hold"),
        "an open dialog takes its own presses: {open}"
    );
    let closing = page(&mut dom, false);
    assert!(
        closing.contains(r#"class="press-hold""#),
        "the layer is there while the dialog still fades: {closing}"
    );
    assert!(closing.contains(r#"data-state="closed""#), "{closing}");
}

/// The body of the rule in the dialog sheet that starts with `head`.
fn rule(head: &str) -> &'static str {
    orangui::DIALOG_CSS
        .split_once(&format!("\n{head} {{\n"))
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn the_layer_covers_the_page_and_everything_on_it() {
    let layer = rule(".press-hold");
    for want in ["position: fixed;", "inset: 0;", "z-index: 10000;"] {
        assert!(layer.contains(want), "{want} in {layer}");
    }
}

#[test]
fn it_takes_presses_past_the_fade_and_lets_go_within_half_a_second() {
    let layer = rule(".press-hold");
    let ms: u32 = layer
        .split_once("animation: press-hold ")
        .and_then(|(_, rest)| rest.split_once("ms;"))
        .and_then(|(ms, _)| ms.parse().ok())
        .unwrap_or_default();
    assert!(
        (420..470).contains(&ms),
        "with the frames before it draws it covers a 450ms double tap and ends inside half a \
         second: {ms}ms"
    );
    assert!(
        layer.contains("pointer-events: none;"),
        "it lets go when the animation ends, before it leaves the page: {layer}"
    );
    assert!(
        rule("@keyframes press-hold").contains("pointer-events: auto;"),
        "it takes presses while the animation runs"
    );
}

#[test]
fn reduced_motion_keeps_the_hold() {
    for block in orangui::DIALOG_CSS
        .split("@media (prefers-reduced-motion: reduce)")
        .skip(1)
    {
        let block = block.split_once("\n}").map_or(block, |(body, _)| body);
        assert!(!block.contains("press-hold"), "{block}");
    }
}
