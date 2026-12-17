//! A clear button beside an input's box, just past its right end, for any
//! field that can be emptied: a text input, a tappable picker box, a box of
//! chips. Styled by `assets/components.css`.

use dioxus::prelude::*;

/// Wraps one input-like child and draws a `×` outside it, at its right,
/// while `filled`. Empty, the child runs the wrap's full width; filled, it
/// eases shorter and the `×` eases in beside it, the two together filling
/// what the child filled alone. The tap clears
/// through `on_clear` and never reaches the child, so a tappable box does
/// not open on it. `label` is the button's accessible name, `Clear` by
/// default.
///
/// Empty, the button is out of the Tab order, since it is out of sight. A
/// clear from the keyboard puts focus back in the field, so it never rests
/// on the button as it fades out; a tap or click leaves focus where it is,
/// never taking it onto the button, so a phone's keyboard does not come up
/// and a mouse's clear leaves no focus on the fading button. A host whose
/// clear remounts the field (a fresh box for the emptied value) gets the
/// caret back in the new field when the old one held it.
#[component]
pub fn ClearWrap(
    filled: bool,
    on_clear: EventHandler<()>,
    #[props(default)] label: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: if filled { "input-clear-wrap has-text" } else { "input-clear-wrap" },
            {children}
            button {
                r#type: "button",
                class: "input-clear-btn",
                tabindex: if filled { "0" } else { "-1" },
                aria_label: label.unwrap_or_else(|| "Clear".to_string()),
                // A press doesn't move focus, so a click never parks it on the button.
                onmousedown: move |evt| evt.prevent_default(),
                onclick: move |evt| {
                    evt.stop_propagation();
                    // Before the clear, while the field that holds focus is still in the page.
                    document::eval(REMOUNT_FOCUS_JS);
                    on_clear.call(());
                    document::eval(REFOCUS_JS);
                },
                "\u{00d7}"
            }
        }
    }
}

/// Moves keyboard focus from a clear button back into its field. Only a
/// button that holds keyboard focus (`:focus-visible`) hands it on, and only
/// while it still holds it, so a host's `on_clear` that lets the field go
/// keeps its way.
const REFOCUS_JS: &str = "const held = document.activeElement; if (held && held.matches('.input-clear-btn:focus-visible')) { const field = held.closest('.input-clear-wrap')?.querySelector('input, textarea'); if (field) field.focus(); }";

/// Keeps the caret through a clear that remounts its field. Run before the
/// clear: when focus sits in a clear wrap's field, or on its button from the
/// keyboard, it watches the next few frames, and if that field leaves the
/// page while nothing else took focus, it focuses the field drawn in its
/// place: the same id, else the shown wrapped field with the same label.
const REMOUNT_FOCUS_JS: &str = "(() => { const held = document.activeElement; const wrap = held?.closest('.input-clear-wrap'); const field = wrap?.querySelector('input, textarea'); if (!field || (held !== field && !held.matches('.input-clear-btn:focus-visible'))) return; const id = field.id; const label = field.getAttribute('aria-label'); if (!id && !label) return; let frames = 0; const watch = () => { if (field.isConnected) { if (++frames < 8) requestAnimationFrame(watch); return; } const now = document.activeElement; if (now && now !== document.body) return; const next = (id && document.getElementById(id)) || [...document.querySelectorAll('.input-clear-wrap input, .input-clear-wrap textarea')].find((el) => el.getAttribute('aria-label') === label && el.offsetParent !== null); next?.focus(); }; requestAnimationFrame(watch); })()";

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_filled_field_shows_its_clear() {
        fn app() -> Element {
            rsx! {
                ClearWrap { filled: true, on_clear: |()| {}, input { class: "input", value: "a" } }
            }
        }
        let html = render(app);
        assert!(html.contains("input-clear-wrap has-text"), "{html}");
        assert!(html.contains("tabindex=\"0\""), "{html}");
    }

    #[test]
    fn an_empty_field_keeps_the_button_out_of_the_tab_order() {
        fn app() -> Element {
            rsx! {
                ClearWrap { filled: false, on_clear: |()| {}, input { class: "input" } }
            }
        }
        let html = render(app);
        assert!(!html.contains("has-text"), "{html}");
        assert!(html.contains("tabindex=\"-1\""), "{html}");
    }
}
