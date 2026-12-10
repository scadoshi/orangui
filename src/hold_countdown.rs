//! A countdown that holds a destructive dialog action shut for a few seconds
//! after its dialog opens, so a second tap landing where the first one did
//! never confirms it.
//!
//! [`use_hold_countdown`] counts the seconds; the host feeds them to an
//! [`ActionButton`](crate::ActionButton)'s label and disabled state, so the
//! wording stays the host's.

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::entrance;

/// One second, the step the countdown takes.
const TICK_MS: u32 = 1000;

/// The seconds left before an action in the dialog `open` shows may be used:
/// `secs` when `open` turns true, one less each second, resting at zero.
///
/// Every open starts over from `secs`. The count stops when `open` turns
/// false or the calling component leaves, and keeps the value it stopped on,
/// so a button reads the same through its dialog's fade out. It is a safety
/// delay and runs in full under reduced motion.
///
/// ```
/// # use dioxus::prelude::*;
/// # use orangui::{ActionButton, DialogAction, use_hold_countdown};
/// # fn _f(open: Signal<bool>) {
/// let left = use_hold_countdown(open, 3);
/// let label = use_memo(move || match left() {
///     0 => "Delete".to_string(),
///     n => format!("Delete ({n})"),
/// });
/// let delete: DialogAction = ActionButton::new("Delete")
///     .danger()
///     .live_label(label)
///     .disabled(use_memo(move || left() > 0))
///     .on_click(|| { /* runs as the dialog closes */ })
///     .into();
/// # }
/// ```
#[must_use]
pub fn use_hold_countdown(open: Signal<bool>, secs: u8) -> ReadSignal<u8> {
    let mut left = use_signal(|| secs);
    // Outside the signals, so the effect below reruns for `open` alone.
    let ticking = use_hook(|| CopyValue::new(None::<Task>));
    let stop = move || {
        let mut ticking = ticking;
        if let Ok(mut task) = ticking.try_write()
            && let Some(task) = task.take()
        {
            task.cancel();
        }
    };
    use_effect(move || {
        let is_open = open();
        stop();
        if !is_open {
            return;
        }
        left.set(secs);
        let task = spawn(async move {
            while *left.peek() > 0 {
                entrance::sleep_ms(TICK_MS).await;
                let next = left.peek().saturating_sub(1);
                left.set(next);
            }
        });
        let mut ticking = ticking;
        ticking.set(Some(task));
    });
    use_drop(stop);
    left.into()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use dioxus::dioxus_core::NoOpMutations;

    use super::*;
    use crate::{
        ActionButton, AlertDialog, DialogAction, DialogHostView, use_dialog_host,
        use_overlay_back_stack,
    };

    thread_local! {
        static OPEN: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
        static LEFT: Cell<Option<ReadSignal<u8>>> = const { Cell::new(None) };
    }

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
        let open = use_signal(|| true);
        let left = use_hold_countdown(open, 3);
        OPEN.with(|o| o.set(Some(open)));
        LEFT.with(|l| l.set(Some(left)));
        let label = use_memo(move || match left() {
            0 => "Delete".to_string(),
            n => format!("Delete ({n})"),
        });
        let held = use_memo(move || left() > 0);
        rsx! {
            AlertDialog {
                open,
                title: "Title",
                actions: vec![
                    DialogAction::Dismiss("Cancel".into()),
                    ActionButton::new("Delete")
                        .danger()
                        .live_label(label)
                        .disabled(held)
                        .on_click(|| {})
                        .into(),
                ],
                "Body"
            }
        }
    }

    fn settle(dom: &mut VirtualDom) {
        for _ in 0..8 {
            dom.process_events();
            dom.render_immediate(&mut NoOpMutations);
        }
    }

    /// The `<button>` tag whose text is `text`.
    fn button<'html>(html: &'html str, text: &str) -> &'html str {
        let (before, _) = html.split_once(&format!(">{text}</button>")).unwrap();
        let start = before.rfind("<button").unwrap();
        before.get(start..).unwrap()
    }

    #[test]
    fn an_open_dialog_holds_its_action_disabled_at_the_full_count() {
        // The countdown's timer needs a runtime to be made in; nothing drives it, so no second
        // passes.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let _entered = runtime.enter();
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        settle(&mut dom);
        let html = dioxus_ssr::render(&dom);
        let delete = button(&html, "Delete (3)");
        assert!(delete.contains("disabled"), "{delete}");
        assert!(delete.contains("alert-dialog-action-danger"), "{delete}");
        assert!(!button(&html, "Cancel").contains("disabled"), "{html}");
    }

    #[test]
    fn closing_stops_the_count_where_it_was_and_reopening_starts_it_over() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let _entered = runtime.enter();
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        settle(&mut dom);
        let mut open = OPEN.with(Cell::get).unwrap();
        let left = LEFT.with(Cell::get).unwrap();
        dom.in_runtime(|| open.set(false));
        settle(&mut dom);
        dom.in_runtime(|| assert_eq!(*left.peek(), 3, "a closed dialog keeps its count"));
        dom.in_runtime(|| open.set(true));
        settle(&mut dom);
        dom.in_runtime(|| assert_eq!(*left.peek(), 3, "a reopened dialog starts over"));
    }
}
