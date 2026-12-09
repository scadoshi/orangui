//! What the stylesheet gates share: the theme blocks of `assets/themes.css` and the WCAG
//! contrast math over their colors.

/// The stylesheet of themes.
pub(crate) const THEMES: &str = include_str!("../../assets/themes.css");

/// One theme's block: its name and every custom property it sets.
pub(crate) struct Block {
    pub(crate) name: String,
    vars: Vec<(String, String)>,
}

/// Every `.theme-*` block in [`THEMES`], then the `:root` defaults a page with no theme class
/// draws in, named `root`.
pub(crate) fn blocks_with_root() -> Vec<Block> {
    let mut out = blocks();
    let start = THEMES.find(":root {").unwrap_or(0);
    let body = THEMES
        .get(start..)
        .and_then(|rest| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    out.push(Block {
        name: "root".to_string(),
        vars: vars(body),
    });
    out
}

/// Every `--name: value;` declared in `body`, one per line.
fn vars(body: &str) -> Vec<(String, String)> {
    body.lines()
        .filter_map(|l| {
            let l = l.trim().strip_prefix("--")?;
            let (k, v) = l.split_once(':')?;
            Some((
                k.trim().to_string(),
                v.trim().trim_end_matches(';').trim().to_string(),
            ))
        })
        .collect()
}

/// Every `.theme-*` block in [`THEMES`].
pub(crate) fn blocks() -> Vec<Block> {
    let mut out = Vec::new();
    let mut rest = THEMES;
    while let Some(start) = rest.find(".theme-") {
        let after = &rest[start + ".theme-".len()..];
        let Some(brace) = after.find('{') else { break };
        let name = after[..brace].trim().to_string();
        let body_start = brace + 1;
        let Some(end) = after[body_start..].find('}') else {
            break;
        };
        let body = &after[body_start..body_start + end];
        out.push(Block {
            name,
            vars: vars(body),
        });
        rest = &after[body_start + end..];
    }
    out
}

impl Block {
    /// The value of `--{key}` as written.
    pub(crate) fn raw(&self, key: &str) -> &str {
        match self.vars.iter().find(|(k, _)| k == key) {
            Some((_, value)) => value,
            None => panic!("{} has no --{key}", self.name),
        }
    }

    /// The value of `--{key}` as a color.
    pub(crate) fn color(&self, key: &str) -> [f64; 3] {
        let value = self.raw(key);
        match hex(value) {
            Some(color) => color,
            None => panic!("{}'s --{key} is not a hex color: {value}", self.name),
        }
    }
}

fn hex(s: &str) -> Option<[f64; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let ch = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    Some([
        f64::from(ch(0)?) / 255.0,
        f64::from(ch(2)?) / 255.0,
        f64::from(ch(4)?) / 255.0,
    ])
}

fn lin(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(rgb: [f64; 3]) -> f64 {
    let [r, g, b] = rgb.map(lin);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The WCAG contrast ratio of `a` against `b`.
pub(crate) fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `color-mix(in srgb, a share, b)`.
pub(crate) fn mix(a: [f64; 3], b: [f64; 3], share: f64) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i] * share + b[i] * (1.0 - share))
}
