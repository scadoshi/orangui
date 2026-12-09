//! The nav never changes between screens: no kit sheet hides the link, icon square, menu row or menu square of the page on view; each stays in its place, marked as the current one.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: the shared helpers walk CSS text by byte offsets they find themselves"
)]

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::rules;

const SHEETS: [(&str, &str); 4] = [
    ("components.css", include_str!("../assets/components.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("app.css", include_str!("../assets/app.css")),
    ("site.css", include_str!("../assets/site.css")),
];

#[test]
fn no_sheet_hides_the_current_item() {
    for (name, css) in SHEETS {
        for (head, decls) in rules(css) {
            let marks_current = [
                ".active",
                "aria-current",
                ".nav-here",
                ".menu-row.on",
                ".menu-square.on",
                ".current",
            ]
            .iter()
            .any(|mark| head.contains(mark));
            if !marks_current {
                continue;
            }
            for hide in [
                "display: none",
                "visibility: hidden",
                "opacity: 0;",
                "width: 0",
                "height: 0",
            ] {
                assert!(
                    !decls.contains(hide),
                    "{name}: {head} hides the current item with {hide}: {decls}"
                );
            }
        }
    }
}
