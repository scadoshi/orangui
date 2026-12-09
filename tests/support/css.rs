//! Stylesheet rules as text, for the gates that read selectors and declarations.

/// `css` without its comments.
pub(crate) fn uncommented(css: &str) -> String {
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

/// Every block in `css` as (prelude, declarations, preludes of the blocks around it), whitespace
/// collapsed.
pub(crate) fn rules(css: &str) -> Vec<(String, String, Vec<String>)> {
    let mut found = Vec::new();
    let mut open: Vec<String> = Vec::new();
    let mut text = String::new();
    for ch in uncommented(css).chars() {
        match ch {
            '{' => {
                open.push(text.split_whitespace().collect::<Vec<_>>().join(" "));
                text.clear();
            }
            '}' => {
                let prelude = open.pop().unwrap_or_default();
                let body = text.split_whitespace().collect::<Vec<_>>().join(" ");
                found.push((prelude, body, open.clone()));
                text.clear();
            }
            ';' if open.is_empty() => text.clear(),
            _ => text.push(ch),
        }
    }
    found
}

/// The declarations of every rule in `css` whose prelude is `selector` or lists it, inside a
/// block whose prelude contains `inside` (empty for anywhere).
pub(crate) fn bodies(css: &str, selector: &str, inside: &str) -> Vec<String> {
    rules(css)
        .into_iter()
        .filter(|(prelude, _, around)| {
            (prelude == selector || prelude.split(',').any(|s| s.trim() == selector))
                && (inside.is_empty() || around.iter().any(|p| p.contains(inside)))
        })
        .map(|(_, body, _)| body)
        .collect()
}
