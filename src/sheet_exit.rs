//! Where a sheet opened from inside a [`MenuDrawer`](crate::MenuDrawer) is drawn. The drawer's
//! body fades at its edges and its header stands over it, and both would cut a sheet drawn in it,
//! so a [`SheetFrame`](crate::SheetFrame) or bare [`BottomSheet`](crate::BottomSheet) in there hands
//! what it draws to the drawer, which draws it after itself. A click or a pull on such a sheet
//! stays its own, and the drawer's rules for its rows and squares don't reach it.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

/// The next handed-over sheet's id, unique across instances.
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// The sheets a menu drawer draws after itself, each with its sender's id, in the order they
/// mounted.
type Sheets = Signal<Vec<(u64, Element)>>;

/// Where a sheet mounted below here hands what it draws, or `None` to draw it in place.
#[derive(Clone, Copy)]
struct SheetExit(Option<Sheets>);

/// Returns `sheet` to draw in place, or, inside a menu drawer, hands it to the drawer and returns
/// nothing.
pub(crate) fn use_sheet_exit(sheet: Element) -> Element {
    // Fixed for the sheet's life, so the hooks past the return hold their order.
    let exit = use_hook(|| try_consume_context::<SheetExit>().and_then(|SheetExit(exit)| exit));
    let Some(mut sheets) = exit else {
        return sheet;
    };
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    use_effect(use_reactive!(|sheet| {
        let mut sheets = sheets.write();
        if let Some((_, held)) = sheets.iter_mut().find(|(held, _)| *held == id) {
            *held = sheet;
        } else {
            sheets.push((id, sheet));
        }
    }));
    use_drop(move || {
        // The drawer may have gone first, and its list with it.
        if let Ok(mut sheets) = sheets.try_write() {
            sheets.retain(|(held, _)| *held != id);
        }
    });
    VNode::empty()
}

/// What a menu drawer holds: every sheet in `children` goes to `sheets`.
#[component]
pub(crate) fn MenuContents(sheets: Sheets, children: Element) -> Element {
    use_context_provider(|| SheetExit(Some(sheets)));
    children
}

/// Draws the sheets handed over to a menu drawer, or nothing while it has none.
#[component]
pub(crate) fn SheetExits(sheets: Sheets) -> Element {
    let sheets = sheets.read();
    if sheets.is_empty() {
        return VNode::empty();
    }
    rsx! {
        div { class: "menu-over",
            for (id, sheet) in sheets.iter() {
                Outside { key: "{id}", {sheet.clone()} }
            }
        }
    }
}

/// One handed-over sheet: what it holds draws in place again.
#[component]
fn Outside(children: Element) -> Element {
    use_context_provider(|| SheetExit(None));
    children
}
