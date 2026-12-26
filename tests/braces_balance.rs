//! Every sheet in `assets/` closes each brace it opens and no more. A host may join sheets or wrap
//! one in a query of its own, and there a stray `}` ends the wrong block or takes the next rule
//! down with it.

use std::fs;
use std::path::Path;

/// The line of the first `}` that closes nothing, or of the last `{` left open. Braces in comments
/// and strings don't count.
fn unbalanced(css: &str) -> Option<usize> {
    let mut open: Vec<usize> = Vec::new();
    let mut line: usize = 1;
    let mut quote: Option<char> = None;
    let mut in_comment = false;
    let mut chars = css.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            line = line.saturating_add(1);
        } else if in_comment {
            if c == '*' && chars.next_if_eq(&'/').is_some() {
                in_comment = false;
            }
        } else if c == '\\' {
            chars.next_if(|next| *next != '\n');
        } else if let Some(end) = quote {
            if c == end {
                quote = None;
            }
        } else if c == '/' && chars.next_if_eq(&'*').is_some() {
            in_comment = true;
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if c == '{' {
            open.push(line);
        } else if c == '}' && open.pop().is_none() {
            return Some(line);
        }
    }
    open.pop()
}

#[test]
fn every_sheet_closes_what_it_opens() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut sheets: usize = 0;
    for entry in fs::read_dir(assets).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "css") {
            sheets = sheets.saturating_add(1);
            let css = fs::read_to_string(&path).unwrap();
            let at = unbalanced(&css);
            assert_eq!(at, None, "an unmatched brace in {}", path.display());
        }
    }
    assert!(sheets > 0, "no sheet found");
}

#[test]
fn the_scan_finds_a_stray_brace_and_skips_comments_and_strings() {
    assert_eq!(unbalanced("a {\n}\n}\n"), Some(3), "one too many");
    assert_eq!(unbalanced("@media x {\na {\n}\n"), Some(1), "one too few");
    let quoted = "/* } it's { */ a::after { content: \"}\\\"}\"; } b { content: '{'; }";
    assert_eq!(unbalanced(quoted), None, "in a comment or a string");
}
