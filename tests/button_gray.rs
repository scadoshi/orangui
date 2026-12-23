//! One button gray: anything a user presses fills with the shared steps (`--gray-rest`,
//! `--gray-hover`, `--gray-press`), never a percentage of its own. The sheets cannot say what is
//! a button, so every other fill mixed from the text color is named here as something that is not
//! one, and a new one fails until it takes the steps or is named.

#[expect(dead_code, reason = "each test uses some of the shared helpers")]
mod support;

use support::rules;

const SHEETS: [(&str, &str); 9] = [
    ("app.css", include_str!("../assets/app.css")),
    ("components.css", include_str!("../assets/components.css")),
    ("dialog.css", include_str!("../assets/dialog.css")),
    ("more_menu.css", include_str!("../assets/more_menu.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("screen.css", include_str!("../assets/screen.css")),
    ("site.css", include_str!("../assets/site.css")),
    ("themes.css", include_str!("../assets/themes.css")),
    ("toast.css", include_str!("../assets/toast.css")),
];

/// What may fill with a gray of its own, by the start of its selector: rows, plain text links and
/// things nobody presses.
const NOT_BUTTONS: [(&str, &str); 12] = [
    (
        ":root, [class*=\"theme-\"][class*=\"-dark\"]",
        "the nav link's and the raised surface's own tones",
    ),
    (".nav-links > li > a:hover", "a plain text nav link"),
    (".nav-cta:hover", "a plain text nav link"),
    (".nav-dropdown-trigger:hover", "a word in the nav"),
    (
        ".nav-dropdown-trigger[aria-expanded=\"true\"]",
        "a word in the nav",
    ),
    (".menu-row:not(.on):hover", "a menu row"),
    (
        ".pref-row:has(.theme-swatches, .theme-thumb):not(.selected):hover",
        "a theme row",
    ),
    (
        ".pref-row:has(.theme-swatches, .theme-thumb):not(:disabled, .selected):focus-visible",
        "a theme row",
    ),
    (".row-link:hover", "a content row"),
    (".skeleton-bar", "a skeleton"),
    (":where(.ghost-box)", "a skeleton"),
    (
        ".toast-container [role=\"alertdialog\"]",
        "a toast's surface",
    ),
];

/// Whether `value` mixes the text color, or the muted text color, in by a literal percentage, or
/// takes the nav link's own faint fill.
fn is_own_gray(value: &str) -> bool {
    value.contains("var(--nav-faint)")
        || ["var(--text-primary) ", "var(--text-muted) "]
            .iter()
            .flat_map(|ink| value.split(ink).skip(1))
            .any(|share| share.starts_with(|c: char| c.is_ascii_digit()))
}

/// The fills `body` declares: its backgrounds, and the custom properties a background reads. An
/// `--on-` property is the ink over a fill, not a fill.
fn fills(body: &str) -> impl Iterator<Item = &str> {
    body.split(';').map(str::trim).filter(|declaration| {
        declaration.split_once(':').is_some_and(|(name, _)| {
            name == "background"
                || name == "background-color"
                || (name.starts_with("--") && !name.starts_with("--on-"))
        })
    })
}

#[test]
fn a_button_fills_with_the_shared_gray_steps() {
    let found: Vec<String> = SHEETS
        .iter()
        .flat_map(|(sheet, css)| rules(css).into_iter().map(move |rule| (sheet, rule)))
        .filter(|(_, (selector, _))| {
            !NOT_BUTTONS
                .iter()
                .any(|(known, _)| selector.starts_with(known))
        })
        .flat_map(|(sheet, (selector, body))| {
            fills(&body)
                .filter(|fill| is_own_gray(fill))
                .map(|fill| format!("{sheet}: {selector} {{ {fill} }}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        found.is_empty(),
        "a button takes var(--gray-rest), var(--gray-hover) and var(--gray-press); name anything \
         else in NOT_BUTTONS:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_exception_still_names_a_gray_of_its_own() {
    let stale: Vec<&str> = NOT_BUTTONS
        .iter()
        .filter(|(known, _)| {
            !SHEETS
                .iter()
                .flat_map(|(_, css)| rules(css))
                .any(|(selector, body)| {
                    selector.starts_with(known) && fills(&body).any(is_own_gray)
                })
        })
        .map(|(known, _)| *known)
        .collect();
    assert!(stale.is_empty(), "no longer needed: {stale:?}");
}

#[test]
fn the_steps_are_set_once_for_the_page_and_once_for_raised_surfaces() {
    let set: Vec<String> = SHEETS
        .iter()
        .flat_map(|(_, css)| rules(css))
        .filter(|(_, body)| {
            ["--gray-rest:", "--gray-hover:", "--gray-press:"]
                .iter()
                .any(|step| body.contains(step))
        })
        .map(|(selector, _)| selector)
        .collect();
    assert_eq!(set.len(), 2, "no second set of grays: {set:?}");
    assert_eq!(set.first().map(String::as_str), Some(":root"), "{set:?}");
}
