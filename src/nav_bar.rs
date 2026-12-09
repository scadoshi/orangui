//! Sticky site nav shell: brand on the left, a link panel on the right that
//! collapses behind a hamburger toggle below the 60rem breakpoint ([`crate::NAV_FOLD_CSS`]
//! lets a host fold it at a wider one). With [`NavFold::Drawer`] the hamburger opens a
//! [`MenuDrawer`] instead of the panel.
//!
//! The shell owns the structure (wrapper, toggle, collapsing panel) and its
//! CSS; the host owns the content via slots: its brand link, its `li` link
//! items, and an optional trailing panel item (typically [`ThemePicker`]).
//! The host also owns the `open` signal so link `onclick`s can close the
//! panel after navigating. A tap outside the nav closes it too.
//!
//! The outside tap lands two ways. The open panel renders a transparent
//! `div.nav-backdrop` (`position: fixed`) before `.nav-wrapper`, which eats
//! the tap so the page under it doesn't take it as well. A host that
//! transforms an ancestor of the nav (or gives it a filter, `contain` or
//! `will-change: transform`) makes that ancestor the backdrop's containing
//! block, so the backdrop covers the ancestor rather than the viewport. A
//! document listener covers the rest: a tap that ends outside every
//! `.nav-wrapper` and off the backdrop closes the panel too, whatever the
//! backdrop covers. The kit itself never transforms the wrapper or its
//! ancestors.
//!
//! Overlays stack on the panel. A dialog, sheet or toast an item in
//! the panel opens renders at the app root, outside the nav's DOM, so a tap
//! inside it (its close button, its own dim) would count as outside. The
//! listener ignores a tap that lands in any overlay layer, and while a
//! dialog or sheet is open it does nothing at all: the top layer closes on
//! its own dismissal and the panel under it stays. A sheet that wants the
//! panel folded does that itself through [`NavPanelOpen`], as the
//! [`ThemePicker`] does.
//!
//! [`ThemePicker`]: crate::ThemePicker

use std::sync::atomic::Ordering;

use dioxus::prelude::*;

use crate::{MenuDrawer, OverlayLift};

/// JS run on brand-click by convention: smooth-scroll to top and restart the
/// `.logo` entrance animation. Exported so every surface's brand link shares
/// one copy (`document::eval(BRAND_RESET_JS)`).
pub const BRAND_RESET_JS: &str = r"
    window.scrollTo({ top: 0, behavior: 'smooth' });
    const el = document.querySelector('.logo');
    if (el) {
        el.style.animation = 'none';
        void el.offsetHeight;
        el.style.animation = '';
    }
";

/// Sends once for each tap that ends outside every `.nav-wrapper` and off the
/// `.nav-backdrop` (which closes the panel itself) while a panel is open.
/// Capture phase, so a host handler that stops the event can't hide it, and
/// `pointerup` rather than `click`, which iOS Safari only sends for elements
/// it thinks are clickable. A tap that finds no nav on the page removes the
/// listener. Esc, when nothing else took it and no overlay is open, sends the
/// same way and gives the hamburger focus.
///
/// A tap inside an overlay layer (`AlertDialog`, `BottomSheet`, the toast
/// stack) is not an outside tap, and no tap counts while a dialog or sheet is
/// open: that layer is the top of the stack and its own dismissal closes it,
/// leaving the panel under it in place.
///
/// One listener per document: the remover of the listener in place sits on
/// `window.__oranguiNavAway`, and each mount calls it before adding its own,
/// so a remounted `NavBar` replaces the listener rather than stacking one.
const NAV_AWAY_JS: &str = r#"
const layers = '.alert-dialog-overlay, .alert-dialog, .sheet-backdrop, .bottom-sheet, .toast-container';
const shown = '.alert-dialog[data-state="open"], .sheet-backdrop.show, .bottom-sheet.show';
const away = (e) => {
    if (!document.querySelector('.nav-wrapper')) {
        document.removeEventListener('pointerup', away, true);
        return;
    }
    if (!document.querySelector('.nav-panel-open')) return;
    if (document.querySelector(shown)) return;
    const target = e.target;
    if (!(target instanceof Element) || target.closest('.nav-wrapper, .nav-backdrop, ' + layers)) return;
    dioxus.send(true);
};
const esc = (e) => {
    if (e.key !== 'Escape' || e.defaultPrevented || !document.querySelector('.nav-panel-open') || document.querySelector(shown)) return;
    e.preventDefault();
    dioxus.send(true);
    const toggle = document.querySelector('.nav-wrapper .nav-toggle');
    if (toggle && window.__oranguiFocus) window.__oranguiFocus(toggle); else if (toggle) toggle.focus({ preventScroll: true });
};
if (typeof window.__oranguiNavAway === 'function') window.__oranguiNavAway();
document.addEventListener('pointerup', away, true);
document.addEventListener('keydown', esc);
window.__oranguiNavAway = () => { document.removeEventListener('pointerup', away, true); document.removeEventListener('keydown', esc); };
"#;

/// The folded panel's open state, which [`NavBar`] provides as context so an
/// item inside the panel can fold the menu when it raises an overlay of its
/// own, as [`ThemePicker`] does for its phone-width sheet.
///
/// Inside a [`NavFold::Drawer`]'s trailing item it is a signal of the item's own that nothing
/// reads, so folding it leaves the drawer open under the item's sheet.
///
/// [`ThemePicker`]: crate::ThemePicker
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavPanelOpen(pub Signal<bool>);

/// What the hamburger opens below the fold breakpoint.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NavFold {
    /// The panel drops from the bar, the links over the trailing band.
    #[default]
    Panel,
    /// A [`MenuDrawer`] slides in along the right edge: the links as its rows, the trailing
    /// item at its foot. While the hamburger is hidden the links and the trailing item sit in
    /// the bar as with [`Panel`](Self::Panel). The bar reads which from the hamburger itself, so
    /// a host that folds wider with [`NAV_FOLD_CSS`](crate::NAV_FOLD_CSS) needs nothing more.
    ///
    /// Each is mounted in one place at a time, and only once the page has answered: off the
    /// browser, and on the first frame, the bar draws neither. Crossing the breakpoint moves
    /// them, so what they hold is lost: a sheet or dialog the trailing item has open closes
    /// with no slide. It also closes the drawer.
    Drawer,
}

/// Sends whether the toggle marked `data-nav-fold="__ID__"` shows, on the first frame it is
/// found and again on each resize that changes it. While the toggle is missing it looks again on
/// the next frame, for at most 60 frames in a row, and stops for good once dropped.
const FOLD_JS: &str = r"
const held = { stopped: false, frame: 0, tries: 0, last: null };
const check = () => {
    if (held.stopped) return;
    const toggle = document.querySelector('[data-nav-fold=\'__ID__\']');
    if (!toggle) {
        if (held.tries < 60) { held.tries += 1; held.frame = requestAnimationFrame(check); }
        return;
    }
    held.tries = 0;
    const now = getComputedStyle(toggle).display !== 'none';
    if (now !== held.last) { held.last = now; dioxus.send(now); }
};
held.check = check;
window['__oranguiFold__ID__'] = held;
held.frame = requestAnimationFrame(check);
window.addEventListener('resize', check);
";

/// Stops one fold listener: its resize listener and any frame it is waiting on.
const FOLD_DROP_JS: &str = r"
const held = window['__oranguiFold__ID__'];
if (held) {
    held.stopped = true;
    cancelAnimationFrame(held.frame);
    window.removeEventListener('resize', held.check);
}
delete window['__oranguiFold__ID__'];
";

/// Scrolls the open panel's link list back to its top, now and again once
/// the panel has finished growing.
const LIST_TOP_JS: &str = "const top = () => { const l = document.querySelector('.nav-panel-open .nav-links'); if (l) l.scrollTop = 0; }; top(); setTimeout(top, 300);";

/// Nav shell with a hamburger-collapsing link panel.
#[component]
pub fn NavBar(
    /// Panel open state, host-owned: pass a fresh signal and close it from
    /// your link `onclick`s.
    open: Signal<bool>,
    /// Brand element (the host's home link).
    brand: Element,
    /// Optional content pinned outside the collapsing panel, between the
    /// brand and the toggle, shown only at hamburger widths: typically the
    /// site's `a.nav-cta` pills, whose panel copies sit in `li.nav-cta-item`
    /// and hide there. A pill that is one SVG and no text is a
    /// [`NavCtaIcon`].
    /// Wrapped in `div.nav-persistent`, whose children glide.
    persistent: Option<Element>,
    /// Link items (`li` elements) rendered inside the panel's `ul.nav-links`.
    links: Element,
    /// Optional trailing panel item after the links (e.g. the theme picker),
    /// wrapped in `div.nav-trailing`, which at hamburger widths is the
    /// folded menu's solid footer band, or a [`NavFold::Drawer`]'s icon row.
    trailing: Option<Element>,
    /// What the hamburger opens: the drop-down panel, or a side drawer. Read once, at mount.
    #[props(default)]
    fold: NavFold,
) -> Element {
    let (folded, toggle) = use_folded(fold);
    nav_bar(NavParts {
        open,
        brand,
        persistent,
        links,
        trailing,
        fold,
        folded,
        toggle,
    })
}

/// Whether the hamburger shows, read from the page: `None` until it answers, and always for a
/// [`NavFold::Panel`], which never asks. A bar keeps the fold it mounted with. The second value
/// marks the toggle the page reads.
fn use_folded(fold: NavFold) -> (Signal<Option<bool>>, Option<u64>) {
    let mut folded = use_signal(|| None);
    let id = use_hook(|| {
        (fold == NavFold::Drawer).then(|| crate::page_keys::NEXT_ID.fetch_add(1, Ordering::Relaxed))
    });
    use_hook(move || {
        if let Some(id) = id {
            let script = FOLD_JS.replace("__ID__", &id.to_string());
            spawn(async move {
                let mut shows = document::eval(&script);
                while let Ok(now) = shows.recv::<bool>().await {
                    folded.set(Some(now));
                }
            });
        }
    });
    use_drop(move || {
        if let Some(id) = id {
            document::eval(&FOLD_DROP_JS.replace("__ID__", &id.to_string()));
        }
    });
    (folded, id)
}

/// What [`NavBar`] draws from, with whether the hamburger shows read once.
struct NavParts {
    open: Signal<bool>,
    brand: Element,
    persistent: Option<Element>,
    links: Element,
    trailing: Option<Element>,
    fold: NavFold,
    /// Whether the hamburger shows, `None` until the page answers.
    folded: Signal<Option<bool>>,
    /// The `data-nav-fold` mark on the toggle, for a [`NavFold::Drawer`].
    toggle: Option<u64>,
}

/// The bar itself, with every hook [`NavBar`] runs past the fold reader.
fn nav_bar(parts: NavParts) -> Element {
    let NavParts {
        open,
        brand,
        persistent,
        links,
        trailing,
        fold,
        folded,
        toggle,
    } = parts;
    let drawer = fold == NavFold::Drawer;
    let mut open = open;
    use_context_provider(|| NavPanelOpen(open));
    // A sheet inside the nav (the theme picker's) reports its layer here, and
    // the nav, a stacking context of its own, rises to it while it shows.
    let lifted = use_signal(|| None::<u32>);
    use_context_provider(|| OverlayLift(lifted));
    use_future(move || async move {
        let mut away = document::eval(NAV_AWAY_JS);
        while away.recv::<bool>().await.is_ok() {
            open.set(false);
        }
    });
    // The list opens at its top: a scroller that grows from nothing can
    // come up scrolled to its end, with the first row cut off.
    use_effect(move || {
        if open() {
            document::eval(LIST_TOP_JS);
        }
    });
    // A drawer left open while the window widens past the fold would hold
    // focus behind a hamburger that is no longer there.
    use_effect(move || {
        if drawer && folded() == Some(false) && *open.peek() {
            open.set(false);
        }
    });
    // A drawer fold opens the drawer, which holds the links and the trailing
    // item while folded; the panel stays shut, so unfolded it is the bar's
    // inline links and trailing item alone. Until the page answers, neither.
    let in_drawer = drawer && folded() == Some(true);
    let in_bar = !drawer || folded() == Some(false);
    let panel_class = if open() && !drawer {
        "nav-panel nav-panel-open"
    } else {
        "nav-panel"
    };
    let toggle_class = if open() {
        "nav-toggle nav-toggle-open"
    } else {
        "nav-toggle"
    };

    rsx! {
        // A tap anywhere outside the nav closes the open panel. It sits under
        // the nav, so the panel's own links and the toggle still take clicks.
        if open() && !drawer {
            div { class: "nav-backdrop", onclick: move |_| open.set(false) }
        }
        div {
            class: "nav-wrapper",
            style: lifted().map(|z| format!("z-index: {z};")),
            nav {
                {brand}
                if let Some(p) = persistent {
                    div { class: "nav-persistent", "data-nav-glide": "true", {p} }
                }
                button {
                    r#type: "button",
                    class: "{toggle_class}",
                    aria_label: "Toggle navigation menu",
                    aria_expanded: "{open()}",
                    "data-nav-fold": toggle.map(|id| id.to_string()),
                    onclick: move |_| {
                        let next = !open();
                        open.set(next);
                    },
                    span { class: "nav-toggle-bar" }
                    span { class: "nav-toggle-bar" }
                    span { class: "nav-toggle-bar" }
                }
                div { class: "{panel_class}",
                    div { class: "nav-panel-inner",
                        if in_bar {
                            ul { class: "nav-links", "data-nav-glide": "true", {links.clone()} }
                            if let Some(t) = trailing.clone() {
                                div { class: "nav-trailing", {t} }
                            }
                        }
                    }
                }
            }
        }
        // Outside the wrapper, so the drawer is fixed to the window whatever
        // the bar does to its own box.
        if drawer {
            MenuDrawer {
                open,
                icons: trailing
                    .filter(|_| in_drawer)
                    .map(|t| rsx! {
                        DrawerTrailing { {t} }
                    }),
                if in_drawer {
                    ul { {links} }
                }
            }
        }
    }
}

/// The trailing item inside the drawer. A sheet it opens (a [`ThemePicker`](crate::ThemePicker)'s)
/// folds the nav through [`NavPanelOpen`]; here that signal is the item's own, so the drawer
/// stays open under the sheet and is there again when the sheet closes.
#[component]
fn DrawerTrailing(children: Element) -> Element {
    use_context_provider(|| NavPanelOpen(Signal::new(true)));
    children
}

/// An icon-only `a.nav-cta` pill: one filled 24-unit `path` inside, `label`
/// as the link's accessible name and tooltip. Sits in [`NavBar`]'s
/// `persistent` slot and in a panel `li.nav-cta-item` alike; the host closes
/// the panel from `onclick`.
#[component]
pub fn NavCtaIcon(
    href: &'static str,
    label: &'static str,
    path: &'static str,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        a {
            class: "nav-cta nav-cta-icon",
            href,
            "aria-label": label,
            title: label,
            onclick: move |event| {
                if let Some(handler) = &onclick {
                    handler.call(event);
                }
            },
            svg {
                view_box: "0 0 24 24",
                "aria-hidden": "true",
                path { d: path }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// Whether the drawer was still open after a nested sheet folded the nav.
        static HELD: Cell<Option<bool>> = const { Cell::new(None) };
    }

    /// A trailing item that does what a theme picker does as its sheet opens: folds the nav.
    #[component]
    fn FoldsTheNav() -> Element {
        if let Some(NavPanelOpen(mut nav)) = try_use_context::<NavPanelOpen>() {
            use_hook(move || nav.set(false));
        }
        rsx! { button { class: "trailing-item", "T" } }
    }

    /// What a test bar is: whether the page has said the hamburger shows, and whether it has a
    /// trailing item that folds the nav.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Case {
        folded: Option<bool>,
        trailing: bool,
    }

    /// The bar, open, as a drawer fold, with one link and maybe a trailing item.
    #[component]
    fn DrawerBar(case: Case) -> Element {
        let open = use_signal(|| true);
        let folded = use_signal(|| case.folded);
        HELD.with(|held| held.set(Some(*open.peek())));
        nav_bar(NavParts {
            open,
            brand: rsx! { a { "Brand" } },
            persistent: None,
            links: rsx! { li { a { href: "/decks", "Decks" } } },
            trailing: case.trailing.then(|| rsx! { FoldsTheNav {} }),
            fold: NavFold::Drawer,
            folded,
            toggle: Some(7),
        })
    }

    /// Renders the bar, lets its effects run, and draws it again.
    fn render(case: Case) -> String {
        let mut dom = VirtualDom::new_with_props(DrawerBar, DrawerBarProps { case });
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let _entered = runtime.enter();
        dom.rebuild_in_place();
        for _ in 0..4 {
            dom.process_events();
            dom.mark_dirty(ScopeId::APP);
            dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        }
        dioxus_ssr::render(&dom)
    }

    const FOLDED: Case = Case {
        folded: Some(true),
        trailing: true,
    };
    const UNFOLDED: Case = Case {
        folded: Some(false),
        trailing: true,
    };

    #[test]
    fn folded_a_drawer_fold_holds_the_links_and_trailing_item_and_the_panel_stays_shut() {
        let html = render(FOLDED);
        assert!(!html.contains("nav-backdrop"), "{html}");
        assert!(!html.contains("nav-panel-open"), "{html}");
        assert!(
            html.contains(r#"class="sheet-form sheet-form-side""#),
            "{html}"
        );
        assert!(
            html.contains(
                r#"<nav class="menu-rows"><ul><li><a href="/decks">Decks</a></li></ul></nav>"#
            ),
            "{html}"
        );
        assert!(
            html.contains(r#"<div class="menu-icons"><button class="trailing-item""#),
            "{html}"
        );
        assert_eq!(
            html.matches("Decks").count(),
            1,
            "the links mount once: {html}"
        );
        assert_eq!(
            html.matches("trailing-item").count(),
            1,
            "the trailing item mounts once: {html}"
        );
        assert!(!html.contains("nav-links"), "{html}");
    }

    #[test]
    fn unfolded_a_drawer_fold_keeps_the_links_and_trailing_item_in_the_bar() {
        let html = render(UNFOLDED);
        assert!(
            html.contains(r#"<ul class="nav-links" data-nav-glide="true"><li><a href="/decks">Decks</a></li></ul><div class="nav-trailing"><button class="trailing-item""#),
            "{html}"
        );
        assert_eq!(
            html.matches("Decks").count(),
            1,
            "the links mount once: {html}"
        );
        assert_eq!(
            html.matches("trailing-item").count(),
            1,
            "the trailing item mounts once: {html}"
        );
        assert!(!html.contains("menu-icons"), "{html}");
    }

    #[test]
    fn until_the_page_answers_a_drawer_fold_mounts_its_links_nowhere_and_stays_open() {
        HELD.with(|held| held.set(None));
        let html = render(Case {
            folded: None,
            trailing: true,
        });
        assert!(!html.contains("Decks"), "{html}");
        assert!(!html.contains("trailing-item"), "{html}");
        assert!(html.contains(r#"data-nav-fold="7""#), "{html}");
        assert_eq!(HELD.with(Cell::get), Some(true), "it closed unasked");
    }

    #[test]
    fn a_sheet_the_trailing_item_opens_leaves_the_drawer_open() {
        HELD.with(|held| held.set(None));
        let _html = render(FOLDED);
        assert_eq!(
            HELD.with(Cell::get),
            Some(true),
            "the drawer folded with the sheet"
        );
    }

    #[test]
    fn a_drawer_open_as_the_window_widens_past_the_fold_closes() {
        let bare = |folded| Case {
            folded,
            trailing: false,
        };
        HELD.with(|held| held.set(None));
        let _html = render(bare(Some(true)));
        assert_eq!(HELD.with(Cell::get), Some(true), "folded, it stays open");
        let _html = render(bare(Some(false)));
        assert_eq!(HELD.with(Cell::get), Some(false), "unfolded, it closes");
    }

    #[test]
    fn the_fold_is_read_from_whether_the_marked_toggle_shows() {
        assert!(
            FOLD_JS.contains("getComputedStyle(toggle).display !== 'none'"),
            "{FOLD_JS}"
        );
        assert!(
            FOLD_JS.contains("if (now !== held.last)"),
            "only on a change"
        );
        assert!(FOLD_JS.contains("addEventListener('resize', check)"));
    }

    /// A text check on the scripts: the search for a missing toggle is capped, and the drop
    /// stops it, cancels its frame and removes its resize listener.
    #[test]
    fn the_fold_search_is_capped_and_stops_on_drop() {
        assert!(
            FOLD_JS.contains("if (held.stopped) return;"),
            "the loop reads the flag first: {FOLD_JS}"
        );
        assert!(
            FOLD_JS.contains("if (held.tries < 60) { held.tries += 1; held.frame = requestAnimationFrame(check); }"),
            "{FOLD_JS}"
        );
        assert_eq!(
            FOLD_JS.matches("requestAnimationFrame(").count(),
            2,
            "every frame it asks for is held for the drop: {FOLD_JS}"
        );
        assert_eq!(
            FOLD_JS
                .matches("held.frame = requestAnimationFrame")
                .count(),
            2
        );
        for stop in [
            "held.stopped = true;",
            "cancelAnimationFrame(held.frame);",
            "window.removeEventListener('resize', held.check);",
        ] {
            assert!(FOLD_DROP_JS.contains(stop), "{stop} in {FOLD_DROP_JS}");
        }
    }

    #[test]
    fn the_away_listener_skips_the_nav_and_its_backdrop() {
        assert!(NAV_AWAY_JS.contains(".nav-wrapper, .nav-backdrop"));
        assert!(NAV_AWAY_JS.contains(".nav-panel-open"));
        assert!(NAV_AWAY_JS.contains("removeEventListener"));
    }

    /// A text check on the script: it keeps one listener per document by
    /// calling the stored remover before adding its own and storing the new one.
    #[test]
    fn the_away_listener_replaces_the_one_before_it() {
        let remover = "window.__oranguiNavAway";
        let calls = NAV_AWAY_JS.find(&format!("{remover}()"));
        let adds = NAV_AWAY_JS.find("document.addEventListener('pointerup', away, true)");
        let stores = NAV_AWAY_JS.find(&format!(
            "{remover} = () => {{ document.removeEventListener('pointerup', away, true); document.removeEventListener('keydown', esc); }}"
        ));
        assert!(
            calls < adds,
            "the previous remover runs before the new listener is added"
        );
        assert!(
            adds < stores,
            "the new remover is stored after the listener is added"
        );
        assert!(stores.is_some(), "the remover is stored on the window");
    }

    #[test]
    fn esc_closes_the_open_panel_and_gives_the_toggle_focus() {
        assert!(
            NAV_AWAY_JS.contains("if (e.key !== 'Escape' || e.defaultPrevented || !document.querySelector('.nav-panel-open') || document.querySelector(shown)) return;"),
            "only the open panel, never under an overlay: {NAV_AWAY_JS}"
        );
        assert!(
            NAV_AWAY_JS.contains("dioxus.send(true);\n    const toggle = document.querySelector('.nav-wrapper .nav-toggle');"),
            "{NAV_AWAY_JS}"
        );
        assert!(
            NAV_AWAY_JS
                .contains("if (toggle && window.__oranguiFocus) window.__oranguiFocus(toggle);"),
            "{NAV_AWAY_JS}"
        );
    }

    #[test]
    fn the_away_listener_leaves_the_panel_under_an_open_overlay() {
        for layer in [
            ".alert-dialog-overlay",
            ".alert-dialog",
            ".sheet-backdrop",
            ".bottom-sheet",
            ".toast-container",
        ] {
            assert!(
                NAV_AWAY_JS.contains(layer),
                "{layer} is not an ignored layer"
            );
        }
        assert!(NAV_AWAY_JS.contains(r#".alert-dialog[data-state="open"]"#));
        assert!(NAV_AWAY_JS.contains(".bottom-sheet.show"));
    }
}
