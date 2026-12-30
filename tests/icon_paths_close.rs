//! Every icon path a host can draw is a filled outline, so each of its shapes closes. An open line
//! is a drawing for a stroke, and `.action-dock-icon` has none.

use std::fs;
use std::path::Path;

/// The GitHub mark, whose one shape ends on its starting point with no closing command.
const ENDS_WHERE_IT_STARTS: &str = "GITHUB";

/// Every `pub const NAME: &str` in `source` whose value is path data, as name and path.
fn public_paths(source: &str) -> Vec<(&str, &str)> {
    source
        .split("\npub const ")
        .skip(1)
        .filter_map(|item| {
            let (name, rest) = item.split_once(": &str =")?;
            let path = rest.trim_start().strip_prefix('"')?.split('"').next()?;
            let mut chars = path.chars();
            let is_path = chars.next() == Some('M')
                && chars.next().is_some_and(|c| c == '-' || c.is_ascii_digit());
            is_path.then_some((name, path))
        })
        .collect()
}

/// The shapes of `path` that no `z` closes.
fn open_shapes(path: &str) -> Vec<&str> {
    path.split(['M', 'm'])
        .skip(1)
        .map(str::trim)
        .filter(|shape| !shape.ends_with(['Z', 'z']))
        .collect()
}

#[test]
fn every_public_icon_path_closes_each_of_its_shapes() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = Vec::new();
    for entry in fs::read_dir(src).unwrap() {
        let file = entry.unwrap().path();
        if file.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        for (name, path) in public_paths(&source) {
            seen.push(name.to_owned());
            if name != ENDS_WHERE_IT_STARTS {
                let open = open_shapes(path);
                assert!(open.is_empty(), "{name} leaves shapes open: {open:?}");
            }
        }
    }
    for name in ["PLUS", "FLIP", "PENCIL", "MORE_DOTS", ENDS_WHERE_IT_STARTS] {
        assert!(seen.iter().any(|s| s == name), "{name} is read: {seen:?}");
    }
}

#[test]
fn an_open_line_is_caught() {
    assert_eq!(open_shapes("M9 9h10v11H9zM5 15V4h10"), ["5 15V4h10"]);
}
