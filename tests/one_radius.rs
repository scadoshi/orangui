//! One radius: every container (a panel, a sheet, a dialog, a toast) rounds at the panel radius
//! with the panel padding inside, and every chip and button at the chip radius, the same 14px
//! squircle; a control under 36px scales it to 14/36 of its height, under 40% of it. A box that sits in a container's corner, nearer than the padding (the toast's close),
//! takes the container's radius less the border and its inset instead, so the two curves match.
//! Clickable and read-only chips share the corner and differ by border, hover, press and fill. No
//! rule sets a radius of its own, except the shapes that are no container, chip or button: dots,
//! bars, handles, focus rings and round buttons, and a short strip that rounds at 14/36 of its
//! own height.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test: walks CSS text by byte offsets it finds itself"
)]

/// Every sheet orangui ships.
const SHEETS: [(&str, &str); 8] = [
    ("app.css", include_str!("../assets/app.css")),
    ("components.css", include_str!("../assets/components.css")),
    ("dialog.css", include_str!("../assets/dialog.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("screen.css", include_str!("../assets/screen.css")),
    ("site.css", include_str!("../assets/site.css")),
    ("themes.css", include_str!("../assets/themes.css")),
    ("toast.css", include_str!("../assets/toast.css")),
];

const COMPONENTS: &str = include_str!("../assets/components.css");
const TOAST: &str = include_str!("../assets/toast.css");

/// The radii a rule may set: the panel's, a chip's, and a bottom sheet's top corners.
/// A box in a container's corner may also take [`nested`], the container's radius less the border
/// and its inset.
const ALLOWED: [&str; 3] = [
    "var(--panel-radius)",
    "var(--chip-radius)",
    "var(--panel-radius) var(--panel-radius) 0 0",
];

/// Whether `radius` is the nested formula: a container's radius token less the 1px border and an
/// inset token, floored so it never goes square.
fn nested(radius: &str) -> bool {
    radius
        .strip_prefix("max(0.15rem, calc(var(--")
        .and_then(|rest| rest.split_once(") - 1px - var(--"))
        .is_some_and(|(outer, inset)| outer == "panel-radius" && inset.ends_with(")))"))
}

/// Whether `radius` is 14/36 of a height the rule spells out, scaled like every corner, as a short
/// shape that is no control takes it.
fn scaled_to_height(radius: &str) -> bool {
    radius.starts_with("calc(") && radius.ends_with(" * 14 / 36 * var(--corner-scale))")
}

/// Rules whose shape is no container, chip or button, each with its own radius.
const OUT_OF_SCOPE: [&str; 7] = [
    // The hamburger's bars.
    ".nav-toggle-bar",
    // A theme's color dot.
    ".theme-dot",
    // A hint's and a release's list bullets, round dots.
    ".hint-bullets li::before",
    ".release-card-notes li::before",
    // A bottom sheet's drag handle, a pill.
    ".sheet-handle",
    // A bare link's focus ring, which follows its text.
    ":where(a):not([class]):focus-visible",
    // The gallery's round arrows.
    ".gallery-nav",
];

/// `css` without its comments, the same length so offsets still line up.
fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("*/")
            .map_or(rest.len(), |e| start + e + 2);
        out.extend(
            rest[start..end]
                .chars()
                .map(|c| if c == '\n' { '\n' } else { ' ' }),
        );
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Every style rule in `css` as its selector and its declarations, at-rules looked inside.
fn rules(css: &str) -> Vec<(String, String)> {
    let css = without_comments(css);
    let mut out = Vec::new();
    let mut heads: Vec<String> = Vec::new();
    let mut start = 0;
    for (at, c) in css.char_indices() {
        match c {
            '{' => {
                heads.push(css[start..at].trim().to_owned());
                start = at + 1;
            }
            '}' => {
                if let Some(head) = heads.pop()
                    && !head.starts_with('@')
                {
                    out.push((
                        head.split_whitespace().collect::<Vec<_>>().join(" "),
                        css[start..at].to_owned(),
                    ));
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    out
}

/// The value `body` gives `property`, if it sets it.
fn value(body: &str, property: &str) -> Option<String> {
    body.split(';').find_map(|decl| {
        let (name, value) = decl.split_once(':')?;
        (name.trim() == property).then(|| value.split_whitespace().collect::<Vec<_>>().join(" "))
    })
}

/// The declarations of the first rule whose selector is exactly `selector` in `css`.
fn rule(css: &str, selector: &str) -> String {
    rules(css)
        .into_iter()
        .find(|(head, _)| head == selector)
        .map_or_else(|| panic!("a rule for {selector}"), |(_, body)| body)
}

#[test]
fn every_corner_is_one_squircle() {
    let root = rule(COMPONENTS, ":root");
    let panel = value(&root, "--panel-radius");
    assert_eq!(
        panel.as_deref(),
        Some("calc(0.875rem * var(--corner-scale))"),
        "a 14px corner"
    );
    assert_eq!(
        value(&root, "--chip-radius"),
        panel,
        "chips and containers round alike"
    );
    assert_eq!(
        value(&root, "--panel-pad").as_deref(),
        Some("var(--space-4)")
    );
    assert_eq!(
        value(&rule(COMPONENTS, ":where(*)"), "corner-shape").as_deref(),
        Some("squircle"),
        "every rounded corner is a squircle"
    );
}

#[test]
fn no_rule_sets_a_radius_of_its_own() {
    let mut own = Vec::new();
    for (file, css) in SHEETS {
        for (selector, body) in rules(css) {
            let Some(radius) = value(&body, "border-radius") else {
                continue;
            };
            if !ALLOWED.contains(&radius.as_str())
                && !nested(&radius)
                && !scaled_to_height(&radius)
                && !OUT_OF_SCOPE.contains(&selector.as_str())
            {
                own.push(format!("{file}: {selector} {{ border-radius: {radius} }}"));
            }
        }
    }
    assert!(
        own.is_empty(),
        "radii outside the rule:\n{}",
        own.join("\n")
    );
}

#[test]
fn the_old_corner_tokens_are_gone() {
    for (file, css) in SHEETS {
        for token in ["--radius-readonly", "--radius-control", "--corner-radius"] {
            assert!(!css.contains(token), "{file} still names {token}");
        }
    }
}

#[test]
fn read_only_and_clickable_chips_share_the_chip_radius() {
    for selector in [
        ".chip",
        ".chip-unselected",
        ":where(.tag)",
        ":where(.stat-chip)",
        ".status-tag",
        ".btn",
        ".btn-xs",
        ".btn-action",
    ] {
        assert_eq!(
            value(&rule(COMPONENTS, selector), "border-radius").as_deref(),
            Some("var(--chip-radius)"),
            "{selector}"
        );
    }
}

#[test]
fn containers_take_the_panel_radius_and_padding() {
    let panel = rule(COMPONENTS, ".panel-card");
    assert_eq!(
        value(&panel, "border-radius").as_deref(),
        Some("var(--panel-radius)")
    );
    assert_eq!(
        value(&panel, "padding").as_deref(),
        Some("var(--panel-pad)")
    );
    let toast = rule(TOAST, ".toast-container [role=\"alertdialog\"]");
    assert_eq!(
        value(&toast, "border-radius").as_deref(),
        Some("var(--panel-radius)")
    );
}

#[test]
fn a_stat_tile_inside_a_panel_takes_the_chip_radius() {
    assert_eq!(
        value(&rule(COMPONENTS, ".stats-strip .stat"), "border-radius").as_deref(),
        Some("var(--chip-radius)"),
        "a tile sits at the panel's padding, out of its corner"
    );
}

#[test]
fn a_dock_button_is_its_own_squircle() {
    let button = rule(COMPONENTS, ":where(.action-dock-btn)");
    assert_eq!(
        value(&button, "border-radius").as_deref(),
        Some("var(--chip-radius)"),
        "no bar behind the buttons, so each rounds as a button"
    );
}

#[test]
fn a_menu_s_rows_run_edge_to_edge_and_its_corners_clip_their_hover() {
    let menu = rule(COMPONENTS, ".nav-dropdown-content");
    assert_eq!(
        value(&menu, "padding").as_deref(),
        Some("var(--space-2) 0"),
        "a row's own padding is the menu's inset, so its hover fill meets the edges"
    );
    assert_eq!(
        value(&menu, "overflow-y").as_deref(),
        Some("auto"),
        "the menu clips its rows to its rounded corners"
    );
}

const SCREEN: &str = include_str!("../assets/screen.css");

/// The formula a short control's corner takes: 14/36 of its height, never over the panel's 14px.
const SCALED: &str =
    "min(var(--panel-radius), calc(var(--control-h, 2.25rem) * 14 / 36 * var(--corner-scale)))";

/// `length` in px at a 16px root, for the rem and px lengths these sheets use.
fn px(length: &str) -> Option<f64> {
    length
        .strip_suffix("rem")
        .and_then(|n| n.parse::<f64>().ok())
        .map(|n| n * 16.0)
        .or_else(|| length.strip_suffix("px")?.parse().ok())
}

/// `length`, or the value the sheets give the token it names as `var(--token)`.
fn resolved(all: &[(String, String)], length: &str) -> String {
    length
        .strip_prefix("var(")
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|token| all.iter().find_map(|(_, body)| value(body, token)))
        .unwrap_or_else(|| length.to_owned())
}

/// The classes `selector` names, such as `chip` and `tag` in `:is(.chip, .tag)`.
fn classes(selector: &str) -> Vec<String> {
    selector
        .split('.')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect()
        })
        .collect()
}

#[test]
fn a_short_control_s_corner_stays_under_40_percent_of_its_height() {
    let all: Vec<(String, String)> = rules(COMPONENTS).into_iter().chain(rules(SCREEN)).collect();
    let (selector, _) = all
        .iter()
        .find(|(_, body)| value(body, "--chip-radius").as_deref() == Some(SCALED))
        .unwrap_or_else(|| panic!("a rule scales --chip-radius as {SCALED}"));
    let scaled = classes(selector);
    assert!(scaled.contains(&"chip".to_owned()), "{selector}");
    for class in &scaled {
        let height = all
            .iter()
            .filter(|(head, _)| classes(head).contains(class))
            .find_map(|(_, body)| value(body, "--control-h"))
            .unwrap_or_else(|| panic!(".{class} sets the --control-h it stands at"));
        let h = px(&resolved(&all, &height)).unwrap_or_else(|| panic!(".{class}: {height}"));
        let radius = f64::min(14.0, h * 14.0 / 36.0);
        assert!(radius <= 0.4 * h, ".{class}: {radius}px on {h}px");
        // A button stands 36px and is listed for the hosts that shorten one.
        assert!(h <= 36.0, ".{class} is {h}px, over the full 14px's height");
    }
    // A rule that rounds at the chip radius at an explicit height under 36px scales its corner.
    for (head, body) in &all {
        let rounds = value(body, "border-radius").as_deref() == Some("var(--chip-radius)");
        let short = value(body, "height")
            .as_deref()
            .and_then(px)
            .is_some_and(|h| h < 36.0);
        let covered = classes(head).iter().any(|c| scaled.contains(c))
            || value(body, "--control-h").is_some()
            || value(body, "--chip-radius").is_some();
        assert!(
            !(rounds && short) || covered,
            "{head} is short and keeps the full corner"
        );
    }
}
