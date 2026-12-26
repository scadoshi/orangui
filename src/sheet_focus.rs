//! Focus for a sheet. Every open sheet takes the keyboard: as it opens its × (or, with none, the
//! sheet itself) takes focus, and as it closes focus goes back to where it was ([`use_sheet_entry`]).
//! A sheet with a field or a row to start on names it with [`use_sheet_focus`], which takes over
//! from the ×. While focus is in the topmost open sheet, Tab and Shift+Tab go round its own
//! controls and Esc closes it.
//!
//! A ring shows on what the kit focuses only when the keyboard opened or closed the sheet: after a
//! pointer or a touch the focused control is marked quiet and wears no ring
//! until a key is pressed, though focus lands in the same place.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::js_str::js_str;
use crate::menu_drawer::install_menu_hold;

/// The next sheet's key in the page's focus store, unique across instances.
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// How long after opening the target takes focus, in milliseconds: the sheet's first frame has
/// drawn it by then.
const FOCUS_DELAY_MS: u32 = 60;

/// How long the target keeps trying to take focus, in milliseconds: a sheet refuses focus until it
/// has started to slide in.
const FOCUS_TRY_MS: u32 = 1000;

/// How often the target tries while it has not taken focus, in milliseconds.
const FOCUS_RETRY_MS: u32 = 50;

/// Focuses the element matching `target` (a selector naming something inside the open sheet, such
/// as `.bottom-sheet.show .sheet-close`) as `open` turns true and `when` holds, remembering what
/// had focus, and gives focus back as `open` turns false. `target` may hold any quotes. `on_focus` is
/// script source that runs once the target has focus, or `""`, and goes into the page as written.
pub fn use_sheet_focus(
    open: ReadSignal<bool>,
    when: ReadSignal<bool>,
    target: &'static str,
    on_focus: &'static str,
) {
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let mut was_open = use_signal(|| false);
    use_effect(|| {
        document::eval(QUIET_FOCUS_JS);
    });
    use_effect(move || {
        let now = open() && when();
        if now == *was_open.peek() {
            return;
        }
        was_open.set(now);
        let script = if now {
            format!(
                "{QUIET_FOCUS_JS} {TRAP_JS} {}",
                focus_js(id, target, on_focus)
            )
        } else {
            format!("{QUIET_FOCUS_JS} {}", restore_js(id))
        };
        document::eval(&script);
    });
    use_drop(move || {
        if *was_open.peek() {
            document::eval(&format!("{QUIET_FOCUS_JS} {}", restore_js(id)));
        }
    });
}

/// What takes focus as a sheet opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum OpenFocus {
    /// The sheet's × when it has one, else the sheet itself, so the keyboard starts inside it and
    /// no field takes focus to raise a phone's keyboard. Focus goes back as it closes.
    #[default]
    Sheet,
    /// Nothing moves: for a sheet the keyboard stays outside of, such as a card's details beside
    /// a list a cursor walks.
    Kept,
}

/// Takes focus into the open sheet labeled `title` as `open` turns true, unless `focus` is
/// [`OpenFocus::Kept`]: its ×, or the sheet itself with none, remembering what had focus, which
/// gets it back as `open` turns false or the sheet unmounts open. A [`use_sheet_focus`] target in
/// the same sheet takes over from it. A sheet with no title is left alone.
///
/// Also installs the hold that keeps the second press of a double tap on a sheet's ×, its backdrop
/// or a button that shuts it off what the sheet covered.
pub fn use_sheet_entry(open: ReadSignal<bool>, title: &str, focus: OpenFocus) {
    let title = title.to_owned();
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let mut was_open = use_signal(|| false);
    use_effect(|| {
        document::eval(QUIET_FOCUS_JS);
        install_menu_hold();
    });
    use_effect(use_reactive!(|title, focus| {
        let now = open() && focus == OpenFocus::Sheet && !title.is_empty();
        if now == *was_open.peek() {
            return;
        }
        was_open.set(now);
        let script = if now {
            format!("{QUIET_FOCUS_JS} {TRAP_JS} {}", entry_js(id, &title))
        } else {
            format!("{QUIET_FOCUS_JS} {}", restore_js(id))
        };
        document::eval(&script);
    }));
    use_drop(move || {
        if *was_open.peek() {
            document::eval(&format!("{QUIET_FOCUS_JS} {}", restore_js(id)));
        }
    });
}

/// Installs the sheet keys on the page as the caller mounts, for a host that draws its own
/// `.bottom-sheet` without [`use_sheet_entry`] or [`use_sheet_focus`]: while focus is in the
/// topmost open sheet, Tab and Shift+Tab go round its visible controls and Esc closes it. The keys
/// go in once a page, whoever installs them first, with the hold [`use_sheet_entry`] installs.
pub fn use_sheet_keys() {
    use_hook(|| {
        document::eval(&format!("{QUIET_FOCUS_JS} {TRAP_JS}"));
        install_menu_hold();
    });
}

/// Installs, once a page, `window.__oranguiFocus(el)`, which focuses `el` without scrolling and,
/// when the last input was a pointer or a touch rather than a key, marks it `data-orangui-quiet`
/// (whose ring the stylesheet hides) until it loses focus or a key is pressed. Browsers differ on
/// whether focus moved by script shows a ring (Safari does after a click, which focuses nothing),
/// so the kit tracks the input itself. A key counts unless it is a lone modifier or held with Cmd,
/// Ctrl or Alt; before any input, focus already showing a ring counts as the keyboard.
pub(crate) const QUIET_FOCUS_JS: &str = r"if (!window.__oranguiFocus) { const quiet = 'data-orangui-quiet'; let keyed = false; try { keyed = !!document.activeElement && document.activeElement.matches(':focus-visible'); } catch (_) {} window.addEventListener('pointerdown', () => { keyed = false; }, true); window.addEventListener('keydown', (e) => { if (e.metaKey || e.ctrlKey || e.altKey || ['Shift', 'Meta', 'Control', 'Alt', 'CapsLock'].includes(e.key)) return; keyed = true; for (const el of document.querySelectorAll('[' + quiet + ']')) el.removeAttribute(quiet); }, true); window.__oranguiFocus = (el) => { el.focus({ preventScroll: true }); if (keyed || document.activeElement !== el) return; el.setAttribute(quiet, ''); el.addEventListener('blur', () => el.removeAttribute(quiet), { once: true }); }; }";

/// Installs, once a page, the sheet keys: while focus is in the topmost open sheet, or on the page
/// with nothing focused, Tab and Shift+Tab go round that sheet's visible controls instead of
/// leaving it, and Esc, when nothing else took it (a host with no overlay back stack), presses its
/// × or, with none, its backdrop. Both also act on the topmost sheet while it waits to take focus
/// from its opener ([`entry_js`], [`focus_js`]): Tab goes to its first control, or nowhere while it
/// has none to show yet. Where that Tab lands counts as the sheet's entry, so a [`use_sheet_focus`]
/// target still takes over from it. A held Esc closes one sheet: its repeats are taken and close nothing. An
/// open dialog keeps its own keys.
pub(crate) const TRAP_JS: &str = r#"if (!window.__oranguiSheetKeys) { window.__oranguiSheetKeys = true; const held = () => { const open = [...document.querySelectorAll('.alert-dialog[data-state="open"], .bottom-sheet.show')]; const top = open[open.length - 1]; const a = document.activeElement; return top && top.classList.contains('bottom-sheet') && (!a || a === document.body || top.contains(a)) ? top : null; }; const opening = () => { const open = [...document.querySelectorAll('.alert-dialog[data-state="open"], .bottom-sheet.show')]; const top = open[open.length - 1]; const a = document.activeElement; return top && top.classList.contains('bottom-sheet') && Object.values(window.__oranguiSheetOpening || {}).some((waits) => waits(top, a)) ? top : null; }; window.addEventListener('keydown', (e) => { if (e.key !== 'Escape' || e.defaultPrevented) return; const top = held() || opening(); if (!top) return; const back = top.previousElementSibling; const close = top.querySelector(':scope > .sheet-header .sheet-close') || (back && back.classList.contains('sheet-backdrop') ? back : null); if (close && e.repeat) { e.preventDefault(); return; } if (close) { e.preventDefault(); close.click(); } }); document.addEventListener('keydown', (e) => { if (e.key !== 'Tab' || e.ctrlKey || e.altKey || e.metaKey) return; const inside = held(); const top = inside || opening(); if (!top) return; const items = [...top.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')].filter((el) => el.offsetParent !== null && el.tabIndex >= 0 && !el.closest('[inert]') && getComputedStyle(el).visibility !== 'hidden'); if (!items.length) { if (!inside) e.preventDefault(); return; } e.preventDefault(); const at = items.indexOf(document.activeElement); const next = at < 0 ? (e.shiftKey ? items[items.length - 1] : items[0]) : items[(at + (e.shiftKey ? items.length - 1 : 1)) % items.length]; next.focus(); if (!inside) window.__oranguiSheetEntry = document.activeElement; }, true); }"#;

/// Remembers what has focus under `id` and focuses the open sheet labeled `title` once it has
/// drawn: its ×, or the sheet itself with none, marked as the page's sheet entry so a
/// [`use_sheet_focus`] target takes over from it. It leaves focus already inside the sheet. While
/// it waits, `window.__oranguiSheetOpening` holds under `id` whether a sheet is the one waiting and
/// focus still where it was, for the keys in [`TRAP_JS`]; closing takes it out, which ends the wait.
fn entry_js(id: u64, title: &str) -> String {
    let title = js_str(title);
    format!(
        "{{ const store = window.__oranguiSheetFocus = window.__oranguiSheetFocus || {{}}; const was = document.activeElement; store['{id}'] = was; store['{id}s'] = null; const name = {title}; const until = Date.now() + {FOCUS_TRY_MS}; const opening = window.__oranguiSheetOpening = window.__oranguiSheetOpening || {{}}; const waits = (top, a) => a === was && top.getAttribute('aria-label') === name; const take = () => {{ if (opening['{id}'] !== waits) return; delete opening['{id}']; const s = [...document.querySelectorAll('.bottom-sheet.show')].find((x) => x.getAttribute('aria-label') === name); const t = s && (s.querySelector(':scope > .sheet-header .sheet-close') || s); const a = document.activeElement; if (s) store['{id}s'] = s; if (s && a && s.contains(a)) return; if (t && (!a || a === document.body || a === was)) {{ window.__oranguiFocus(t); if (document.activeElement === t) {{ window.__oranguiSheetEntry = t; return; }} }} if (Date.now() < until) {{ opening['{id}'] = waits; setTimeout(take, {FOCUS_RETRY_MS}); }} }}; opening['{id}'] = waits; setTimeout(take, {FOCUS_DELAY_MS}); }}"
    )
}

/// Remembers what has focus under `id` and focuses `target` once the sheet has drawn, trying again
/// while focus is on the page, where it was or on a sheet's entry ([`use_sheet_entry`]), then runs
/// `on_focus`. It waits in `window.__oranguiSheetOpening` the way [`entry_js`] does.
fn focus_js(id: u64, target: &str, on_focus: &str) -> String {
    let target = js_str(target);
    format!(
        "{{ const store = window.__oranguiSheetFocus = window.__oranguiSheetFocus || {{}}; const was = document.activeElement; store['{id}'] = was; store['{id}s'] = null; const until = Date.now() + {FOCUS_TRY_MS}; const opening = window.__oranguiSheetOpening = window.__oranguiSheetOpening || {{}}; const waits = (top, a) => a === was && (top.matches({target}) || !!top.querySelector({target})); const take = () => {{ if (opening['{id}'] !== waits) return; delete opening['{id}']; const t = document.querySelector({target}); const a = document.activeElement; if (t) store['{id}s'] = t.closest('.bottom-sheet') || t; if (t && a === t) {{ {on_focus} return; }} if (t && (!a || a === document.body || a === was || a === window.__oranguiSheetEntry)) window.__oranguiFocus(t); if (t && document.activeElement === t) {{ {on_focus} return; }} if (Date.now() < until) {{ opening['{id}'] = waits; setTimeout(take, {FOCUS_RETRY_MS}); }} }}; opening['{id}'] = waits; setTimeout(take, {FOCUS_DELAY_MS}); }}"
    )
}

/// Gives focus back to what had it under `id` when that is still in the page, else takes it out
/// of the sheet it went into (remembered as it opened, since the sheet may still be sliding away).
/// A sheet closed before it took focus remembers none, and is the shut one a Tab went into.
/// An opener that can't take focus yet, such as a dock still hidden while the sheet closes, is
/// tried again for a moment, until focus lands or goes somewhere else.
fn restore_js(id: u64) -> String {
    format!(
        "{{ const store = window.__oranguiSheetFocus || {{}}; const was = store['{id}']; const a = document.activeElement; const sheet = store['{id}s'] || (a && a.closest('.bottom-sheet:not(.show)')); delete store['{id}']; delete store['{id}s']; delete (window.__oranguiSheetOpening || {{}})['{id}']; const inClosed = !!a && !!sheet && sheet.contains(a); if (was && was !== document.body && was.isConnected && !was.closest('[inert]')) {{ if (!a || a === document.body || inClosed) {{ const until = Date.now() + {FOCUS_TRY_MS}; const give = () => {{ window.__oranguiFocus(was); const now = document.activeElement; if (now === was || Date.now() >= until || !was.isConnected) return; if (now && now !== document.body && !(sheet && sheet.contains(now))) return; setTimeout(give, {FOCUS_RETRY_MS}); }}; give(); }} }} else if (inClosed) {{ a.blur(); }} }}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_remembers_focus_and_takes_it_once_the_sheet_draws() {
        let js = focus_js(0, ".bottom-sheet.show .x", "done();");
        assert!(
            js.contains(r#"document.querySelector(".bottom-sheet.show .x")"#),
            "{js}"
        );
        assert!(js.contains("window.__oranguiFocus(t);"), "{js}");
        assert!(
            js.contains("a === document.body || a === was"),
            "only from the page or where it was: {js}"
        );
        assert!(
            js.contains(&format!("setTimeout(take, {FOCUS_DELAY_MS})")),
            "{js}"
        );
        assert!(js.contains("done();"), "{js}");
    }

    #[test]
    fn tab_and_esc_act_on_the_topmost_sheet_holding_focus() {
        assert!(TRAP_JS.contains("if (e.key !== 'Tab'"), "{TRAP_JS}");
        assert!(
            TRAP_JS.contains("const top = open[open.length - 1];"),
            "only the topmost overlay: {TRAP_JS}"
        );
        assert!(
            TRAP_JS.contains("top.classList.contains('bottom-sheet') && (!a || a === document.body || top.contains(a))"),
            "a sheet holding focus, never a dialog: {TRAP_JS}"
        );
        assert!(TRAP_JS.contains("e.preventDefault();"), "{TRAP_JS}");
        assert!(
            TRAP_JS.contains("window.addEventListener('keydown', (e) => { if (e.key !== 'Escape' || e.defaultPrevented) return;"),
            "Esc closes it last, where no back stack did: {TRAP_JS}"
        );
        assert!(
            TRAP_JS.contains("top.querySelector(':scope > .sheet-header .sheet-close') || (back && back.classList.contains('sheet-backdrop') ? back : null)"),
            "by its ×, or its backdrop with none: {TRAP_JS}"
        );
        assert!(
            TRAP_JS.contains("items[(at + (e.shiftKey ? items.length - 1 : 1)) % items.length]"),
            "wraps both ways: {TRAP_JS}"
        );
    }

    #[test]
    fn esc_closes_a_sheet_still_waiting_to_take_focus() {
        assert!(
            TRAP_JS.contains("const top = held() || opening(); if (!top) return; const back"),
            "Esc counts the sheet that is opening, Tab does not: {TRAP_JS}"
        );
        assert!(
            TRAP_JS.contains("top.classList.contains('bottom-sheet') && Object.values(window.__oranguiSheetOpening || {}).some((waits) => waits(top, a))"),
            "only the topmost overlay, never a dialog: {TRAP_JS}"
        );
        let entry = entry_js(7, "Menu");
        assert!(
            entry.contains("a === was && top.getAttribute('aria-label') === name;"),
            "its own sheet, with focus still on the opener: {entry}"
        );
        let named = focus_js(7, ".x", "");
        assert!(
            named.contains(r#"a === was && (top.matches(".x") || !!top.querySelector(".x"));"#),
            "the sheet holding the target: {named}"
        );
        for js in [entry, named] {
            assert!(
                js.contains(&format!(
                    "opening['7'] = waits; setTimeout(take, {FOCUS_DELAY_MS});"
                )),
                "from the moment it opens: {js}"
            );
            assert!(
                js.contains("if (opening['7'] !== waits) return; delete opening['7'];"),
                "until it takes focus, and a sheet closed first never takes it: {js}"
            );
        }
        let js = restore_js(7);
        assert!(
            js.contains("delete (window.__oranguiSheetOpening || {})['7'];"),
            "closing ends the wait: {js}"
        );
    }

    #[test]
    fn tab_goes_into_a_sheet_still_waiting_to_take_focus() {
        assert!(
            TRAP_JS.contains("const inside = held(); const top = inside || opening(); if (!top) return; const items"),
            "Tab counts the sheet that is opening: {TRAP_JS}"
        );
        assert!(
            TRAP_JS.contains("if (!items.length) { if (!inside) e.preventDefault(); return; }"),
            "with nothing drawn to land on yet, focus stays off the page behind: {TRAP_JS}"
        );
        let js = restore_js(7);
        assert!(
            js.contains(
                "const sheet = store['7s'] || (a && a.closest('.bottom-sheet:not(.show)'));"
            ),
            "closed before its own turn to take focus, it still gives focus back: {js}"
        );
    }

    #[test]
    fn a_named_target_takes_over_from_a_tab_into_a_sheet_still_opening() {
        assert!(
            TRAP_JS.contains(
                "next.focus(); if (!inside) window.__oranguiSheetEntry = document.activeElement;"
            ),
            "only a Tab from outside the sheet, so one from the target moves on: {TRAP_JS}"
        );
    }

    #[test]
    fn a_held_esc_closes_one_sheet() {
        assert!(
            TRAP_JS.contains("if (close && e.repeat) { e.preventDefault(); return; } if (close) { e.preventDefault(); close.click(); }"),
            "a repeat is taken, so the page behind never acts on it, and presses nothing: {TRAP_JS}"
        );
    }

    #[test]
    fn an_opening_sheet_focuses_its_close_or_itself_and_a_named_target_takes_over() {
        let js = entry_js(0, "Filter \"x\"");
        assert!(js.contains(r#"const name = "Filter \"x\"";"#), "{js}");
        assert!(
            js.contains("s.querySelector(':scope > .sheet-header .sheet-close') || s"),
            "{js}"
        );
        assert!(
            js.contains("if (s && a && s.contains(a)) return;"),
            "focus already in stays: {js}"
        );
        assert!(js.contains("window.__oranguiSheetEntry = t;"), "{js}");
        assert!(
            focus_js(0, ".x", "").contains("a === window.__oranguiSheetEntry"),
            "a named target takes over from the entry"
        );
    }

    #[test]
    fn closing_gives_focus_back_or_takes_it_out_of_the_closed_sheet() {
        let js = restore_js(0);
        assert!(js.contains("was.isConnected"), "{js}");
        assert!(js.contains("window.__oranguiFocus(was);"), "{js}");
        assert!(
            js.contains("setTimeout(give,"),
            "tries again while the opener is still hidden behind the closing sheet: {js}"
        );
        assert!(js.contains("else if (inClosed) { a.blur(); }"), "{js}");
        assert!(
            js.contains("const inClosed = !!a && !!sheet && sheet.contains(a);"),
            "the sheet it focused into, whatever its classes say while it slides away: {js}"
        );
    }

    #[test]
    fn focus_after_a_pointer_is_quiet_until_a_key_is_pressed() {
        let js = QUIET_FOCUS_JS;
        assert!(
            js.starts_with("if (!window.__oranguiFocus) {"),
            "once a page: {js}"
        );
        assert!(
            js.contains("window.addEventListener('pointerdown', () => { keyed = false; }, true);"),
            "{js}"
        );
        assert!(
            js.contains("if (e.metaKey || e.ctrlKey || e.altKey || ['Shift', 'Meta', 'Control', 'Alt', 'CapsLock'].includes(e.key)) return; keyed = true;"),
            "a lone modifier or a shortcut is not the keyboard: {js}"
        );
        assert!(
            js.contains("for (const el of document.querySelectorAll('[' + quiet + ']')) el.removeAttribute(quiet);"),
            "a key brings the ring back: {js}"
        );
        assert!(
            js.contains("el.focus({ preventScroll: true }); if (keyed || document.activeElement !== el) return; el.setAttribute(quiet, '');"),
            "lands in the same place either way, marked only after a pointer: {js}"
        );
        assert!(
            js.contains(
                "el.addEventListener('blur', () => el.removeAttribute(quiet), { once: true });"
            ),
            "{js}"
        );
        assert!(
            js.contains("keyed = !!document.activeElement && document.activeElement.matches(':focus-visible');"),
            "before any input, a ring already showing counts as the keyboard: {js}"
        );
        for js in [entry_js(0, "x"), focus_js(0, ".x", ""), restore_js(0)] {
            assert!(!js.contains(".focus("), "every move goes through it: {js}");
        }
    }

    #[test]
    fn a_target_or_title_with_a_quote_stays_one_string() {
        let js = focus_js(0, "[aria-label='x']", "");
        assert!(
            js.contains(r#"document.querySelector("[aria-label='x']")"#),
            "{js}"
        );
        let js = entry_js(0, "Scotty's sheet");
        assert!(js.contains(r#"const name = "Scotty's sheet";"#), "{js}");
    }
}
