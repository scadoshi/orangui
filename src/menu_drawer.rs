//! An app's menu as a drawer along the right edge at every width: the host's rows, separate and a small gap apart, over a row of icon squares at its foot. It floats raised over the page's dim and blur, slides in from the right and is pulled right, or tapped outside, to close.
//!
//! The host keeps what the menu holds: its routes, which row stands for the screen on view, and what each square does. [`MenuRow`] and [`MenuSquare`] are the row and square drawn the menu's way; a host's own list of links (`ul > li > a`, as [`NavBar`](crate::NavBar) takes) draws as rows too, the one marked `aria-current="page"` lit. A square that stands for the screen on view lights the same way, so every row and square stays in its place on every screen. A square's tap area is 44px around its 36px box, and a keyboard's focus rings a row or square in the accent.

use dioxus::prelude::*;

use crate::held_enter::install_held_enter;
use crate::js_str::js_str;
use crate::press_hold::HOLD_SENT_JS;
use crate::sheet_exit::{MenuContents, SheetExits};
use crate::{BottomSheet, SheetFrame, SheetWide};

/// Installs, once a page, the open menu's keys: ↓ or j moves the focus to the next row or square,
/// ↑ or k to the one before, from the first row when the focus is not in the menu yet, and the
/// page under the menu hears none of them. While a sheet over the menu is up, one drawn
/// after it or any other that holds the focus, the keys are that sheet's, and while a dialog is
/// open they are the dialog's.
const MENU_KEYS_JS: &str = r"if (!window.__oranguiMenuKeys) { window.__oranguiMenuKeys = true; document.addEventListener('keydown', (e) => { if (e.ctrlKey || e.altKey || e.metaKey) return; const a = document.activeElement; if (a && ['INPUT', 'TEXTAREA', 'SELECT'].includes(a.tagName)) return; const dir = { ArrowDown: 1, j: 1, ArrowUp: -1, k: -1 }[e.key]; if (!dir) return; if (document.querySelector('.menu-over .bottom-sheet.show')) return; if (document.querySelector('.alert-dialog[data-state=open]')) return; const body = [...document.querySelectorAll('.bottom-sheet.show .menu-drawer-body')].pop(); if (!body) return; const own = a && a.closest('.bottom-sheet.show'); if (own && !own.contains(body)) return; const stops = [...body.querySelectorAll('.menu-rows button, .menu-rows a[href], .menu-icons button')].filter((el) => el.offsetParent !== null && !el.disabled); if (!stops.length) return; e.preventDefault(); e.stopImmediatePropagation(); const at = stops.indexOf(a); const next = at < 0 ? stops[0] : stops[Math.min(stops.length - 1, Math.max(0, at + dir))]; next.focus(); }, true); }";

/// Installs, once a page, the hold on a double tap that closes a sheet: for 430ms after the × or
/// the backdrop of any open sheet is pressed, or the menu's Themes square, a clear layer under
/// the toasts takes every other press, so the second one lands neither on what the sheet covered
/// nor on what slides under the finger. A press on anything else in a sheet, such as its Save, puts
/// the layer up only if the sheet shuts or leaves the page within those 430ms, and until they end,
/// so two presses on a stepper stay two. A wheel or a drag begun on the layer scrolls nothing, and
/// a mouse drag begun there selects no text. A press on one of the menu's rows or other squares
/// holds nothing, since the next one is meant for the page it opened, and nor does a key's, whose
/// click has no `detail`. What a host's own popup closes by, named with [`use_press_hold`], holds
/// as a sheet's × does. A press the page delivers late is held by when it was sent
/// ([`HOLD_SENT_JS`]).
const MENU_HOLD_JS: &str = r"if (!window.__oranguiMenuHold) { window.__oranguiMenuHold = true; document.addEventListener('click', (e) => { if (!e.detail) return; const own = [...(window.__oranguiHoldClosers || [])].find((s) => e.target.closest(s)); const close = own || e.target.closest('.bottom-sheet.show > .sheet-header .sheet-close') || e.target.closest('.sheet-backdrop.show') || e.target.closest('.menu-icons [data-action=themes]'); const sheet = !close && !e.target.closest('.menu-drawer-body') && e.target.closest('.bottom-sheet.show'); const x = close || sheet; if (!x) return; const hold = document.createElement('div'); hold.style.cssText = 'position: fixed; inset: 0; z-index: 9000; touch-action: none'; const from = performance.now(); hold.addEventListener('wheel', (w) => w.preventDefault(), { passive: false }); hold.addEventListener('mousedown', (m) => m.preventDefault()); if (sheet) { const shut = new MutationObserver(() => { if (sheet.isConnected && sheet.classList.contains('show')) return; shut.disconnect(); document.body.append(hold); window.__oranguiHoldSent(hold, from); }); shut.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] }); setTimeout(() => shut.disconnect(), 430); } else { document.body.append(hold); window.__oranguiHoldSent(hold, from); } setTimeout(() => hold.remove(), 430); }, true); }";

/// Installs, once a page, the hold on a double tap that closes a sheet or a named popup, and the
/// one on a held Enter that opens or closes a sheet or a menu ([`install_held_enter`]).
pub(crate) fn install_menu_hold() {
    document::eval(HOLD_SENT_JS);
    document::eval(MENU_HOLD_JS);
    install_held_enter();
}

/// Keeps the second press of a double tap that closes a host's own popup off the page behind it,
/// with the same clear layer a sheet's × puts up: for 430ms after a press on anything `closers`
/// matches, every press lands on the layer, which sits under the toasts. A sheet
/// ([`BottomSheet`]) and a dialog ([`AlertDialog`](crate::AlertDialog)) already hold, so this is
/// for a popup the host draws itself.
///
/// `closers` is a selector for whatever closes the popup at a press: its ×, its dim, a pick that
/// ends it. Every press on one holds, whether or not it closed anything, so name only what closes
/// it. It has to be a valid selector and may hold any quotes. A key's press holds nothing, so
/// Escape through a script's `click()` doesn't either. The selector stays with the page once the
/// caller has mounted, and naming it again adds nothing.
///
/// # Examples
///
/// ```
/// # use dioxus::prelude::*;
/// use orangui::use_press_hold;
///
/// #[component]
/// fn YearPopup(open: Signal<bool>) -> Element {
///     use_press_hold(".year-close, .year-dim");
///     rsx! {
///         if open() {
///             div { class: "year-dim", onclick: move |_| open.set(false) }
///             div { class: "year-popup",
///                 button { class: "year-close", onclick: move |_| open.set(false), "×" }
///             }
///         }
///     }
/// }
/// ```
pub fn use_press_hold(closers: &'static str) {
    use_hook(|| {
        install_menu_hold();
        document::eval(&hold_closers_js(closers));
    });
}

/// The script that adds `closers` to the selectors [`MENU_HOLD_JS`] holds a press on.
fn hold_closers_js(closers: &str) -> String {
    format!(
        "(window.__oranguiHoldClosers ||= new Set()).add({});",
        js_str(closers)
    )
}

/// The menu drawer, open while `open` is: `children` as its rows in `nav.menu-rows`, then `icons`
/// in `div.menu-icons` at the foot. Its header carries `title` and a ×. While it is open, ↓ and j
/// move the focus down its rows and squares, ↑ and k back up.
///
/// A sheet a row or square holds, such as the one in a [`ThemePicker`](crate::ThemePicker), is
/// drawn after the drawer in `div.menu-over`, so it covers the drawer, header included, and closes
/// first. What that sheet holds is mounted under the drawer, not under the row or square: a
/// context it reads has to be provided above the `MenuDrawer`.
#[component]
pub fn MenuDrawer(
    /// Open state, host-owned: a row that navigates closes it.
    open: Signal<bool>,
    /// The header's title.
    #[props(default = "Menu".to_owned())]
    title: String,
    /// The rows: [`MenuRow`]s, or a `ul` of link items.
    children: Element,
    /// The icon squares at the foot ([`MenuSquare`]s).
    #[props(default)]
    icons: Option<Element>,
) -> Element {
    use_hook(|| {
        document::eval(MENU_KEYS_JS);
    });
    let sheets = use_signal(Vec::new);
    rsx! {
        SheetFrame { wide: SheetWide::Side,
            BottomSheet { open, title, closable: true,
                div { class: "menu-drawer-body",
                    MenuContents { sheets,
                        nav { class: "menu-rows", {children} }
                        if let Some(icons) = icons {
                            div { class: "menu-icons", {icons} }
                        }
                    }
                }
            }
        }
        SheetExits { sheets }
    }
}

/// One row of a [`MenuDrawer`]: `label` on a filled squircle across the drawer, cut short with an
/// ellipsis, lit in the accent and marked the current page when `lit`.
#[component]
pub fn MenuRow(
    /// The row's text, one line.
    label: String,
    /// Whether the row stands for the screen on view.
    #[props(default)]
    lit: bool,
    /// Runs on a tap or click: the host navigates, or closes the drawer on its own screen.
    onclick: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: if lit { "menu-row on" } else { "menu-row" },
            r#type: "button",
            "aria-current": lit.then_some("page"),
            onclick: move |_| onclick.call(()),
            span { "{label}" }
        }
    }
}

/// One icon square at a [`MenuDrawer`]'s foot: `children` (an icon) on a small filled squircle,
/// `label` its accessible name and tooltip. `action` sets `data-action`, the hook a page key
/// presses it by (`"themes"` for [`THEMES_ACTION`](crate::THEMES_ACTION)). `lit` lights it in the
/// accent and marks it the current page, as a lit [`MenuRow`], for the square of the screen on
/// view (Settings on Settings), which stays in its place rather than hiding.
#[component]
pub fn MenuSquare(
    /// Its accessible name and tooltip, since the square shows only an icon.
    label: String,
    /// Runs on a tap or click.
    onclick: EventHandler<()>,
    /// The `data-action` a page key presses it by, if any.
    #[props(default)]
    action: Option<String>,
    /// Whether the square stands for the screen on view.
    #[props(default)]
    lit: bool,
    /// The icon.
    children: Element,
) -> Element {
    rsx! {
        button {
            class: if lit { "menu-square on" } else { "menu-square" },
            r#type: "button",
            "aria-current": lit.then_some("page"),
            "aria-label": "{label}",
            title: "{label}",
            "data-action": action,
            onclick: move |_| onclick.call(()),
            {children}
        }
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

    #[test]
    fn a_menu_is_a_side_drawer_of_rows_over_its_icon_squares() {
        let html = render(|| {
            let open = use_signal(|| true);
            rsx! {
                MenuDrawer { open,
                    icons: rsx! {
                        MenuSquare { label: "Settings", onclick: |()| {}, "S" }
                        MenuSquare { label: "Theme", action: "themes", onclick: |()| {}, "T" }
                    },
                    MenuRow { label: "Home", onclick: |()| {} }
                    MenuRow { label: "Pull-ups", lit: true, onclick: |()| {} }
                }
            }
        });
        assert!(
            html.contains(r#"class="sheet-form sheet-form-side""#),
            "{html}"
        );
        assert!(html.contains("Menu"), "{html}");
        let rows = html.find(r#"class="menu-rows""#);
        let icons = html.find(r#"class="menu-icons""#);
        assert!(rows.is_some() && rows < icons, "rows over icons: {html}");
        assert!(
            html.contains(r#"<button class="menu-row on" type="button" aria-current="page"><span>Pull-ups</span>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<button class="menu-row" type="button"><span>Home</span>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"aria-label="Theme" title="Theme" data-action="themes""#),
            "{html}"
        );
    }

    /// The CSS stretches the sheet's wrapper by `:has(> .menu-drawer-body)`, so the body has to
    /// be the wrapper's only child.
    #[test]
    fn the_drawer_body_is_the_only_child_of_the_sheet_s_wrapper() {
        let html = render(|| {
            let open = use_signal(|| true);
            rsx! {
                MenuDrawer { open,
                    MenuRow { label: "Home", onclick: |()| {} }
                }
            }
        });
        assert!(
            html.contains(r#"<div class="sheet-content"><div class="flex-col" style="gap: 0.5rem;"><div class="menu-drawer-body">"#),
            "{html}"
        );
        assert!(
            html.contains("</nav></div></div></div>"),
            "the wrapper closes right after the body: {html}"
        );
        assert!(
            crate::COMPONENTS_CSS.contains(".sheet-content > .flex-col:has(> .menu-drawer-body) {")
        );
    }

    #[test]
    fn a_menu_with_no_icons_draws_no_icon_row() {
        let html = render(|| {
            let open = use_signal(|| true);
            rsx! {
                MenuDrawer { open, title: "Go to",
                    MenuRow { label: "Home", onclick: |()| {} }
                }
            }
        });
        assert!(!html.contains("menu-icons"), "{html}");
        assert!(html.contains("Go to"), "{html}");
    }

    #[test]
    fn the_square_of_the_screen_on_view_stays_and_lights() {
        let html = render(|| {
            let open = use_signal(|| true);
            rsx! {
                MenuDrawer { open,
                    icons: rsx! {
                        MenuSquare { label: "Settings", lit: true, onclick: |()| {}, "S" }
                        MenuSquare { label: "Theme", onclick: |()| {}, "T" }
                    },
                    MenuRow { label: "Home", onclick: |()| {} }
                }
            }
        });
        assert!(
            html.contains(r#"<button class="menu-square on" type="button" aria-current="page" aria-label="Settings""#),
            "{html}"
        );
        assert!(
            html.contains(r#"<button class="menu-square" type="button" aria-label="Theme""#),
            "{html}"
        );
    }

    /// A square that holds a sheet of its own, up, in a frame or bare.
    #[component]
    fn SheetSquare(framed: bool) -> Element {
        let open = use_signal(|| true);
        let sheet = rsx! { BottomSheet { open, title: "Themes", closable: true, p { "inside" } } };
        rsx! {
            MenuSquare { label: "Theme", onclick: |()| {}, "T" }
            if framed {
                SheetFrame { wide: SheetWide::Drawer, {sheet} }
            } else {
                {sheet}
            }
        }
    }

    /// The menu over a [`SheetSquare`], which goes away while `held` is false.
    #[component]
    fn SheetMenu(framed: bool, held: bool) -> Element {
        let open = use_signal(|| true);
        let mut keeps = use_signal(|| true);
        use_effect(move || keeps.set(held));
        rsx! {
            MenuDrawer { open,
                icons: rsx! {
                    if keeps() {
                        SheetSquare { framed }
                    }
                },
                MenuRow { label: "Home", onclick: |()| {} }
            }
        }
    }

    /// Renders the menu, lets its effects run, and draws it again.
    fn settle(framed: bool, held: bool) -> String {
        let mut dom = VirtualDom::new_with_props(SheetMenu, SheetMenuProps { framed, held });
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let _entered = runtime.enter();
        dom.rebuild_in_place();
        for _ in 0..4 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        }
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_sheet_a_square_holds_is_drawn_after_the_drawer() {
        for framed in [true, false] {
            let html = settle(framed, true);
            let (drawer, over) = html
                .split_once(r#"<div class="menu-over">"#)
                .unwrap_or_else(|| panic!("no sheet over the drawer: {html}"));
            assert!(
                drawer.contains("menu-icons") && !drawer.contains("inside"),
                "{html}"
            );
            assert!(
                over.contains("inside") && html.matches("<p>inside</p>").count() == 1,
                "drawn once: {html}"
            );
            assert_eq!(over.contains("sheet-form-drawer"), framed, "{html}");
        }
    }

    #[test]
    fn a_sheet_goes_with_the_square_that_holds_it() {
        let html = settle(true, false);
        assert!(!html.contains("menu-over"), "{html}");
        assert!(html.contains("menu-icons"), "{html}");
    }

    #[test]
    fn a_sheet_over_the_drawer_layers_above_it_and_takes_its_keys() {
        assert!(crate::COMPONENTS_CSS.contains("--overlay-z: 202;"));
        assert!(
            MENU_KEYS_JS
                .contains("if (document.querySelector('.menu-over .bottom-sheet.show')) return;")
                && MENU_KEYS_JS.contains("if (own && !own.contains(body)) return;"),
            "{MENU_KEYS_JS}"
        );
    }

    #[test]
    fn a_dialog_over_the_drawer_keeps_its_keys() {
        let (before, _) = MENU_KEYS_JS
            .split_once("const body = ")
            .expect("the script looks for the open menu");
        assert!(
            before
                .contains("if (document.querySelector('.alert-dialog[data-state=open]')) return;"),
            "before the menu moves the focus: {MENU_KEYS_JS}"
        );
    }

    #[test]
    fn a_second_tap_on_a_popup_s_own_closers_lands_on_nothing() {
        assert_eq!(
            hold_closers_js(r#".year-close, [data-close="year"]"#),
            r#"(window.__oranguiHoldClosers ||= new Set()).add(".year-close, [data-close=\"year\"]");"#
        );
        for part in [
            "[...(window.__oranguiHoldClosers || [])].find((s) => e.target.closest(s))",
            "const close = own || ",
        ] {
            assert!(MENU_HOLD_JS.contains(part), "{part}: {MENU_HOLD_JS}");
        }
    }

    #[test]
    fn there_is_one_hold_on_the_page_whoever_asks_for_it() {
        assert_eq!(
            MENU_HOLD_JS.matches("createElement('div')").count(),
            1,
            "{MENU_HOLD_JS}"
        );
        assert!(!hold_closers_js(".year-close").contains("createElement"));
    }

    #[test]
    fn a_second_tap_on_the_menu_s_close_lands_on_nothing() {
        for part in [
            "if (!e.detail) return;",
            "e.target.closest('.bottom-sheet.show > .sheet-header .sheet-close')",
            "inset: 0; z-index: 9000",
            "setTimeout(() => hold.remove(), 430)",
        ] {
            assert!(MENU_HOLD_JS.contains(part), "{part}: {MENU_HOLD_JS}");
        }
    }

    #[test]
    fn a_second_tap_on_the_themes_square_picks_no_theme() {
        assert!(
            MENU_HOLD_JS.contains(&format!(
                "|| e.target.closest('.menu-icons [data-action={}]');",
                crate::THEMES_ACTION
            )),
            "{MENU_HOLD_JS}"
        );
    }

    #[test]
    fn a_second_tap_on_any_sheet_s_close_or_backdrop_lands_on_nothing() {
        assert!(
            MENU_HOLD_JS.contains("e.target.closest('.sheet-backdrop.show')")
                && MENU_HOLD_JS.contains("if (!x) return; const hold"),
            "whichever sheet the press closed: {MENU_HOLD_JS}"
        );
    }

    #[test]
    fn a_second_tap_on_a_button_that_shuts_its_sheet_lands_on_nothing() {
        for part in [
            "!close && !e.target.closest('.menu-drawer-body') && e.target.closest('.bottom-sheet.show')",
            "if (sheet.isConnected && sheet.classList.contains('show')) return; shut.disconnect(); document.body.append(hold);",
            "setTimeout(() => shut.disconnect(), 430); }",
        ] {
            assert!(MENU_HOLD_JS.contains(part), "{part}: {MENU_HOLD_JS}");
        }
    }

    #[test]
    fn a_scroll_begun_during_a_hold_leaves_the_page_behind_alone() {
        assert!(
            MENU_HOLD_JS.contains("touch-action: none")
                && MENU_HOLD_JS.contains(
                    "addEventListener('wheel', (w) => w.preventDefault(), { passive: false })"
                ),
            "{MENU_HOLD_JS}"
        );
        let layer = crate::DIALOG_CSS
            .split_once("\n.press-hold {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(body, _)| body);
        assert!(layer.contains("touch-action: none;"), "{layer}");
    }

    #[test]
    fn a_mouse_drag_begun_during_a_hold_selects_no_text() {
        assert!(
            MENU_HOLD_JS.contains("hold.addEventListener('mousedown', (m) => m.preventDefault());"),
            "{MENU_HOLD_JS}"
        );
    }
}
