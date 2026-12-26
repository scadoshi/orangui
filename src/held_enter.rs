//! What a held Enter may press. A browser clicks the focused button again at every repeat of the
//! key, so an Enter held on what opens a drawer would go on to press the drawer's ×, or a menu's
//! first item, as the focus goes in. One script drops those repeats for every drawer, hint and
//! menu. A dialog's own keys ([`AlertDialog`](crate::AlertDialog)) hold for the dialog.

use dioxus::prelude::*;

/// Installs, once a page, the listener that drops a held Enter's repeats once a drawer, a hint or
/// a menu has opened or shut since the key went down, until it goes down again. The repeats go on
/// where nothing opened or shut, such as on a stepper in a drawer that was already open, and in a
/// text field or a text area, whose Enter is its own. It listens on the window, ahead of the keys
/// the kit and the page listen for on the document.
const HELD_ENTER_JS: &str = r#"
if (!window.__oranguiHeldEnter) {
    window.__oranguiHeldEnter = true;
    const layers = () => [...document.querySelectorAll('.bottom-sheet.show, .hint-popover[data-state="open"], .nav-dropdown-open')];
    const typing = (el) => !!el && (el.isContentEditable || el.matches('textarea, input:not([type=button], [type=submit], [type=reset], [type=image], [type=color], [type=file])'));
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
        if (!moved || typing(document.activeElement)) return;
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
            .split_once("if (!moved || typing(document.activeElement)) return;")
            .expect("nothing opened or shut, or a field has the focus: the page's own business");
        assert!(!kept.contains("e.preventDefault()"), "{HELD_ENTER_JS}");
        assert!(
            dropped.contains("e.preventDefault();")
                && dropped.contains("e.stopPropagation();")
                && dropped.contains("}, true);"),
            "taken before a button, or a key listener on the document, gets it: {HELD_ENTER_JS}"
        );
    }
}
