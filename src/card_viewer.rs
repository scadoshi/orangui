//! Card viewer: one card brought up off the page to look at. It grows from its source to the
//! middle of the window over the dimmed, blurred page. A mouse leans it, a drag carries and turns
//! it until its back comes round, letting go springs it home, and a flick throws it off the
//! screen. Escape or a press on the dim sets it back where it came from.
//!
//! Rust draws the layer and hears when the card is home; the motion runs in
//! `assets/card-viewer.js`. Styled by [`CARD_VIEWER_CSS`](crate::CARD_VIEWER_CSS).
//!
//! A host mounts one per open card, outside anything with a `transform` or a z-index of its own,
//! and unmounts it in `on_close`:
//!
//! ```ignore
//! if let Some((card, opens)) = open() {
//!     CardViewer {
//!         key: "{opens}",
//!         source: CardSource::new(format!("#card-{} .face", card.id))
//!             .clear_when(format!("#card-{}.raised", card.id))
//!             .leaves_gap(),
//!         front: card.picture,
//!         name: card.name,
//!         on_close: move |()| open.set(None),
//!     }
//! }
//! ```
//!
//! The key counts the times a card was opened. One viewer opens one card once, so a key named for
//! the card would keep the finished viewer when the same card is asked for again.
//!
//! A press on the page while a card goes home reaches the page, so a host that wants the next
//! card then notes it and opens it from `on_close`, under the next key.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::js_str::js_str;
use crate::overlay_stack::use_overlay_back_action;

/// The motion, which installs itself once a page as `window.__oranguiCardViewer`.
const CARD_VIEWER_JS: &str = include_str!("../assets/card-viewer.js");

/// Monotonic source of viewer ids, so a viewer that closes never touches the one after it.
static NEXT_VIEWER_ID: AtomicU64 = AtomicU64::new(0);

/// Where a [`CardViewer`]'s card grows from and goes back to: an element on the page, found by a
/// CSS selector as the card leaves. Its place, size, turn and lean are read off its `transform`
/// and those it sits in, not off the separate `rotate` and `scale` properties. With no such
/// element on screen the card rises into place and sinks away.
///
/// The source stays as it is while its card is up, and the card fades in and out over it, unless
/// it [`leaves_gap`](Self::leaves_gap).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardSource {
    selector: String,
    clear: Option<String>,
    gap: bool,
}

impl CardSource {
    /// The element `selector` finds first.
    pub fn new(selector: impl Into<String>) -> Self {
        Self {
            selector: selector.into(),
            clear: None,
            gap: false,
        }
    }

    /// Holds the card on the page until `selector` matches something, for a source that has to
    /// come out from under its neighbors first. After 1.5 seconds the card leaves anyway.
    #[must_use]
    pub fn clear_when(mut self, selector: impl Into<String>) -> Self {
        self.clear = Some(selector.into());
        self
    }

    /// Empties the source while its card is up, marked `data-card-away`, and keeps the card solid
    /// all the way out and home. The host keeps the gap open until `on_close`. A card thrown off
    /// the screen appears in its gap again.
    #[must_use]
    pub fn leaves_gap(mut self) -> Self {
        self.gap = true;
        self
    }
}

/// The script that opens viewer `id` on `source` and answers `true` once the card is home.
fn open_js(id: u64, source: &CardSource) -> String {
    let from = js_str(&source.selector);
    let clear = source
        .clear
        .as_deref()
        .map_or_else(|| "null".to_owned(), js_str);
    let gap = source.gap;
    format!(
        "{CARD_VIEWER_JS}\nwindow.__oranguiCardViewer.open({{ id: {id}, from: {from}, clear: {clear}, gap: {gap}, done: () => dioxus.send(true) }});"
    )
}

/// Runs `call` on viewer `id`, on a page whose viewer script has loaded.
fn call_js(call: &str, id: u64) -> String {
    format!("window.__oranguiCardViewer?.{call}({id});")
}

/// The card with picture `front` brought up from `source` over the dimmed page.
///
/// `name` is what a screen reader calls it. `back` is the picture on its other side, a plain face
/// without one. `foil` lays a sheen over the front that slides with the tilt; only a foil printing
/// has one. `closing` set to `true` sends the card home, as Escape does, and so does the OS back
/// gesture where the host has an [`OverlayBackStack`](crate::OverlayBackStack). `on_close` runs
/// once the card is home or gone and the host can unmount the viewer. Under reduced motion the
/// card fades in and out in place.
///
/// The card is 63 by 88 unless the host sets `--viewer-shape-w` and `--viewer-shape-h` on
/// `.card-viewer`. `--viewer-width` is its width, and `--viewer-cut` the share of that width cut
/// from each edge of the pictures.
#[component]
pub fn CardViewer(
    source: CardSource,
    front: String,
    name: String,
    #[props(default)] back: Option<String>,
    #[props(default)] foil: bool,
    #[props(default)] closing: bool,
    on_close: EventHandler<()>,
) -> Element {
    let id = use_hook(|| NEXT_VIEWER_ID.fetch_add(1, Ordering::Relaxed));
    use_effect(move || {
        let script = open_js(id, &source);
        spawn(async move {
            if document::eval(&script).recv::<bool>().await.is_ok() {
                on_close.call(());
            }
        });
    });
    use_effect(use_reactive!(|closing| {
        if closing {
            document::eval(&call_js("close", id));
        }
    }));
    use_drop(move || {
        document::eval(&call_js("drop", id));
    });

    let open = use_signal(|| true);
    let go_home = use_callback(move |()| {
        document::eval(&call_js("close", id));
    });
    let place = use_overlay_back_action(open.into(), go_home);
    // The OS back gesture takes the viewer off the stack as the card starts home, so the layer
    // keeps the last place it had.
    let kept = use_hook(|| Rc::new(Cell::new(None::<u32>)));
    if let Some(z) = place() {
        kept.set(Some(z));
    }

    rsx! {
        div {
            class: "card-viewer",
            "data-viewer": "{id}",
            style: kept.get().map(|z| format!("--overlay-z: {z};")),
            role: "dialog",
            aria_modal: "true",
            aria_label: "{name}",
            div { class: "card-viewer-dim" }
            div { class: "card-viewer-stage",
                div { class: "card-viewer-place",
                    div { class: "card-viewer-card",
                        div { class: "card-viewer-shadow card-viewer-shadow-low" }
                        div { class: "card-viewer-shadow card-viewer-shadow-up" }
                        if let Some(back) = back {
                            div { class: "card-viewer-face card-viewer-back",
                                img { src: "{back}", alt: "" }
                            }
                        } else {
                            div { class: "card-viewer-face card-viewer-back card-viewer-back-plain" }
                        }
                        div { class: "card-viewer-face card-viewer-front",
                            img { src: "{front}", alt: "{name}" }
                            if foil {
                                div { class: "card-viewer-shine" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_source_opens_at_once_and_stays_on_the_page() {
        let js = open_js(7, &CardSource::new("#a .face"));
        assert!(
            js.ends_with(
                r##"open({ id: 7, from: "#a .face", clear: null, gap: false, done: () => dioxus.send(true) });"##
            ),
            "{js}"
        );
    }

    #[test]
    fn a_source_carries_its_wait_and_its_gap_to_the_script() {
        let source = CardSource::new("#a")
            .clear_when("#a[data-k='x']")
            .leaves_gap();
        let js = open_js(0, &source);
        assert!(
            js.contains(r##"clear: "#a[data-k='x']", gap: true,"##),
            "{js}"
        );
    }

    #[test]
    fn the_script_is_in_place_before_the_viewer_opens() {
        let js = open_js(0, &CardSource::new("#a"));
        let installed = js.find("window.__oranguiCardViewer = {");
        let opened = js.find("window.__oranguiCardViewer.open(");
        assert!(installed.is_some() && installed < opened);
    }

    #[test]
    fn a_field_on_the_page_stops_taking_letters_when_a_card_opens() {
        let grow = CARD_VIEWER_JS.find("const grow = (v) =>");
        let blur = CARD_VIEWER_JS.find("field.blur()");
        assert!(grow.is_some() && grow < blur);
    }

    #[test]
    fn closing_and_leaving_the_page_name_their_own_viewer() {
        assert_eq!(call_js("close", 3), "window.__oranguiCardViewer?.close(3);");
        assert!(CARD_VIEWER_JS.contains("        close(id) {"));
        assert!(CARD_VIEWER_JS.contains("        drop(id) {"));
    }
}
