//! Selectable chip button.
//!
//! The single source for the small toggle buttons a host uses in filter rows,
//! controls and tag lists. Renders the shared `.chip` / `.chip.selected`
//! styling so every chip looks and behaves the same in every host.

use dioxus::prelude::*;

/// A selectable chip. `selected` drives the highlighted state, `onclick` fires
/// on tap, and `children` is the label (text or nodes).
#[component]
pub fn Chip(
    selected: bool,
    onclick: EventHandler<MouseEvent>,
    /// Grayed out and inert, for a toggle whose target is currently empty
    /// or otherwise inapplicable. Off by default.
    #[props(default)]
    disabled: bool,
    /// Announces the chip as a toggle: `aria-pressed` carries `selected` for
    /// a screen reader. Off by default, which leaves the markup without it.
    #[props(default)]
    toggle: bool,
    children: Element,
) -> Element {
    let class = match (selected, disabled) {
        (_, true) => "chip disabled",
        (true, false) => "chip selected",
        (false, false) => "chip",
    };
    let pressed = toggle.then_some(if selected { "true" } else { "false" });
    rsx! {
        button {
            r#type: "button",
            class: "{class}",
            disabled,
            "aria-pressed": pressed,
            onclick: move |evt| {
                if !disabled {
                    onclick.call(evt);
                }
            },
            {children}
        }
    }
}
