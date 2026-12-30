//! The more options menu: a three-dots button that drops a short menu of what its header keeps
//! off the page at rest, such as a list's clear or a delete. The menu is a dropping
//! popout, so it opens under its button, stays inside the window, and closes at a pick, a press
//! outside it or Escape.

use dioxus::prelude::*;

use crate::icons::DockIcon;
use crate::popout::{Align, Popout, use_popout};
use crate::use_overlay_back_action;

/// The more options icon: three dots in a row.
pub const MORE_DOTS: &str = "M17 12C17 10.9 17.9 10 19 10C20.1 10 21 10.9 21 12C21 13.1 20.1 14 19 14C17.9 14 17 13.1 17 12ZM3 12C3 10.9 3.9 10 5 10C6.1 10 7 10.9 7 12C7 13.1 6.1 14 5 14C3.9 14 3 13.1 3 12ZM10 12C10 10.9 10.9 10 12 10C13.1 10 14 10.9 14 12C14 13.1 13.1 14 12 14C10.9 14 10 13.1 10 12Z";

/// The dots button's name and the menu's, for a screen reader and the button's tooltip.
pub const MORE_OPTIONS: &str = "More options";

/// The menu's body, which the popout shell sizes.
const BODY: &str = ".more-menu-body";

/// What closes the menu at a tap: its click-away layer and a pick.
const CLOSERS: &str = ".more-menu-backdrop, .more-menu-item";

/// What takes the focus as the menu opens: its first item that can run.
const FOCUS: &str = ".more-menu-item:not(:disabled)";

/// How long the menu takes to run back into its button, the popout's close (its `OUT_MS`). A
/// pick waits it out, so the dialog or drawer it opens makes its whole entrance in view.
const CLOSE_MS: u32 = 180;

/// One line of a [`MoreMenu`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoreMenuItem {
    /// The item's words, the action's full name: "Clear list".
    pub label: &'static str,
    /// Whether the action destroys something, which draws the item in the error ink on a faint
    /// error tint.
    pub danger: bool,
    /// Whether the item is off, while there is nothing for it to act on.
    pub disabled: bool,
    /// Whether the item starts a new group, set apart from the item above by a wider gap and
    /// no line.
    pub break_before: bool,
    /// What a pick does, once the menu has closed: it opens the action's confirmation or sheet.
    pub on_pick: Callback<()>,
}

impl MoreMenuItem {
    /// A plain item that calls `on_pick`.
    #[must_use]
    pub fn new(label: &'static str, on_pick: Callback<()>) -> Self {
        Self {
            label,
            danger: false,
            disabled: false,
            break_before: false,
            on_pick,
        }
    }

    /// A destructive item that calls `on_pick`.
    #[must_use]
    pub fn danger(label: &'static str, on_pick: Callback<()>) -> Self {
        Self {
            danger: true,
            ..Self::new(label, on_pick)
        }
    }

    /// The item turned off while `disabled`.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    /// The item as the first of a new group.
    #[must_use]
    pub fn after_break(self) -> Self {
        Self {
            break_before: true,
            ..self
        }
    }

    /// The item's classes: its ink, and the wider gap above a group's first item.
    fn class(self) -> &'static str {
        match (self.danger, self.break_before) {
            (false, false) => "more-menu-item",
            (true, false) => "more-menu-item more-menu-item-danger",
            (false, true) => "more-menu-item more-menu-break",
            (true, true) => "more-menu-item more-menu-item-danger more-menu-break",
        }
    }
}

/// The dots button and its menu of `items`. `id` names this menu's popout and its button on the
/// page, so two menus on one screen each take their own.
#[component]
pub fn MoreMenu(id: &'static str, items: Vec<MoreMenuItem>) -> Element {
    let mut open = use_signal(|| false);
    let close = use_callback(move |()| open.set(false));
    let layer = use_overlay_back_action(open.into(), close);
    let popout = Popout {
        id,
        action: id,
        dock: "",
        body: BODY,
        closers: CLOSERS,
        align: Align::Start,
        drop: true,
        focus: FOCUS,
    };
    use_popout(popout, open.into(), "");
    let z = layer().map(|z| format!("--overlay-z: {z};"));
    rsx! {
        button {
            r#type: "button",
            class: "btn-action btn-icon more-menu-button",
            "data-action": id,
            "aria-label": MORE_OPTIONS,
            "aria-haspopup": "menu",
            "aria-expanded": if open() { "true" } else { "false" },
            title: MORE_OPTIONS,
            onclick: move |_| open.toggle(),
            DockIcon { path: MORE_DOTS }
        }
        div { class: if open() { "more-menu nav-dropdown-open" } else { "more-menu" }, style: z,
            if open() {
                div { class: "nav-dropdown-backdrop more-menu-backdrop", onclick: move |_| close.call(()) }
            }
            div {
                id: "{id}",
                class: "popout more-menu-popout",
                role: "menu",
                "aria-label": MORE_OPTIONS,
                "aria-hidden": if open() { "false" } else { "true" },
                div { class: "more-menu-body",
                    for item in items {
                        button {
                            key: "{item.label}",
                            r#type: "button",
                            role: "menuitem",
                            class: item.class(),
                            disabled: item.disabled,
                            onclick: move |_| {
                                open.set(false);
                                spawn(async move {
                                    crate::entrance::sleep_ms(CLOSE_MS).await;
                                    item.on_pick.call(());
                                });
                            },
                            {item.label}
                        }
                    }
                }
            }
        }
    }
}

/// [`MoreMenu`]'s button while its screen loads: the button's own box, drawn invisible.
#[component]
pub fn MoreMenuGhost() -> Element {
    rsx! {
        span { class: "btn-action btn-icon more-menu-button ghost-box" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    fn menu() -> Element {
        rsx! {
            MoreMenu {
                id: "demo-more",
                items: vec![
                    MoreMenuItem::danger("Clear list", Callback::new(|()| {})).disabled(true),
                ],
            }
        }
    }

    #[test]
    fn the_dots_button_names_itself_and_says_it_opens_a_menu() {
        let html = render(menu);
        assert!(
            html.contains(r#"class="btn-action btn-icon more-menu-button""#),
            "{html}"
        );
        for want in [
            r#"data-action="demo-more""#,
            r#"aria-label="More options""#,
            r#"aria-haspopup="menu""#,
            r#"aria-expanded="false""#,
        ] {
            assert!(html.contains(want), "{want}: {html}");
        }
        assert!(html.contains(MORE_DOTS), "the dots: {html}");
    }

    #[test]
    fn the_menu_stays_mounted_and_hidden_with_each_item_a_menu_item() {
        let html = render(menu);
        for want in [
            r#"id="demo-more""#,
            r#"class="popout more-menu-popout""#,
            r#"role="menu""#,
            r#"aria-hidden="true""#,
        ] {
            assert!(html.contains(want), "{want}: {html}");
        }
        assert!(!html.contains("nav-dropdown-open"), "shut: {html}");
        assert!(!html.contains("more-menu-backdrop"), "{html}");
        let item = html
            .split_once(r#"<div class="more-menu-body">"#)
            .map_or("", |(_, rest)| rest);
        let tag = item.split_once('>').map_or("", |(tag, _)| tag);
        for want in [
            "<button",
            r#"role="menuitem""#,
            r#"class="more-menu-item more-menu-item-danger""#,
            "disabled",
        ] {
            assert!(tag.contains(want), "{want}: {tag}");
        }
        assert!(item.contains(">Clear list</button>"), "{item}");
    }

    #[test]
    fn a_group_break_marks_only_the_group_s_first_item() {
        let html = render(|| {
            rsx! {
                MoreMenu {
                    id: "demo-more",
                    items: vec![
                        MoreMenuItem::new("Import", Callback::new(|()| {})),
                        MoreMenuItem::danger("Clear history", Callback::new(|()| {})).after_break(),
                        MoreMenuItem::danger("Delete all", Callback::new(|()| {})),
                    ],
                }
            }
        });
        for (label, class) in [
            ("Import", "more-menu-item"),
            (
                "Clear history",
                "more-menu-item more-menu-item-danger more-menu-break",
            ),
            ("Delete all", "more-menu-item more-menu-item-danger"),
        ] {
            let item = html
                .split("<button")
                .find(|b| b.contains(&format!(">{label}</button>")))
                .unwrap_or_default();
            assert!(
                item.contains(&format!(r#"class="{class}""#)),
                "{label}: {html}"
            );
        }
    }

    #[test]
    fn the_ghost_is_the_button_s_box() {
        let html = render(|| rsx! { MoreMenuGhost {} });
        assert_eq!(
            html,
            r#"<span class="btn-action btn-icon more-menu-button ghost-box"></span>"#
        );
    }
}
