//! The nav never changes between screens: no kit sheet hides the link, icon square, menu row or menu square of the page on view. Each stays in its place and the current one is marked: a text link in the accent over the faint flat `--nav-current` fill, an icon square (`.nav-icon.active`) lit in the accent, a menu row or square (`.on`, `aria-current="page"`) filled in the accent.

const SHEETS: [(&str, &str); 4] = [
    ("components.css", include_str!("../assets/components.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("app.css", include_str!("../assets/app.css")),
    ("site.css", include_str!("../assets/site.css")),
];

/// `css` without its comments.
fn uncommented(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        let (before, after) = rest.split_at(start);
        out.push_str(before);
        let end = after
            .find("*/")
            .map_or(after.len(), |e| e.saturating_add(2));
        rest = after.split_at(end).1;
    }
    out.push_str(rest);
    out
}

/// Every innermost rule in `css`, as (selector, declarations), whitespace collapsed.
fn rules(css: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut text = String::new();
    let mut head = String::new();
    for ch in uncommented(css).chars() {
        match ch {
            '{' => {
                head = text.split_whitespace().collect::<Vec<_>>().join(" ");
                text.clear();
            }
            '}' => {
                found.push((
                    head.clone(),
                    text.split_whitespace().collect::<Vec<_>>().join(" "),
                ));
                text.clear();
            }
            ';' if head.is_empty() => text.clear(),
            _ => text.push(ch),
        }
    }
    found
}

/// The declarations of the rule whose selector is exactly `selector` in components.css.
fn body(selector: &str) -> String {
    rules(SHEETS[0].1)
        .into_iter()
        .find(|(head, _)| head == selector)
        .map_or_else(String::new, |(_, body)| body)
}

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

#[test]
fn the_current_text_link_is_the_accent_over_the_faint_fill() {
    let link = body(".nav-links > li > a.active, .nav-links > li > button.nav-link.active");
    assert!(
        link.contains("color: var(--ink-accent-primary, var(--accent-primary));"),
        "{link}"
    );
    assert!(
        link.contains("background-color: var(--nav-current);"),
        "{link}"
    );
}

#[test]
fn the_current_icon_square_is_lit() {
    let lit = body(".btn-primary, .chip.selected, .nav-icon.active");
    assert!(lit.contains("--fill: var(--accent-primary);"), "{lit}");
}

#[test]
fn the_current_menu_row_and_square_are_filled() {
    let lit = body(
        ".menu-row.on, .menu-square.on, .menu-rows > ul > li > a[aria-current=\"page\"], .menu-rows > ul > li > button[aria-current=\"page\"]",
    );
    assert!(lit.contains("background: var(--accent-primary);"), "{lit}");
}
