//! What a held Enter may press. A browser clicks the focused button again at every repeat of the
//! key, so an Enter held on what opens a drawer would go on to press the drawer's ×, or a menu's
//! first item, as the focus goes in. Held in a one-line text field, it would send the field's form
//! over and over. One script drops those repeats for the whole page. A dialog's own keys
//! ([`AlertDialog`](crate::AlertDialog)) drop the rest of a dialog's.

use dioxus::prelude::*;

/// Installs, once a page, the listener that drops a held Enter's repeats once a drawer, a hint, a
/// menu or a dialog has opened or shut since the key went down, until it goes down again. In a
/// one-line field every repeat is dropped, whatever opened, so one hold sends its form once.
/// Anywhere else the repeats go on where nothing opened or shut: a stepper in a drawer that was
/// already open counts up, and a text area or an editable block types its lines. It listens on the
/// window, ahead of the keys the kit and the page listen for on the document.
const HELD_ENTER_JS: &str = r#"
if (!window.__oranguiHeldEnter) {
    window.__oranguiHeldEnter = true;
    const layers = () => [...document.querySelectorAll('.bottom-sheet.show, .hint-popover[data-state="open"], .nav-dropdown-open, .alert-dialog[data-state="open"]')];
    const oneLine = (el) => !!el && el.matches('input:not([type=button], [type=submit], [type=reset], [type=image], [type=color], [type=file])');
    let before = [];
    let moved = false;
    window.addEventListener('keydown', (e) => {
        if (e.key !== 'Enter') return;
        const now = layers();
        if (!e.repeat) {
            before = now;
            moved = false;
            return;
        }
        moved ||= now.length !== before.length || now.some((el, i) => el !== before[i]);
        if (!moved && !oneLine(document.activeElement)) return;
        e.preventDefault();
        e.stopPropagation();
    }, true);
}
"#;

/// Installs the hold on a held Enter's repeats, once a page.
pub(crate) fn install_held_enter() {
    document::eval(HELD_ENTER_JS);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_enter_presses_nothing_in_the_drawer_hint_or_menu_it_opened() {
        for layer in [
            ".bottom-sheet.show",
            r#".hint-popover[data-state="open"]"#,
            ".nav-dropdown-open",
            r#".alert-dialog[data-state="open"]"#,
        ] {
            assert!(HELD_ENTER_JS.contains(layer), "{layer}: {HELD_ENTER_JS}");
        }
        let (fresh, repeat) = HELD_ENTER_JS
            .split_once("moved ||= ")
            .expect("a repeat looks for what opened or shut");
        assert!(
            fresh.contains("if (!e.repeat) {") && !fresh.contains("e.preventDefault()"),
            "a fresh Enter is never dropped: {HELD_ENTER_JS}"
        );
        let (kept, dropped) = repeat
            .split_once("if (!moved && !oneLine(document.activeElement)) return;")
            .expect("nothing opened or shut, and no one-line field has the focus: the page's own business");
        assert!(!kept.contains("e.preventDefault()"), "{HELD_ENTER_JS}");
        assert!(
            dropped.contains("e.preventDefault();")
                && dropped.contains("e.stopPropagation();")
                && dropped.contains("}, true);"),
            "taken before a button, or a key listener on the document, gets it: {HELD_ENTER_JS}"
        );
    }
}
