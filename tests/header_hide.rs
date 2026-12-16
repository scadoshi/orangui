//! The header that hides: the script and the app sheet name the same header, scroller and fade,
//! and the header holds still while a drawer or a dialog is open.

use orangui::{APP_CSS, HEADER_HIDE_JS};

#[test]
fn the_script_and_the_sheet_name_one_header_and_one_fade() {
    for name in [
        ".header-hides",
        ".screen-content",
        "--header-fade",
        "header-collapsed",
    ] {
        assert!(HEADER_HIDE_JS.contains(name), "the script lacks {name}");
    }
    assert!(APP_CSS.contains(".screen > .header-hides > * {\n    opacity: var(--header-fade, 1);"));
}

#[test]
fn an_open_drawer_or_dialog_holds_the_header() {
    assert!(HEADER_HIDE_JS.contains(r#"".bottom-sheet.show, .alert-dialog[data-state='open']""#));
    assert!(HEADER_HIDE_JS.contains("if (document.querySelector(open)) return;"));
    assert!(APP_CSS.contains(
        ".screen > .header-hides:has(.bottom-sheet.show) {\n    transform: none !important;\n    --header-fade: 1 !important;"
    ));
}

#[test]
fn the_status_bar_inset_stays_over_the_strip_and_the_top_shows_it_all() {
    assert!(
        HEADER_HIDE_JS.contains(
            "header.offsetHeight - (parseFloat(getComputedStyle(header).paddingTop) || 0)"
        )
    );
    assert!(HEADER_HIDE_JS.contains("pushed = top <= 0 || bottom < height ? 0 :"));
}

#[test]
fn a_second_load_does_nothing() {
    assert!(HEADER_HIDE_JS.contains("if (window.__oranguiHeaderHide) return;"));
}
