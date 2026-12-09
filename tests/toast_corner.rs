//! Toasts and banners sit in the bottom-left corner as the action dock's [+] sits in the
//! bottom-right one: as far from the screen's side edge as from its bottom edge, measured from
//! the physical edges, on a phone with a home indicator and on the web alike. One gap,
//! `--corner-gap`, places all three, so they sit on the same 45 degree line from their corners.
//! A screen's dock lifts the toasts clear of its buttons. A toast rounds at the panel radius.
//!
//! A toast rises in from below the bottom edge by translate only, and drifts up as it fades when
//! it leaves. Toasts stack in a column, a gap apart, none over another.

#![expect(
    clippy::float_arithmetic,
    reason = "a test: works out CSS lengths in px"
)]

const TOAST: &str = include_str!("../assets/toast.css");
const COMPONENTS: &str = include_str!("../assets/components.css");
const TOAST_STACK: &str = include_str!("../src/toast_stack.rs");

/// What a toast's entrance starts from: its own height, the corner
/// gap and the keyboard below its spot, and its shadow's reach, so it is wholly below the edge.
const BELOW_THE_EDGE: &str =
    "0 calc(100% + var(--corner-gap) + var(--keyboard-inset, 0px) + var(--space-4))";

/// The declarations of the first rule whose selector is exactly `selector` in `css`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let opening = format!("\n{selector} {{");
    let (_, rest) = css
        .split_once(&opening)
        .unwrap_or_else(|| panic!("a rule for {selector}"));
    let (body, _) = rest
        .split_once('}')
        .unwrap_or_else(|| panic!("the end of {selector}"));
    body
}

/// The value `property` takes in `declarations`, if it is declared there.
fn value<'css>(declarations: &'css str, property: &str) -> Option<&'css str> {
    let prefix = format!("{property}:");
    declarations
        .lines()
        .find_map(|line| line.trim().strip_prefix(prefix.as_str()))
        .map(|v| v.trim().trim_end_matches(';'))
}

/// The body of the keyframe stop `stop` (`from`, `to`, `0%`, ...) in `@keyframes name`.
fn keyframe<'css>(css: &'css str, name: &str, stop: &str) -> &'css str {
    let (_, rest) = css
        .split_once(&format!("@keyframes {name} {{"))
        .unwrap_or_else(|| panic!("keyframes {name}"));
    let (_, rest) = rest
        .split_once(&format!("{stop} {{"))
        .unwrap_or_else(|| panic!("{name}'s {stop}"));
    rest.split_once('}').map_or("", |(body, _)| body)
}

/// A length in px: `expr` written with `var(--corner-gap)`, `var(--space-2)`,
/// `var(--keyboard-inset, 0px)`, `env(safe-area-inset-*, 0px)`, px, rem, `+`, `/` and `calc()`,
/// on a device whose home indicator's safe area is `bottom_inset` px and whose side safe area is
/// none.
fn px(expr: &str, bottom_inset: f64) -> f64 {
    let gap = value(rule(COMPONENTS, ":root"), "--corner-gap").unwrap_or("0px");
    let resolved = expr
        .replace("var(--corner-gap)", gap)
        .replace("var(--keyboard-inset, 0px)", "0px")
        .replace("var(--toast-dock-clear)", "0px")
        .replace("var(--space-2)", "0.5rem")
        .replace(
            "env(safe-area-inset-bottom, 0px)",
            &format!("{bottom_inset}px"),
        )
        .replace("env(safe-area-inset-left, 0px)", "0px")
        .replace("calc", "");
    eval(&resolved)
}

/// Sums `expr`'s `+`-separated terms, each a length or a length `/` a number, brackets ignored.
fn eval(expr: &str) -> f64 {
    let flat: String = expr.chars().filter(|c| !matches!(c, '(' | ')')).collect();
    flat.split('+')
        .map(|term| {
            let (length, divisor) = term
                .split_once('/')
                .map_or((term, 1.0), |(l, d)| (l, d.trim().parse().unwrap_or(1.0)));
            let length = length.trim();
            let number = |unit: &str| {
                length
                    .strip_suffix(unit)
                    .and_then(|n| n.parse::<f64>().ok())
            };
            number("rem").map_or_else(|| number("px").unwrap_or(f64::NAN), |rem| rem * 16.0)
                / divisor
        })
        .sum()
}

#[test]
fn one_corner_gap_from_the_home_indicator_places_the_dock_the_toasts_and_the_banners() {
    assert_eq!(
        value(rule(COMPONENTS, ":root"), "--corner-gap"),
        Some("calc(env(safe-area-inset-bottom, 0px) / 2 + var(--space-2))"),
        "half the home indicator's strip plus a margin, clear of the rounded corner"
    );
    assert_eq!(
        value(rule(COMPONENTS, ".action-dock"), "--dock-gap"),
        Some("var(--corner-gap)")
    );
    for (css, selector, bottom) in [
        (
            TOAST,
            ".toast-container",
            "calc(var(--corner-gap) + var(--toast-dock-clear) + var(--keyboard-inset, 0px))",
        ),
        (
            COMPONENTS,
            ".banner-stack",
            "calc(var(--corner-gap) + var(--keyboard-inset, 0px))",
        ),
    ] {
        let stack = rule(css, selector);
        assert_eq!(
            value(stack, "left"),
            Some("var(--corner-gap)"),
            "{selector}"
        );
        assert_eq!(
            value(stack, "bottom"),
            Some(bottom),
            "{selector}: rides the keyboard, as the dock does"
        );
        assert_eq!(
            value(stack, "top"),
            None,
            "nothing anchors {selector} to the top"
        );
    }
}

#[test]
fn a_screen_s_dock_lifts_the_toasts_clear_of_its_buttons() {
    assert_eq!(
        value(rule(TOAST, ".toast-container"), "--toast-dock-clear"),
        Some("0px")
    );
    let lifted = rule(
        TOAST,
        ":root:has(.action-dock:not(.sheet-dock)) .toast-container",
    );
    let clear = value(lifted, "--toast-dock-clear").unwrap_or_default();
    let button = value(rule(COMPONENTS, ":where(.action-dock-btn)"), "height").unwrap_or_default();
    assert!(
        clear.contains(button),
        "the dock button's height and a gap: {clear}"
    );
}

/// A host sets the dock's size on its theme element as often as on `:root`, so the stack works
/// its clearance out from the size it inherits, never from `:root`'s.
#[test]
fn the_dock_clearance_reads_the_size_where_the_stack_inherits_it() {
    let top_level = TOAST
        .lines()
        .filter(|l| l.trim_end().ends_with('{') && !l.starts_with([' ', '@']));
    for line in top_level {
        let selector = line.trim_end().trim_end_matches('{').trim();
        let body = rule(TOAST, selector);
        if body.contains("--toast-dock-clear:") {
            assert!(
                selector.ends_with(".toast-container"),
                "{selector} sets the clearance off the stack"
            );
        }
    }
}

#[test]
fn the_toast_s_side_and_bottom_gaps_match_with_and_without_a_home_indicator() {
    let stack = rule(TOAST, ".toast-container");
    let left = value(stack, "left").unwrap_or_default();
    let bottom = value(stack, "bottom").unwrap_or_default();
    // An iPhone in portrait: a 34px home indicator strip and no side safe area. Then the web.
    for (bottom_inset, device) in [(34.0, "iPhone"), (0.0, "web")] {
        let (l, b) = (px(left, bottom_inset), px(bottom, bottom_inset));
        assert!((l - b).abs() < 0.01, "{device}: left {l}px, bottom {b}px");
    }
    assert!(
        (px(left, 34.0) - 25.0).abs() < 0.01,
        "17px of the strip plus 8px"
    );
    let dock = value(rule(COMPONENTS, ".action-dock"), "--dock-gap").unwrap_or_default();
    assert!(
        (px(dock, 34.0) - px(left, 34.0)).abs() < 0.01,
        "the toast and the [+] sit on the same line from their corners"
    );
}

#[test]
fn the_toast_takes_the_panel_corner_and_a_plain_close() {
    let toast = rule(TOAST, ".toast-container [role=\"alertdialog\"]");
    assert_eq!(value(toast, "border-radius"), Some("var(--panel-radius)"));
    let close = rule(TOAST, ".toast-container [role=\"alertdialog\"] button");
    assert_eq!(value(close, "background"), Some("transparent"), "no fill");
    assert_eq!(value(close, "border"), Some("none"), "no square");
}

#[test]
fn toasts_stack_in_a_column_none_over_another() {
    let list = rule(TOAST, ".toast-container ol");
    assert_eq!(
        value(list, "flex-direction"),
        Some("column-reverse"),
        "the newest at the bottom"
    );
    assert_eq!(value(list, "gap"), Some("var(--space-2)"));
    assert!(
        !TOAST.contains("margin-bottom: -"),
        "no toast pulled over another"
    );
    assert_eq!(
        value(rule(TOAST, ".toast-container"), "max-width"),
        Some("min(28rem, calc(100vw - 2 * var(--corner-gap)))")
    );
}

#[test]
fn a_toast_rises_from_below_the_bottom_edge_by_translate_alone() {
    let from = keyframe(TOAST, "toast-rise-in", "from");
    assert_eq!(value(from, "translate"), Some(BELOW_THE_EDGE));
    assert_eq!(value(from, "opacity"), None, "it moves; it does not fade");
    assert_eq!(
        value(keyframe(TOAST, "toast-rise-in", "to"), "translate"),
        Some("0")
    );
}

/// Where a leaving toast drifts to as it fades: a little way up from its spot.
const DRIFT: &str = "translateY(-0.75rem)";

#[test]
fn a_toast_that_leaves_drifts_up_and_fades_out() {
    let js = orangui::TOAST_LEAVE_JS;
    assert!(js.contains("new MutationObserver"), "{js}");
    assert!(
        js.contains(&format!("{{ transform: '{DRIFT}', opacity: 0 }}")),
        "it drifts up a little as it fades: {js}"
    );
    assert!(
        js.contains("{ opacity: 0 }"),
        "under reduced motion it only fades: {js}"
    );
    assert!(
        !js.contains("innerHeight - box.top"),
        "it no longer falls below the edge: {js}"
    );
    assert!(
        TOAST_STACK.contains("document::eval(crate::TOAST_LEAVE_JS)"),
        "ToastStack installs it"
    );
}

#[test]
fn a_width_change_eases_holding_a_one_line_message_to_one_line() {
    let js = orangui::TOAST_WIDTH_JS;
    assert!(js.contains("toast.animate([{ width:"), "{js}");
    assert!(
        js.contains("prefers-reduced-motion: reduce"),
        "it jumps under reduced motion: {js}"
    );
    assert!(
        js.contains("offsetWidth"),
        "it reads layout widths, so the arrival's scale is no change: {js}"
    );
    assert!(
        TOAST_STACK.contains("document::eval(crate::TOAST_WIDTH_JS)"),
        "ToastStack installs it"
    );
    let older = TOAST
        .split(".toast-container .toast-easing [id$=\"-label\"],")
        .nth(1)
        .expect("an easing toast's label rule");
    let rule = older.split('}').next().expect("rule ends");
    assert!(rule.contains("white-space: nowrap"), "{rule}");
    assert!(rule.contains("text-overflow: ellipsis"), "{rule}");
}
