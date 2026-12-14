//! Site-style theme picker: the palette as a nav icon square, which opens
//! every allowed theme (sectioned by look, the color-blind themes last) in a
//! [`ThemeSheet`], the apps' sheet, with light and dark as a [`ModePair`] in
//! its header (house rules, Nav: the theme button is the palette alone, and
//! light and dark live in the picker).
//!
//! The sheet is a [`SheetWide::Drawer`], under the bar on a wide window, so
//! the page stays in view beside it as the themes change, and inset along the
//! right edge on a phone. A pick leaves it up through its wipe, so the next
//! theme is one click away; it closes from its ×, a click on the backdrop,
//! Escape or a pull to the right. In a [`NavBar`](crate::NavBar)'s
//! folded menu, opening the sheet folds the menu. The sheet's body, keys and
//! rules are [`ThemeSheet`]'s, so a site and an app draw the same sheet.
//!
//! This is the canonical copy for every site; the host passes its `Signal<ThemeConfig>` in,
//! so how the theme is provided (context, prop drilling) and applied (body
//! class, wrapper div) stays the host's business.

use dioxus::prelude::*;

use crate::page_keys::THEMES_ACTION;
use crate::{NavPanelOpen, SheetFrame, SheetWide, ThemeConfig, ThemeSheet};

/// The palette, the sign for the theme wherever it is named: a stroked
/// painter's palette in the current color, the text color as a rule, the
/// way the apps' menu footer draws it. The theme picker's trigger and a
/// settings row's theme name lead with it.
#[component]
pub fn PaletteIcon() -> Element {
    rsx! {
        svg {
            class: "palette-icon",
            view_box: "0 0 24 24",
            "aria-hidden": "true",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path {
                d: "M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.93 0 1.65-.75 1.65-1.69 0-.44-.18-.84-.44-1.13-.29-.29-.44-.65-.44-1.12a1.64 1.64 0 0 1 1.67-1.67h2c3.05 0 5.55-2.5 5.55-5.55C21.97 6.01 17.46 2 12 2ZM13.5 6.5v.01M17.5 10.5v.01M8.5 7.5v.01M6.5 12.5v.01",
            }
        }
    }
}

/// A mode's icon, solid in the text color: the moon for dark, the sun for
/// light. Drawn as SVG rather than the ☀/☾ glyphs, which most fonts outline
/// and iOS turns into a color emoji.
#[component]
pub fn ModeIcon(dark: bool) -> Element {
    rsx! {
        svg {
            class: "mode-icon",
            view_box: "0 0 24 24",
            "aria-hidden": "true",
            if dark {
                path {
                    fill: "currentColor",
                    d: "M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z",
                }
            } else {
                circle { cx: "12", cy: "12", r: "5", fill: "currentColor" }
                g {
                    stroke: "currentColor",
                    stroke_width: "2.2",
                    stroke_linecap: "round",
                    line { x1: "12", y1: "1.5", x2: "12", y2: "3.5" }
                    line { x1: "12", y1: "20.5", x2: "12", y2: "22.5" }
                    line { x1: "1.5", y1: "12", x2: "3.5", y2: "12" }
                    line { x1: "20.5", y1: "12", x2: "22.5", y2: "12" }
                    line { x1: "4.6", y1: "4.6", x2: "6", y2: "6" }
                    line { x1: "18", y1: "18", x2: "19.4", y2: "19.4" }
                    line { x1: "4.6", y1: "19.4", x2: "6", y2: "18" }
                    line { x1: "18", y1: "6", x2: "19.4", y2: "4.6" }
                }
            }
        }
    }
}

/// The dark/light toggle that sits in a settings screen's theme row, beside its pencil: an icon
/// button showing the mode in use (the moon in dark, the sun in light), as the nav's mode toggle
/// does, named for the switch a press makes ("Switch to light mode"). The host flips and saves the
/// mode in `onclick`. With `dark_only`, for a theme with no light mode, it is the moon, disabled
/// and named for why.
#[component]
pub fn DarkModeButton(
    is_dark: bool,
    onclick: EventHandler<MouseEvent>,
    /// Whether the theme has no light mode to switch to.
    #[props(default)]
    dark_only: bool,
) -> Element {
    let is_dark = is_dark || dark_only;
    let label = if dark_only {
        DARK_ONLY_LABEL
    } else if is_dark {
        "Switch to light mode"
    } else {
        "Switch to dark mode"
    };
    rsx! {
        button {
            class: "btn-action btn-icon",
            r#type: "button",
            "aria-label": label,
            title: label,
            disabled: dark_only,
            onclick: move |evt| onclick.call(evt),
            ModeIcon { dark: is_dark }
        }
    }
}

/// What a disabled light-mode control says on hover, for a theme with no light mode.
pub const DARK_ONLY_LABEL: &str = "This theme is dark only";

/// One square of a light and dark pair, for [`ModePair`] and a host's own pair: the sun or the
/// moon, lit when its mode is the one in use. The sun is disabled when the theme has no light
/// mode. `on_press` gets the square's mode, `true` for dark.
#[component]
pub fn ModeSquare(
    /// The mode this square stands for.
    dark: bool,
    /// Whether this square's mode is the one in use.
    lit: bool,
    /// Whether the theme in use has no light mode.
    dark_only: bool,
    on_press: EventHandler<bool>,
) -> Element {
    let label = if dark { "Dark" } else { "Light" };
    let off = dark_only && !dark;
    rsx! {
        button {
            r#type: "button",
            class: if lit { "btn-action nav-icon active" } else { "btn-action nav-icon" },
            "aria-label": label,
            title: if off { DARK_ONLY_LABEL } else { label },
            "aria-pressed": if lit { "true" } else { "false" },
            disabled: off,
            onclick: move |_| on_press.call(dark),
            ModeIcon { dark }
        }
    }
}

/// Light and dark as two icon squares, the sun then the moon, the mode in use
/// lit. A press sets that mode on `theme`, keeps its name and hands the new
/// theme to `on_change`, for the host to save. `shown` is what shows as
/// current when that should lag behind `theme`, as during a wipe. While
/// `theme` has no light mode the sun is disabled.
#[component]
pub fn ModePair(
    theme: Signal<ThemeConfig>,
    shown: ReadSignal<ThemeConfig>,
    /// Called with the theme after a press sets it on `theme`, such as to save it.
    #[props(default)]
    on_change: Option<EventHandler<ThemeConfig>>,
) -> Element {
    let is_dark = shown.read().is_dark || shown.read().is_dark_only();
    let dark_only = theme.read().is_dark_only();
    rsx! {
        div { class: "mode-pair", role: "group", "aria-label": "Mode",
            for dark in [false, true] {
                ModeSquare {
                    key: "{dark}",
                    dark,
                    lit: dark == is_dark,
                    dark_only,
                    on_press: move |dark| set_mode(theme, dark, on_change),
                }
            }
        }
    }
}

/// Sets `dark` on `theme`, keeping its name, then hands the new theme to `on_change`. A theme
/// with no light mode stays dark.
fn set_mode(
    mut theme: Signal<ThemeConfig>,
    dark: bool,
    on_change: Option<EventHandler<ThemeConfig>>,
) {
    let name = theme.read().name.clone();
    let next = ThemeConfig {
        name,
        is_dark: dark,
    }
    .in_supported_mode();
    theme.set(next.clone());
    if let Some(on_change) = on_change {
        on_change.call(next);
    }
}

/// The theme button: the palette as a nav icon square, no name. It opens the
/// themes in a [`ThemeSheet`] (`div.theme-picker-sheet`, after
/// `div.theme-picker`), a drawer on a wide window, with a [`ModePair`] in its
/// header. Each pick and each mode press goes to `on_change`.
#[component]
pub fn ThemePicker(
    theme: Signal<ThemeConfig>,
    /// What the trigger and the mode toggle show as current when that should
    /// lag behind `theme`, as during a wipe. Defaults to `theme`.
    #[props(default)]
    shown: Option<Signal<ThemeConfig>>,
    /// The menu's open state, when the host wants it: a nav with menus of its
    /// own passes one so it can keep a single menu open at a time. Defaults to
    /// the picker's own.
    #[props(default)]
    open: Option<Signal<bool>>,
    /// A hint's open signal, for the sheet header's "?".
    #[props(default)]
    hint: Option<Signal<bool>>,
    /// Called with the theme after a pick or a mode press sets it on `theme`, such as to save it.
    #[props(default)]
    on_change: Option<EventHandler<ThemeConfig>>,
) -> Element {
    // Always taken, so the hook order holds whether or not the host passes one.
    let own_open = use_signal(|| false);
    let mut open = open.unwrap_or(own_open);
    let shown = shown.unwrap_or(theme);
    // Inside a NavBar's folded menu the sheet slides in as the menu folds, so the
    // two never stack; at bar widths the panel is already closed.
    let nav = try_use_context::<NavPanelOpen>();
    use_effect(move || {
        if open()
            && let Some(mut nav) = nav
        {
            nav.0.set(false);
        }
    });

    rsx! {
        div { class: "theme-picker",
            button {
                r#type: "button",
                class: "btn-action nav-icon",
                "data-action": THEMES_ACTION,
                "aria-label": "Theme",
                title: "Theme",
                aria_expanded: "{open()}",
                onclick: move |_| {
                    let next = !open();
                    open.set(next);
                },
                PaletteIcon {}
            }
        }
        div { class: "theme-picker-sheet",
            SheetFrame { wide: SheetWide::Drawer,
                ThemeSheet {
                    open,
                    theme,
                    shown: ReadSignal::from(shown),
                    hint,
                    on_save: move |picked| {
                        if let Some(on_change) = on_change {
                            on_change.call(picked);
                        }
                    },
                    trailing: rsx! { ModePair { theme, shown, on_change } },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_mode_toggle_is_the_icon_of_the_mode_in_use_named_for_the_switch() {
        fn dark() -> Element {
            rsx! { DarkModeButton { is_dark: true, onclick: |_| {} } }
        }
        fn light() -> Element {
            rsx! { DarkModeButton { is_dark: false, onclick: |_| {} } }
        }
        let html = render(dark);
        assert!(
            html.contains(r#"class="btn-action btn-icon""#),
            "an icon button: {html}"
        );
        assert!(
            html.contains(r#"aria-label="Switch to light mode""#)
                && html.contains(r#"title="Switch to light mode""#),
            "{html}"
        );
        assert!(
            html.contains("M21 12.8"),
            "the moon, the mode in use: {html}"
        );
        assert!(!html.contains(">Dark<"), "no word: {html}");
        let html = render(light);
        assert!(
            html.contains(r#"aria-label="Switch to dark mode""#),
            "{html}"
        );
        assert!(html.contains("<circle"), "the sun: {html}");
        assert!(!html.contains(">Light<"), "{html}");
    }

    thread_local! {
        static SAVED: std::cell::RefCell<Vec<(ThemeConfig, ThemeConfig)>> = const { std::cell::RefCell::new(Vec::new()) };
        static PAIR: std::cell::Cell<Option<(Signal<ThemeConfig>, EventHandler<ThemeConfig>)>> =
            const { std::cell::Cell::new(None) };
    }

    #[test]
    fn a_mode_press_sets_the_mode_then_hands_the_theme_to_on_change() {
        fn app() -> Element {
            let theme = use_signal(|| ThemeConfig {
                name: "rustbelt".to_string(),
                is_dark: false,
            });
            // Keeps what the host is told beside what the signal holds as it is told.
            let saved = use_callback(move |picked: ThemeConfig| {
                let held = theme.peek().clone();
                SAVED.with(|s| s.borrow_mut().push((picked, held)));
            });
            let on_change = EventHandler::new(move |picked| saved.call(picked));
            PAIR.with(|p| p.set(Some((theme, on_change))));
            rsx! { ModePair { theme, shown: theme, on_change } }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let (theme, on_change) = PAIR.with(std::cell::Cell::get).unwrap();
        dom.in_scope(ScopeId::APP, || set_mode(theme, true, Some(on_change)));
        let dark = ThemeConfig {
            name: "rustbelt".to_string(),
            is_dark: true,
        };
        dom.in_runtime(|| assert_eq!(*theme.peek(), dark));
        SAVED.with(|s| assert_eq!(*s.borrow(), vec![(dark.clone(), dark)]));
        // With no handler the press still sets the mode.
        dom.in_scope(ScopeId::APP, || set_mode(theme, false, None));
        dom.in_runtime(|| assert!(!theme.peek().is_dark));
        SAVED.with(|s| assert_eq!(s.borrow().len(), 1));
    }

    #[test]
    fn a_dark_only_theme_greys_out_light_and_stays_dark_on_a_press() {
        fn pair() -> Element {
            // A light pick stored before the theme lost its light mode.
            let theme = use_signal(|| ThemeConfig {
                name: "nord".to_string(),
                is_dark: false,
            });
            PAIR.with(|p| p.set(Some((theme, EventHandler::new(|_| {})))));
            rsx! { ModePair { theme, shown: theme } }
        }
        fn settings_row() -> Element {
            rsx! { DarkModeButton { is_dark: false, dark_only: true, onclick: |_| {} } }
        }
        fn both_modes() -> Element {
            let theme = use_signal(|| ThemeConfig {
                name: "osaka-jade".to_string(),
                is_dark: true,
            });
            rsx! { ModePair { theme, shown: theme } }
        }
        let mut dom = VirtualDom::new(pair);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let mut buttons = html.split("<button").skip(1);
        let light = buttons.next().unwrap_or_default();
        let dark = buttons.next().unwrap_or_default();
        assert!(
            light.contains(r#"aria-label="Light""#) && light.contains("disabled"),
            "light is a disabled button: {light}"
        );
        assert!(light.contains(DARK_ONLY_LABEL), "{light}");
        assert!(!light.contains("active"), "{light}");
        assert!(
            dark.contains("nav-icon active") && !dark.contains("disabled"),
            "dark is lit: {dark}"
        );
        let (theme, _) = PAIR.with(std::cell::Cell::get).unwrap();
        dom.in_scope(ScopeId::APP, || set_mode(theme, false, None));
        dom.in_runtime(|| assert!(theme.peek().is_dark, "a press for light stays dark"));

        let html = render(settings_row);
        assert!(html.contains("disabled"), "{html}");
        assert!(html.contains("M21 12.8"), "the moon: {html}");
        assert!(!render(both_modes).contains("disabled"));
    }

    #[test]
    fn the_open_picker_starts_with_its_search_field() {
        fn app() -> Element {
            let theme = use_signal(ThemeConfig::default);
            let open = use_signal(|| true);
            rsx! { ThemePicker { theme, open } }
        }
        let html = render(app);
        let field = html.find(r#"class="theme-search""#);
        assert!(field.is_some(), "{html}");
        assert!(
            field < html.find("theme-group-label"),
            "above the themes: {html}"
        );
    }
}
