//! One theme sheet on every host: the sites' `ThemePicker` opens the same sheet body the apps'
//! `ThemeSheet` draws (its search, plain clear, group chips, rows and empty state), styled by one set
//! of rules.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use orangui::{
    SheetFrame, SheetWide, ThemeConfig, ThemePicker, ThemeSheet, use_overlay_back_stack,
};

const COMPONENTS: &str = include_str!("../assets/components.css");

/// The declarations of the first rule whose selector is exactly `selector`, or `""`.
fn rule(selector: &str) -> &'static str {
    let head = format!("\n{selector} {{");
    COMPONENTS
        .split_once(head.as_str())
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

/// Mounts `app`, lets its effects run, and renders it, inside a runtime for the timers a sheet
/// starts.
fn render(app: fn() -> Element) -> String {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let _entered = runtime.enter();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..8 {
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

/// The sheet's body: from its search bar to the end of its last theme row.
fn body(html: &str) -> &str {
    let start = html.find(r#"<div class="theme-search-bar""#).unwrap();
    let end = html.rfind("</button>").unwrap();
    html.get(start..end).unwrap()
}

fn nord() -> ThemeConfig {
    ThemeConfig {
        name: "nord".to_string(),
        is_dark: true,
    }
}

#[test]
fn the_site_picker_opens_the_app_sheet_body() {
    fn site() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let theme = use_signal(nord);
        let open = use_signal(|| true);
        rsx! { ThemePicker { theme, open } }
    }
    fn app() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let theme = use_signal(nord);
        let open = use_signal(|| true);
        rsx! {
            SheetFrame { wide: SheetWide::Drawer,
                ThemeSheet { open, theme, on_save: |_| {} }
            }
        }
    }
    let site = render(site);
    let app = render(app);
    assert!(body(&app).contains(r#"class="pref-row selected""#), "{app}");
    assert_eq!(body(&site), body(&app), "the site picker's sheet body");
}

#[test]
fn one_dot_size_and_no_site_only_rows() {
    let dot = rule(".theme-dot");
    assert!(
        dot.contains("width: 0.7rem;") && dot.contains("height: 0.7rem;"),
        "the dots live in the shared sheet: {dot}"
    );
    assert!(!rule(".theme-swatches").is_empty(), "the swatch strip too");
    for gone in [
        ".theme-picker-sheet .theme-dot",
        ".theme-picker-sheet .theme-swatches",
        ".theme-picker-sheet .nav-dropdown-item",
        ".theme-picker-sheet .nav-dropdown-label",
    ] {
        assert!(
            !COMPONENTS.contains(gone),
            "{gone} still styles a second sheet"
        );
    }
}

#[test]
fn a_host_can_leave_the_search_out() {
    fn app() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let theme = use_signal(nord);
        let open = use_signal(|| true);
        rsx! { ThemeSheet { open, theme, search: false, on_save: |_| {} } }
    }
    let html = render(app);
    assert!(!html.contains("theme-search"), "no search bar: {html}");
    assert!(
        html.contains(r#"class="pref-row selected""#),
        "the rows stay: {html}"
    );
}

#[test]
fn the_theme_button_is_the_palette_alone_and_light_and_dark_sit_in_the_sheet() {
    fn site() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let theme = use_signal(|| ThemeConfig {
            name: "gruvbox".to_string(),
            is_dark: false,
        });
        let open = use_signal(|| true);
        rsx! { ThemePicker { theme, open } }
    }
    let html = render(site);
    let trigger = html
        .split_once(r#"<div class="theme-picker">"#)
        .and_then(|(_, rest)| rest.split_once("</button>"))
        .map_or("", |(button, _)| button);
    assert!(
        trigger.contains(r#"class="btn-action nav-icon""#),
        "{trigger}"
    );
    assert!(trigger.contains(r#"aria-label="Theme""#), "{trigger}");
    assert!(trigger.contains("palette-icon"), "{trigger}");
    assert!(!trigger.contains("Gruvbox"), "no theme name: {trigger}");
    assert!(
        !html.contains("mode-toggle"),
        "no mode toggle in the nav: {html}"
    );
    let pair = html
        .split_once(r#"<div class="mode-pair""#)
        .map_or("", |(_, rest)| rest);
    let mut buttons = pair.split("<button").skip(1);
    let light = buttons.next().unwrap_or_default();
    let dark = buttons.next().unwrap_or_default();
    assert!(
        light.contains(r#"aria-label="Light""#) && light.contains("nav-icon active"),
        "light, the mode in use, lit first in the sheet's header: {light}"
    );
    assert!(
        dark.contains(r#"aria-label="Dark""#) && !dark.contains("active"),
        "{dark}"
    );
}

#[test]
fn a_dark_only_theme_s_picker_greys_out_light() {
    fn site() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let theme = use_signal(nord);
        let open = use_signal(|| true);
        rsx! { ThemePicker { theme, open } }
    }
    let html = render(site);
    let pair = html
        .split_once(r#"<div class="mode-pair""#)
        .map_or("", |(_, rest)| rest);
    let mut buttons = pair.split("<button").skip(1);
    let light = buttons.next().unwrap_or_default();
    let dark = buttons.next().unwrap_or_default();
    let light_tag = light.split_once('>').map_or("", |(tag, _)| tag);
    let dark_tag = dark.split_once('>').map_or("", |(tag, _)| tag);
    assert!(
        light_tag.contains(r#"aria-label="Light""#) && light_tag.contains("disabled"),
        "light cannot be chosen: {light_tag}"
    );
    assert!(
        dark_tag.contains("nav-icon active") && !dark_tag.contains("disabled"),
        "{dark_tag}"
    );
    let disabled = rule(":is(.btn, .btn-xs, .btn-action, .stepper-btn):disabled");
    assert!(
        disabled.contains("cursor: not-allowed;"),
        "the kit's disabled look reaches the square: {disabled}"
    );
}

#[test]
fn the_theme_in_use_is_filled() {
    let selected = rule(".pref-row.selected");
    assert!(
        selected.contains("background-color: var(--accent-primary);"),
        "{selected}"
    );
    assert!(
        selected.contains("color: var(--on-accent-primary, var(--bg-primary));"),
        "{selected}"
    );
}

#[test]
fn a_group_s_name_is_a_bold_heading_in_the_text_color_on_the_left() {
    let label = rule(".theme-group-label");
    assert!(label.contains("justify-content: flex-start;"), "{label}");
    let name = rule(".theme-group-name");
    assert!(name.contains("color: var(--text-primary);"), "{name}");
    assert!(name.contains("font-size: 1rem;"), "{name}");
    assert!(name.contains("font-weight: 700;"), "{name}");
    // The search's label stays a small muted label, not a heading.
    let search = rule(".theme-search-label");
    assert!(
        search.contains("color: var(--ink-text-muted, var(--text-muted));"),
        "{search}"
    );
    assert!(search.contains("font-size: 0.75rem;"), "{search}");
}
