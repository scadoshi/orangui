//! A fold group's head: [`GroupHeading`] draws the caret, the group's title
//! and its muted count as one heading the host toggles, and [`FoldCaret`] is
//! that caret on its own. The host holds the fold's state.

use dioxus::prelude::*;

use crate::icons::CHEVRON_LEFT;

/// The fold caret: the back chevron, stroked round in the muted ink, pointing
/// right while shut and down inside anything marked `aria-expanded="true"`.
/// Hidden from screen readers. `class` adds the host's classes after
/// `fold-caret`.
#[component]
pub fn FoldCaret(#[props(default)] class: Option<String>) -> Element {
    let class = match class {
        Some(extra) => format!("fold-caret {extra}"),
        None => "fold-caret".to_owned(),
    };
    rsx! {
        svg {
            class,
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: CHEVRON_LEFT }
        }
    }
}

/// The heading element a [`GroupHeading`] renders.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HeadingLevel {
    /// An `h2`, for a page's groups.
    #[default]
    H2,
    /// An `h3`, for a group under an `h2`.
    H3,
}

/// A fold group's head: a heading sized to its content holding one toggle
/// (the [`FoldCaret`], `children` as the title, then `count` muted), on the
/// page color with no fill until a mouse is over it. A click, Enter or Space
/// on the toggle calls `on_toggle`; `open` sets its `aria-expanded`. The
/// `accessory` (a price, a button) follows the heading as its own blocks.
/// `class` adds the host's classes after `group-head`.
#[component]
pub fn GroupHeading(
    open: bool,
    on_toggle: EventHandler<()>,
    #[props(default)] count: Option<String>,
    #[props(default)] level: HeadingLevel,
    #[props(default)] accessory: Option<Element>,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let class = match class {
        Some(extra) => format!("group-head {extra}"),
        None => "group-head".to_owned(),
    };
    let toggle = rsx! {
        span {
            class: "group-toggle",
            role: "button",
            tabindex: "0",
            "aria-expanded": "{open}",
            onclick: move |_| on_toggle(()),
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Enter || evt.key() == Key::Character(" ".into()) {
                    evt.prevent_default();
                    on_toggle(());
                }
            },
            FoldCaret {}
            {children}
            if let Some(count) = count {
                span { class: "group-count", "{count}" }
            }
        }
    };
    rsx! {
        div { class,
            if level == HeadingLevel::H3 {
                h3 { class: "group-heading", {toggle} }
            } else {
                h2 { class: "group-heading", {toggle} }
            }
            if let Some(accessory) = accessory {
                div { class: "group-accessory", {accessory} }
            }
        }
    }
}
