//! The clear layer a closing dialog or hint leaves sits under the toasts, so a toast takes a press
//! at any moment, and over everything else the kit draws.

/// The toasts' sheet, read from its file so the test needs no `toast` feature.
const TOASTS: &str = include_str!("../assets/toast.css");

/// The `z-index` the rule of `css` that starts with `head` sets.
fn layer(css: &str, head: &str) -> Option<i64> {
    css.split_once(&format!("\n{head} {{\n"))
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .and_then(|(body, _)| z_indexes(body).next())
}

/// Every `z-index` a sheet sets to a number.
fn z_indexes(css: &str) -> impl Iterator<Item = i64> + '_ {
    css.split("z-index:")
        .skip(1)
        .filter_map(|rest| rest.split(';').next()?.trim().parse().ok())
}

#[test]
fn the_hold_sits_under_the_toasts() {
    let hold = layer(orangui::DIALOG_CSS, ".press-hold").expect("the hold sets a layer");
    let toasts = layer(TOASTS, ".toast-container").expect("the toasts set a layer");
    assert!(hold < toasts, "the hold at {hold}, the toasts at {toasts}");
}

#[test]
fn the_hold_sits_over_every_sheet_dialog_and_header() {
    let hold = layer(orangui::DIALOG_CSS, ".press-hold").expect("the hold sets a layer");
    for (name, css) in [
        ("COMPONENTS_CSS", orangui::COMPONENTS_CSS),
        ("APP_CSS", orangui::APP_CSS),
        ("SCREEN_CSS", orangui::SCREEN_CSS),
        ("SITE_CSS", orangui::SITE_CSS),
        ("DIALOG_CSS", orangui::DIALOG_CSS),
    ] {
        let highest = z_indexes(css)
            .filter(|z| *z != hold)
            .max()
            .unwrap_or_default();
        assert!(highest < hold, "{name} reaches {highest}, the hold {hold}");
    }
}
