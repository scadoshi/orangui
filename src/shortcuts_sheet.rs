//! The keyboard shortcuts sheet: the keys in groups under plain headings, each row its keys in the hint's key style at the left and what they do after them, closed from its × as every drawer is, above every overlay. It is the ordinary drawer, its groups in one column at every width; its × takes focus as it opens and focus goes back as it closes. A host lists its groups as [`ShortcutGroup`]s of [`ShortcutRow`]s, or the page keys' own with [`PageShortcuts`].

use dioxus::prelude::*;
use orangui_core::page_keys::page_groups;

use crate::{BottomSheet, HintKey, SheetFrame, SheetWide};

/// The sheet's title, also the name of a button that opens it.
pub const SHORTCUTS_TITLE: &str = "Keyboard shortcuts";

/// The shortcuts sheet, `note` the line above the keys when the page needs one, `children` its
/// [`ShortcutGroup`]s.
#[component]
pub fn ShortcutsSheet(
    open: Signal<bool>,
    #[props(default)] note: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "shortcuts-layer",
            SheetFrame { wide: SheetWide::Modal,
                BottomSheet {
                    open,
                    title: SHORTCUTS_TITLE.to_string(),
                    closable: true,
                    if let Some(note) = note {
                        p { class: "shortcuts-note", "{note}" }
                    }
                    div { class: "shortcut-groups", {children} }
                }
            }
        }
    }
}

/// One group: its `title` as a plain heading over its [`ShortcutRow`]s.
#[component]
pub fn ShortcutGroup(title: String, children: Element) -> Element {
    rsx! {
        section { class: "shortcut-group",
            h3 { class: "shortcut-group-title", "{title}" }
            ul { class: "shortcuts", {children} }
        }
    }
}

/// One row: `keys` as the sheet writes them, each in the hint's key style, and what they do.
#[component]
pub fn ShortcutRow(keys: Vec<String>, children: Element) -> Element {
    rsx! {
        li { class: "shortcut",
            span { class: "shortcut-keys",
                for (i, label) in keys.into_iter().enumerate() {
                    span { key: "{i}",
                        if i > 0 {
                            " "
                        }
                        HintKey { "{label}" }
                    }
                }
            }
            span { class: "shortcut-does", {children} }
        }
    }
}

/// The page keys' groups ([`orangui_core::page_keys::page_groups`]), the step rows where `steps`.
#[component]
pub fn PageShortcuts(steps: bool) -> Element {
    rsx! {
        for group in page_groups(steps) {
            ShortcutGroup { key: "{group.title}", title: group.title.to_string(),
                for (at, (keys, does)) in group.rows.into_iter().enumerate() {
                    ShortcutRow { key: "{at}", keys: keys.iter().map(ToString::to_string).collect::<Vec<_>>(), "{does}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::{ShortcutGroup, ShortcutsSheet};

    /// The CSS rule whose selector is exactly `selector`, its declarations only.
    fn rule(selector: &str) -> &'static str {
        let opening = format!("\n{selector} {{");
        crate::COMPONENTS_CSS
            .split_once(&opening)
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(body, _)| body)
    }

    #[test]
    fn a_group_s_heading_is_a_plain_heading() {
        fn app() -> Element {
            rsx! {
                ShortcutGroup { title: "Navigation".to_string() }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains(r#"<h3 class="shortcut-group-title">Navigation</h3>"#),
            "{html}"
        );
    }

    #[test]
    fn the_sheet_is_the_ordinary_drawer_with_one_column() {
        let css = crate::COMPONENTS_CSS;
        assert!(
            !css.contains(".shortcuts-layer .sheet-form-modal > .bottom-sheet"),
            "no width of its own: the drawer's 25rem"
        );
        assert!(!css.contains("columns: 2;"), "one column at every width");
        let groups = rule(".shortcut-groups");
        assert!(
            groups.contains("display: grid;")
                && groups.contains("grid-template-columns: minmax(0, max-content) 1fr;"),
            "one keys column for every group: {groups}"
        );
        for part in [".shortcut-group", ".shortcuts", ".shortcut"] {
            assert!(
                rule(part).contains("grid-template-columns: subgrid;"),
                "{part} sits on the groups' grid"
            );
        }
    }

    #[test]
    fn the_sheet_closes_from_its_x() {
        fn app() -> Element {
            let open = use_signal(|| true);
            rsx! {
                ShortcutsSheet { open }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"class="sheet-close""#), "{html}");
        assert!(!html.contains("action-bar"), "no bar at its foot: {html}");
    }
}
