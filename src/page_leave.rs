//! Closes an open sheet when the browser's Back or Forward goes to another page. The apps' routers
//! keep their history in memory and [`use_os_back`](crate::use_os_back) closes their top overlay
//! first; a browser's Back is the browser's own, so the page changes and what was open over the
//! one before closes with it. A host that gives each overlay a history entry on the same page
//! (from [`OverlayBackStack::depth`](crate::OverlayBackStack::depth)) keeps closing them one at a
//! time, since those steps leave the path alone.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

/// The next listener's key on the page, unique across instances.
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Sends each time Back or Forward lands on another path than the one the sheet opened on.
const LEAVE_JS: &str = r"
const held = { from: location.pathname };
held.check = () => {
    if (held.from !== null && location.pathname !== held.from) dioxus.send(true);
};
window['__oranguiLeave__ID__'] = held;
window.addEventListener('popstate', held.check);
";

/// Holds the path the sheet opened on again, or none while it is shut.
const LEAVE_FROM_JS: &str = r"
const held = window['__oranguiLeave__ID__'];
if (held) held.from = __OPEN__ ? location.pathname : null;
";

/// Stops one listener.
const LEAVE_DROP_JS: &str = r"
const held = window['__oranguiLeave__ID__'];
if (held) window.removeEventListener('popstate', held.check);
delete window['__oranguiLeave__ID__'];
";

/// Calls `close` when Back or Forward leaves the page an overlay opened on while it `is_open`. The
/// listener goes in at the first open.
pub(crate) fn use_page_leave(is_open: ReadSignal<bool>, close: Callback<()>) {
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed).to_string());
    let mut listening = use_signal(|| false);
    let key = id.clone();
    use_effect(move || {
        let open = is_open();
        if *listening.peek() {
            document::eval(
                &LEAVE_FROM_JS
                    .replace("__ID__", &key)
                    .replace("__OPEN__", if open { "true" } else { "false" }),
            );
        } else if open {
            listening.set(true);
            let script = LEAVE_JS.replace("__ID__", &key);
            spawn(async move {
                let mut left = document::eval(&script);
                while left.recv::<bool>().await.is_ok() {
                    close.call(());
                }
            });
        }
    });
    use_drop(move || {
        if *listening.peek() {
            document::eval(&LEAVE_DROP_JS.replace("__ID__", &id));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_back_or_forward_to_another_path_closes_a_sheet() {
        assert!(LEAVE_JS.contains("addEventListener('popstate', held.check)"));
        assert!(
            LEAVE_JS.contains("held.from !== null && location.pathname !== held.from"),
            "a step on the same page, or a shut sheet, sends nothing: {LEAVE_JS}"
        );
        assert!(LEAVE_FROM_JS.contains("held.from = __OPEN__ ? location.pathname : null;"));
        assert!(LEAVE_DROP_JS.contains("removeEventListener('popstate', held.check)"));
    }
}
