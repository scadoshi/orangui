//! Nav dropdown: a pill trigger that opens a floating menu of plain rows,
//! with a transparent click-away backdrop and an invisible hover bridge so
//! the menu doesn't close while the cursor travels from trigger to menu.
//!
//! The host owns the `open` signal (so item `onclick`s can close the menu
//! after acting) and the menu contents, typically `.nav-dropdown-item`
//! buttons/links, optionally grouped under `.nav-dropdown-label` subtitles.
//! [`ThemePicker`] is built on this; a site nav can use it for its own menus
//! (e.g. a Projects dropdown).
//!
//! Escape closes an open menu while the focus is on its trigger or in its rows, and hands the
//! focus back to the trigger, so a keyboard user lands where they opened it.
//!
//! A press on the backdrop or a row holds the page as a sheet's × does ([`use_press_hold`]), so the
//! second press of a double tap reaches neither what is behind the menu nor the page a row opened.
//!
//! [`ThemePicker`]: crate::ThemePicker

use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::MENU_CARET_LINE;
use crate::use_press_hold;

/// What closes the menu at a press, besides its trigger: the backdrop and the host's rows.
const CLOSERS: &str = ".nav-dropdown-backdrop, .nav-dropdown-rows .nav-dropdown-item";

/// Whether `key`, pressed inside an open menu, closes it.
fn closes_on(key: &Key) -> bool {
    *key == Key::Escape
}

/// Dropdown menu behind a nav pill trigger. Escape closes it from the trigger or a row and puts
/// the focus back on the trigger.
#[component]
pub fn NavDropdown(
    /// Open state, host-owned: close it from your item `onclick`s.
    open: Signal<bool>,
    /// Trigger text; the dropdown appends a chevron in a
    /// `span.nav-dropdown-caret`. It points down while the menu is shut and
    /// turns up while it is open.
    label: String,
    /// An icon before the trigger text, if any, such as the theme picker's
    /// palette.
    #[props(default)]
    leading: Option<Element>,
    /// Menu contents (`.nav-dropdown-item` rows, `.nav-dropdown-label` groups).
    children: Element,
) -> Element {
    let mut open = open;
    let mut trigger: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    use_press_hold(CLOSERS);
    let dropdown_class = if open() {
        "nav-dropdown nav-dropdown-open"
    } else {
        "nav-dropdown"
    };

    rsx! {
        if open() {
            div {
                class: "nav-dropdown-backdrop",
                onclick: move |_| open.set(false),
            }
        }
        div {
            class: "{dropdown_class}",
            onkeydown: move |evt| {
                if open() && closes_on(&evt.key()) {
                    evt.prevent_default();
                    open.set(false);
                    if let Some(trigger) = trigger() {
                        spawn(async move {
                            // A trigger that can't take the focus leaves it where it is.
                            let _ = trigger.set_focus(true).await;
                        });
                    }
                }
            },
            button {
                r#type: "button",
                class: "nav-dropdown-trigger",
                aria_expanded: "{open()}",
                onmounted: move |evt| trigger.set(Some(evt.data())),
                onclick: move |evt| {
                    evt.stop_propagation();
                    let next = !open();
                    open.set(next);
                },
                {leading}
                "{label}"
                span { class: "nav-dropdown-caret",
                    svg {
                        class: "nav-dropdown-caret-glyph",
                        view_box: "0 0 24 24",
                        xmlns: "http://www.w3.org/2000/svg",
                        "aria-hidden": "true",
                        path { d: MENU_CARET_LINE }
                    }
                }
            }
            div { class: "nav-dropdown-content",
                div { class: "nav-dropdown-rows", {children} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_closes_the_menu_and_other_keys_leave_it_open() {
        assert!(closes_on(&Key::Escape));
        for key in [
            Key::Enter,
            Key::Tab,
            Key::ArrowDown,
            Key::ArrowUp,
            Key::Character(" ".to_owned()),
        ] {
            assert!(!closes_on(&key), "{key:?} leaves the menu open");
        }
    }
}
