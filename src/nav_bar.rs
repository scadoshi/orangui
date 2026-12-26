//! Sticky site nav shell: brand on the left, links and a trailing item on the right. Below the
//! 60rem breakpoint ([`crate::NAV_FOLD_CSS`] lets a host fold it at a wider one) a hamburger
//! stands in for them and opens a [`MenuDrawer`] along the right edge: the links as its rows, the
//! trailing item at its foot.
//!
//! The shell owns the structure (wrapper, toggle, drawer) and its CSS; the host owns the content
//! via slots: its brand link, its `li` link items, and an optional trailing item (typically
//! [`ThemePicker`]). The host also owns the `open` signal so link `onclick`s can close the
//! drawer after navigating. A tap outside the drawer, Escape or a pull to the right closes it
//! too. A sheet the trailing item opens stacks over the drawer, which is there again when the
//! sheet closes.
//!
//! The links and the trailing item are each mounted in one place at a time. The bar reads which
//! from whether its hamburger shows, so a host that folds wider needs nothing more. A server
//! render and the first frame have them in the bar, so a prerendered page holds its links; at
//! hamburger widths the stylesheet keeps them out of sight until the drawer takes them. That move,
//! and crossing the breakpoint later, mounts them afresh, so what they hold is lost: a sheet or
//! dialog the trailing item has open closes with no slide. Crossing also closes the drawer.
//!
//! [`ThemePicker`]: crate::ThemePicker

use std::sync::atomic::Ordering;

use dioxus::prelude::*;

use crate::nav_hide::use_hide_on_scroll;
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

/// Nav shell whose links and trailing item fold into a side drawer behind a hamburger.
#[component]
pub fn NavBar(
    /// The drawer's open state, host-owned: pass a fresh signal and close it from
    /// your link `onclick`s.
    open: Signal<bool>,
    /// Brand element (the host's home link).
    brand: Element,
    /// Optional content that stays in the bar when the links fold, between the
    /// brand and the toggle, shown only at hamburger widths: typically the
    /// site's `a.nav-cta` pills, whose copies among the links sit in
    /// `li.nav-cta-item` and hide in the drawer. A pill that is one SVG and no text is a
    /// [`NavCtaIcon`].
    /// Wrapped in `div.nav-persistent`, whose children glide.
    persistent: Option<Element>,
    /// Link items (`li` elements): the bar's `ul.nav-links`, or the drawer's rows.
    links: Element,
    /// Optional trailing item after the links (e.g. the theme picker), wrapped in
    /// `div.nav-trailing` in the bar, or the drawer's icon row.
    trailing: Option<Element>,
    /// Whether the bar moves up and fades as the page scrolls down, and comes back the same way
    /// on any scroll up. Only in a browser, for a page that scrolls as a whole, at phone widths:
    /// up to 767px.
    #[props(default)]
    hides_on_scroll: bool,
) -> Element {
    let (folded, toggle) = use_folded();
    use_hide_on_scroll(hides_on_scroll, folded, toggle);
    let parts = NavParts {
        open,
        brand,
        persistent,
        links,
        trailing,
        folded,
        toggle,
    };
    if hides_on_scroll {
        nav_shell("nav-wrapper nav-hides", parts)
    } else {
        nav_bar(parts)
    }
}

/// Whether the hamburger shows, read from the page: `None` until it answers. The second value
/// marks the toggle the page reads. It is set once the bar has mounted in the browser, never in
/// a server render: a prerendered page keeps the server's attributes through hydration, and the
/// server's count of bars is not the browser's.
fn use_folded() -> (Signal<Option<bool>>, Signal<Option<u64>>) {
    let mut folded = use_signal(|| None);
    let mut mark = use_signal(|| None);
    let id = use_hook(|| crate::page_keys::NEXT_ID.fetch_add(1, Ordering::Relaxed));
    use_hook(move || {
        let script = FOLD_JS.replace("__ID__", &id.to_string());
        spawn(async move {
            let mut shows = document::eval(&script);
            while let Ok(now) = shows.recv::<bool>().await {
                folded.set(Some(now));
            }
        });
    });
    use_effect(move || {
        if mark.peek().is_none() {
            mark.set(Some(id));
        }
    });
    use_drop(move || {
        document::eval(&FOLD_DROP_JS.replace("__ID__", &id.to_string()));
    });
    (folded, mark)
}

/// What [`NavBar`] draws from, with whether the hamburger shows read once.
struct NavParts {
    open: Signal<bool>,
    brand: Element,
    persistent: Option<Element>,
    links: Element,
    trailing: Option<Element>,
    /// Whether the hamburger shows, `None` until the page answers.
    folded: Signal<Option<bool>>,
    /// The `data-nav-fold` mark on the toggle, once mounted.
    toggle: Signal<Option<u64>>,
}

/// The bar that stays put as the page scrolls.
fn nav_bar(parts: NavParts) -> Element {
    nav_shell("nav-wrapper", parts)
}

/// The bar itself in a wrapper of class `class`, with every hook [`NavBar`] runs past the fold
/// reader.
fn nav_shell(class: &'static str, parts: NavParts) -> Element {
    let NavParts {
        open,
        brand,
        persistent,
        links,
        trailing,
        folded,
        toggle,
    } = parts;
    let mut open = open;
    // A sheet inside the nav (the theme picker's) reports its layer here, and
    // the nav, a stacking context of its own, rises to it while it shows.
    let lifted = use_signal(|| None::<u32>);
    use_context_provider(|| OverlayLift(lifted));
    // A drawer left open while the window widens past the fold would hold
    // focus behind a hamburger that is no longer there.
    use_effect(move || {
        if folded() == Some(false) && *open.peek() {
            open.set(false);
        }
    });
    // The drawer holds the links and the trailing item while folded, the bar
    // while not and until the page answers.
    let in_drawer = folded() == Some(true);
    let toggle_class = if open() {
        "nav-toggle nav-toggle-open"
    } else {
        "nav-toggle"
    };

    rsx! {
        div {
            class,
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
                    "data-nav-fold": toggle().map(|id| id.to_string()),
                    onclick: move |_| {
                        let next = !open();
                        open.set(next);
                    },
                    span { class: "nav-toggle-bar" }
                    span { class: "nav-toggle-bar" }
                    span { class: "nav-toggle-bar" }
                }
                div { class: "nav-panel",
                    div { class: "nav-panel-inner",
                        if !in_drawer {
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
        MenuDrawer { open, icons: trailing.filter(|_| in_drawer),
            if in_drawer {
                ul { {links} }
            }
        }
    }
}

/// An icon-only `a.nav-cta` pill: one filled 24-unit `path` inside, `label`
/// as the link's accessible name and tooltip. Sits in [`NavBar`]'s
/// `persistent` slot and in a link `li.nav-cta-item` alike; the host closes
/// the drawer from `onclick`.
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
    use crate::{ThemeConfig, ThemePicker};

    thread_local! {
        /// Whether the drawer was still open as the bar last drew.
        static HELD: Cell<Option<bool>> = const { Cell::new(None) };
    }

    /// A trailing item that opens a sheet of its own: a theme picker with its sheet up.
    #[component]
    fn OpenPicker() -> Element {
        let theme = use_signal(ThemeConfig::default);
        let open = use_signal(|| true);
        rsx! {
            button { class: "trailing-item", "T" }
            ThemePicker { theme, open }
        }
    }

    /// What a test bar is: whether the page has said the hamburger shows, and whether it has a
    /// trailing item with a sheet open.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Case {
        folded: Option<bool>,
        trailing: bool,
    }

    /// The bar, open, with one link and maybe a trailing item.
    #[component]
    fn DrawerBar(case: Case) -> Element {
        let open = use_signal(|| true);
        let folded = use_signal(|| case.folded);
        let toggle = use_signal(|| Some(7));
        HELD.with(|held| held.set(Some(*open.peek())));
        nav_bar(NavParts {
            open,
            brand: rsx! { a { "Brand" } },
            persistent: None,
            links: rsx! { li { a { href: "/decks", "Decks" } } },
            trailing: case.trailing.then(|| rsx! { OpenPicker {} }),
            folded,
            toggle,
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
    fn folded_the_drawer_holds_the_links_and_trailing_item() {
        let html = render(FOLDED);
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
    fn unfolded_the_bar_keeps_the_links_and_trailing_item() {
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
    fn until_the_page_answers_the_bar_draws_its_links_once_and_stays_open() {
        HELD.with(|held| held.set(None));
        let html = render(Case {
            folded: None,
            trailing: true,
        });
        assert!(
            html.contains(r#"<ul class="nav-links" data-nav-glide="true"><li><a href="/decks">Decks</a></li></ul><div class="nav-trailing"><button class="trailing-item""#)
                && html.matches("Decks").count() == 1
                && html.matches("trailing-item").count() == 1,
            "drawn once, in the bar: {html}"
        );
        assert!(html.contains(r#"data-nav-fold="7""#), "{html}");
        assert_eq!(HELD.with(Cell::get), Some(true), "it closed unasked");
    }

    #[test]
    fn unfolded_the_bar_draws_the_saved_markup() {
        fn bar() -> Element {
            nav_bar(NavParts {
                open: use_signal(|| false),
                brand: rsx! { a { class: "nav-brand", href: "/", "Brand" } },
                persistent: Some(rsx! { a { class: "nav-cta", href: "/give", "Give" } }),
                links: rsx! {
                    li { a { href: "/decks", "Decks" } }
                    li { a { href: "/about", "About" } }
                },
                trailing: Some(rsx! { button { class: "trailing-item", "T" } }),
                folded: use_signal(|| Some(false)),
                toggle: use_signal(|| None),
            })
        }
        let mut dom = VirtualDom::new(bar);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let saved = include_str!("../tests/html/nav_bar_shut.html");
        assert!(html.starts_with(saved), "{html}");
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
}
