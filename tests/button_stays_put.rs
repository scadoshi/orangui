//! A button never moves or grows: under a pointer it lightens and pressed it darkens, in place. No
//! rule for a hover or a press sets a transform, a scale or a translate, and none sets a size.
//! And a raised surface that a layout lays flat on the page answers as the page does: nothing in
//! it reads the raised surface's hover and press.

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

/// The properties that move a box or change its size.
const MOVES: [&str; 9] = [
    "transform",
    "scale",
    "translate",
    "rotate",
    "zoom",
    "width",
    "height",
    "padding",
    "margin",
];

/// `selector` without its `:not(...)` groups, so a state it rules out does not count as one it
/// answers.
fn without_not(selector: &str) -> String {
    let mut out = String::new();
    let mut rest = selector;
    while let Some((before, after)) = rest.split_once(":not(") {
        out.push_str(before);
        let mut depth = 1_usize;
        let end = after
            .char_indices()
            .find(|&(_, c)| {
                match c {
                    '(' => depth = depth.saturating_add(1),
                    ')' => depth = depth.saturating_sub(1),
                    _ => {}
                }
                depth == 0
            })
            .map_or("", |(at, _)| after.split_at(at).1);
        rest = end.strip_prefix(')').unwrap_or(end);
    }
    out.push_str(rest);
    out
}

/// Every declaration in a hover or press rule of `css` that moves or sizes what it styles.
fn moves(css: &str) -> Vec<String> {
    rules(css)
        .into_iter()
        .filter(|(selector, _)| {
            let answers = without_not(selector);
            answers.contains(":hover") || answers.contains(":active")
        })
        .flat_map(|(selector, body)| {
            body.split(';')
                .map(str::trim)
                .filter(|declaration| {
                    declaration.split_once(':').is_some_and(|(name, value)| {
                        MOVES.contains(&name.trim()) && value.trim() != "none"
                    })
                })
                .map(|declaration| format!("{selector} {{ {declaration} }}"))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The selectors in the rule that gives raised surfaces their own hover and press.
fn raised() -> Vec<String> {
    let Some((list, _)) = SHEETS
        .iter()
        .flat_map(|(_, css)| rules(css))
        .find(|(selector, body)| selector.starts_with(":is(") && body.contains("--gray-hover:"))
    else {
        return Vec::new();
    };
    list.trim_start_matches(":is(")
        .trim_end_matches(')')
        .split(", ")
        .map(str::to_string)
        .collect()
}

/// Every rule of `css` that takes the raised hover or press inside one of `raised` where `css`
/// lays it flat. A surface is flat where a rule for it, under some ancestor, takes its background
/// away; what shares that ancestor is inside it.
fn raised_steps_on_the_flat(css: &str, raised: &[String]) -> Vec<String> {
    let rules = rules(css);
    let flat: Vec<&str> = rules
        .iter()
        .filter(|(_, body)| {
            body.split(';')
                .map(str::trim)
                .any(|d| ["background: none", "background-color: transparent"].contains(&d))
        })
        .filter_map(|(selector, _)| {
            raised
                .iter()
                .find_map(|surface| selector.strip_suffix(surface.as_str()))
        })
        .filter(|ancestor| !ancestor.is_empty())
        .collect();
    rules
        .iter()
        .filter(|(selector, body)| {
            flat.iter().any(|ancestor| selector.starts_with(ancestor))
                && ["var(--gray-hover)", "var(--gray-press)"]
                    .iter()
                    .any(|step| body.contains(step))
        })
        .map(|(selector, _)| selector.clone())
        .collect()
}

#[test]
fn no_hover_or_press_moves_or_grows_a_button() {
    let found: Vec<String> = SHEETS
        .iter()
        .flat_map(|(sheet, css)| {
            moves(css)
                .into_iter()
                .map(move |rule| format!("{sheet}: {rule}"))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a hover or press answers with the fill and the shadow:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_flat_container_never_takes_the_raised_steps() {
    let raised = raised();
    assert!(raised.len() >= 5, "{raised:?}");
    let found: Vec<String> = SHEETS
        .iter()
        .flat_map(|(_, css)| raised_steps_on_the_flat(css, &raised))
        .collect();
    assert!(
        found.is_empty(),
        "laid flat on the page, take var(--gray-hover-flat) and var(--gray-press-flat): {found:?}"
    );
}

#[test]
fn a_popout_takes_the_raised_steps() {
    assert!(raised().iter().any(|surface| surface == ".popout"));
}

#[test]
fn the_checks_catch_planted_rules() {
    assert_eq!(moves(".x:hover { transform: scale(1.15); }").len(), 1);
    assert_eq!(moves(".x:not(:disabled):active { scale: 0.9; }").len(), 1);
    assert_eq!(
        moves(".x:not(:hover, :is(:active)) { scale: 0.9; }"),
        [""; 0]
    );
    assert_eq!(moves(".x:hover { transform: none; }"), [""; 0]);
    let raised = [".menu".to_string()];
    let flat = ".fold .menu { background: none; } .fold .item:hover { color: var(--gray-hover); }";
    assert_eq!(
        raised_steps_on_the_flat(flat, &raised),
        [".fold .item:hover"]
    );
    let floats = ".menu { background: red; } .fold .item:hover { color: var(--gray-hover); }";
    assert_eq!(raised_steps_on_the_flat(floats, &raised), [""; 0]);
}
