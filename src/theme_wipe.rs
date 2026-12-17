//! Sweeps a newly picked theme across the page.
//!
//! The picker writes a pending theme rather than the real one. A view
//! transition snapshots the page, the theme class is swapped on the host's
//! themed element inside it, and the real theme is committed only once the
//! swap is in, so the re-render lands on a page that already shows it. The
//! `theme-wipe` keyframes in components.css reveal the new snapshot over the
//! old: left to right, except a switch from light to dark, which runs right
//! to left (top to bottom and bottom to top at hamburger widths). Browsers without view transitions, and readers who ask for reduced
//! motion, get the instant swap.
//!
//! Two hooks drive it. [`use_theme_wipe`] serves a site's theme picker: every
//! pick also replays the page's entrance, as the nav logo does, so the logo's
//! animation restarts and [`Replay`] moves and every count-up and decode starts
//! over. [`use_theme_follow`] serves a host whose theme is set from many
//! places, as the app's is: whatever sets it, the displayed theme wipes over.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use dioxus::document::EvalError;
use dioxus::prelude::*;

use crate::{Replay, ThemeConfig};

/// Receives the themed element's selector and the new theme class, and swaps
/// the element onto it inside a view transition. Inside the swap it tells the
/// app to commit the theme and waits for the answer that the app has rendered
/// it, so the new snapshot already holds the new picker label and the nav
/// laid out around it. Tells the app once more when the wipe has finished.
/// Without a wipe, the same exchange runs with no transition around it. A wipe asked for while
/// another sweeps waits for that one to finish, so a change put straight back (a save that
/// fails) sweeps there and back, never cutting the first sweep short with a flash of the page.
const WIPE_JS: &str = r#"
const [selector, next] = await dioxus.recv();
const before = window.__oranguiWipeDone || Promise.resolve();
let done = () => {};
window.__oranguiWipeDone = before.then(() => new Promise((r) => { done = r; }));
// A sweep runs 0.4s; one that never reports its end holds the next no longer than this.
await Promise.race([before, new Promise((r) => setTimeout(r, 1500))]);
const target = document.querySelector(selector);
const root = document.documentElement;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const commit = async () => {
    dioxus.send(true);
    await dioxus.recv();
    // Rendering is held during the swap, so wait on a timer, not a frame.
    await new Promise((r) => setTimeout(r, 20));
};
let wipe = null;
if (target && document.startViewTransition && !still) {
    const swap = async () => {
        Array.from(target.classList).forEach((c) => {
            if (/^theme-.+-(dark|light)$/.test(c)) target.classList.remove(c);
        });
        target.classList.add(next);
        await commit();
    };
    // Light to dark sweeps right to left; every other change left to right.
    const toDark = next.endsWith("-dark") && /theme-\S+-light/.test(target.className);
    root.dataset.wipe = toDark ? "left" : "right";
    // Tells the nav glide to stand down while the snapshots are in charge.
    root.dataset.wiping = "";
    wipe = document.startViewTransition(swap);
    wipe.ready.catch(() => {});
    wipe.finished.finally(() => delete root.dataset.wiping);
    try {
        await wipe.updateCallbackDone;
    } catch (e) {}
} else {
    await commit();
}
if (wipe) {
    try {
        await wipe.finished;
    } catch (e) {}
}
done();
dioxus.send(true);
"#;

/// Restarts the nav logo's entrance animation, as clicking it does, without
/// the scroll to top.
const LOGO_JS: &str = r#"
const logo = document.querySelector(".logo");
if (logo) {
    logo.style.animation = "none";
    void logo.offsetHeight;
    logo.style.animation = "";
}
"#;

/// The two signals to hand [`ThemePicker`](crate::ThemePicker): its `theme`
/// and its `shown`.
///
/// `target` is the selector of the element that carries the theme class
/// (`"body"`, `".theme-wrapper"`). A pick wipes in, and `theme` and `shown`
/// take it inside the transition, so the sweep reveals the picker's new label
/// with the nav already laid out around it; until then the picker keeps
/// showing the old theme. A change to `theme` from elsewhere, such as the
/// stored theme adopted after mount, moves both with it and does not wipe.
#[must_use]
pub fn use_theme_wipe(
    theme: Signal<ThemeConfig>,
    target: &'static str,
) -> (Signal<ThemeConfig>, Signal<ThemeConfig>) {
    let (picked, follow) = use_theme_wipe_follow(theme, target);
    (picked, follow.shown)
}

/// [`use_theme_wipe`] with its state as a [`ThemeFollow`] in place of the
/// bare `shown`, for a site that also opens a [`ThemeSheet`](crate::ThemeSheet):
/// the sheet reads the follower to stay up through a discarded pick's wipe
/// and be gone on the other side of it.
#[must_use]
pub fn use_theme_wipe_follow(
    mut theme: Signal<ThemeConfig>,
    target: &'static str,
) -> (Signal<ThemeConfig>, ThemeFollow) {
    let mut picked = use_signal(|| theme.peek().clone());
    let mut shown = use_signal(|| theme.peek().clone());
    let mut running = use_signal(|| 0u32);
    let armed = use_hook(|| Rc::new(Cell::new(false)));
    // Wipes still running; `shown` is theirs to move until they finish.
    let wiping = use_hook(|| Rc::new(Cell::new(0u32)));
    let wiping_in_sync = Rc::clone(&wiping);
    let replay = try_use_context::<Replay>();

    use_effect(move || {
        let next = picked.read().clone();
        // The first run only subscribes. It can see the stored theme already
        // adopted while `picked` still holds the default, which is not a pick.
        if !armed.replace(true) || *theme.peek() == next {
            return;
        }
        let wiping = Rc::clone(&wiping);
        wiping.set(wiping.get().saturating_add(1));
        running.with_mut(|n| *n = n.saturating_add(1));
        spawn(async move {
            let mut js = document::eval(WIPE_JS);
            // A wipe script that fails leaves the swap to run without the animation.
            let _: Result<(), EvalError> = js.send((target, next.css_class()));
            let _: Result<bool, EvalError> = js.recv::<bool>().await;
            // A later pick supersedes this one and commits itself.
            if *picked.peek() == next {
                theme.set(next.clone());
                shown.set(next);
                if let Some(Replay(mut count)) = replay {
                    count.with_mut(|n| *n = n.saturating_add(1));
                }
                document::eval(LOGO_JS);
            }
            let _: Result<(), EvalError> = js.send(true);
            let _: Result<bool, EvalError> = js.recv::<bool>().await;
            wiping.set(wiping.get().saturating_sub(1));
            running.with_mut(|n| *n = n.saturating_sub(1));
        });
    });

    use_effect(move || {
        let current = theme.read().clone();
        if *picked.peek() != current {
            picked.set(current.clone());
        }
        if wiping_in_sync.get() == 0 && *shown.peek() != current {
            shown.set(current);
        }
    });

    (picked, ThemeFollow { shown, running })
}

/// What a host displays while its theme changes, from [`use_theme_follow`].
///
/// `shown` is the theme to render the host's theme class from; it takes each
/// change inside the transition. [`ThemeFollow::wiping`] says whether a sweep
/// is on screen, for anything that wants to leave inside one or wait for it
/// to end, as the app's Themes sheet does on Back.
#[derive(Clone, Copy, PartialEq)]
pub struct ThemeFollow {
    /// The theme the host currently shows.
    pub shown: Signal<ThemeConfig>,
    running: Signal<u32>,
}

impl fmt::Debug for ThemeFollow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThemeFollow").finish_non_exhaustive()
    }
}

impl ThemeFollow {
    /// True while at least one wipe is still sweeping.
    #[must_use]
    pub fn wiping(&self) -> bool {
        *self.running.read() > 0
    }
}

/// The theme to display, following `theme` through a wipe.
///
/// `target` is the selector of the element that carries the theme class
/// (`".app-shell"`). Every change to `theme` after mount wipes in, and the
/// returned `shown` takes it inside the transition, so a host renders its
/// theme class from it and lets anything set `theme`. A change superseded
/// before its wipe commits is dropped for the later one. Setting `theme` to
/// what the latest wipe is already heading for, as a saved preference echoed
/// back from the server does, starts nothing: a second view transition would
/// cut the running sweep short.
#[must_use]
pub fn use_theme_follow(theme: Signal<ThemeConfig>, target: &'static str) -> ThemeFollow {
    let mut shown = use_signal(|| theme.peek().clone());
    let mut running = use_signal(|| 0u32);
    // Where the latest wipe is heading, which `shown` only reaches once that
    // wipe commits. Going back to the shown theme while a sweep is still on
    // its way elsewhere is a change from this, so it wipes.
    let mut heading = use_signal(|| theme.peek().clone());

    use_effect(move || {
        let next = theme.read().clone();
        if *heading.peek() == next {
            return;
        }
        heading.set(next.clone());
        running.with_mut(|n| *n = n.saturating_add(1));
        spawn(async move {
            let mut js = document::eval(WIPE_JS);
            // A wipe script that fails leaves the swap to run without the animation.
            let _: Result<(), EvalError> = js.send((target, next.css_class()));
            let _: Result<bool, EvalError> = js.recv::<bool>().await;
            if *theme.peek() == next {
                shown.set(next);
            }
            let _: Result<(), EvalError> = js.send(true);
            let _: Result<bool, EvalError> = js.recv::<bool>().await;
            running.with_mut(|n| *n = n.saturating_sub(1));
        });
    });

    ThemeFollow { shown, running }
}
