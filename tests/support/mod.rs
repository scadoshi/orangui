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

/// The six light themes that keep their official colors, text included, with no darker copy.
const OFFICIAL_LIGHT: [&str; 6] = [
    "everforest-light",
    "catppuccin-light",
    "tokyo-night-light",
    "rose-pine-light",
    "ayu-light",
    "solarized-light",
];

/// Whether `name` is one of the six light themes that keep their official colors. Their contrast
/// is judged by eye, so a gate that holds a tone to a contrast floor leaves these six alone.
pub(crate) fn keeps_official_colors(name: &str) -> bool {
    OFFICIAL_LIGHT.contains(&name)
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
    while let Some((_, after)) = rest.split_once(".theme-") {
        let Some((name, tail)) = after.split_once('{') else {
            break;
        };
        let Some((body, next)) = tail.split_once('}') else {
            break;
        };
        out.push(Block {
            name: name.trim().to_string(),
            vars: vars(body),
        });
        rest = next;
    }
    out
}

impl Block {
    /// Whether the block sets `--{key}`.
    pub(crate) fn has(&self, key: &str) -> bool {
        self.vars.iter().any(|(k, _)| k == key)
    }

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
    let ch = |i: usize| u8::from_str_radix(s.get(i..i.checked_add(2)?)?, 16).ok();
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

/// Every innermost rule in `css`, as (selector, declarations), whitespace collapsed.
pub(crate) fn rules(css: &str) -> Vec<(String, String)> {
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

/// The declarations of the first rule in `css` whose selector is exactly `selector`, whitespace
/// collapsed, or empty when there is none.
pub(crate) fn body(css: &str, selector: &str) -> String {
    rules(css)
        .into_iter()
        .find(|(head, _)| head == selector)
        .map_or_else(String::new, |(_, body)| body)
}

/// Mounts `app`, lets its effects run, and renders it, inside a runtime for the timers a
/// component starts.
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let _entered = runtime.enter();
    let mut dom = dioxus::prelude::VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..8 {
        dom.process_events();
        dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}
