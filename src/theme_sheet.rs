//! The app's theme sheet: every allowed theme as a row, previewed live as it
//! is picked. Styled by `assets/app.css`.
//!
//! What a save means (an API call, a local store) and what each outcome says
//! (a toast) stay the host's, through [`ThemeSheet`]'s callbacks.
//!
//! On a keyboard, while the sheet is open and no dialog is over it, the
//! arrows and `h` `j` `k` `l` move focus through the rows (the theme cursor),
//! Enter picks the focused one, and Enter with no row in focus closes the
//! sheet. The search field over the rows keeps its own Enter, which applies
//! the top match ([`ThemeSearch`]).

use dioxus::prelude::*;

use crate::theme_search::{EnterPress, NoThemeMatch, ThemeSearch, enter_press};
use crate::{
    BottomSheet, ModePair, SheetDim, ThemeConfig, display_theme_name, filter_theme_groups,
    top_theme,
};

/// The sheet's Enter, installed once per page by [`ThemeSheet`]: with no
/// button or link in the open sheet in focus, Enter closes it, except in the
/// search field, whose Enter is its own. The theme
/// cursor takes the moves. Nothing happens while a dialog is open.
const THEME_KEYS_JS: &str = r#"
if (!window.__oranguiThemeKeys) {
    window.__oranguiThemeKeys = true;
    document.addEventListener('keydown', (e) => {
        if (e.isComposing || document.querySelector('.alert-dialog[data-state="open"]')) return;
        const sheet = Array.from(document.querySelectorAll('.bottom-sheet.show'))
            .find((s) => s.querySelector('.theme-swatches, .theme-thumb'));
        if (!sheet) return;
        const focus = document.activeElement;
        if (focus && focus.closest('.theme-search')) return;
        const onControl = focus && (focus.tagName === 'BUTTON' || focus.tagName === 'A');
        if (e.key === 'Enter' && !(onControl && sheet.contains(focus))) {
            const close = sheet.querySelector('.sheet-close');
            e.preventDefault();
            if (close) close.click();
        }
    }, true);
}
"#;

/// One selectable theme row: name on the left, the host's thumbnail or the swatch dots on the
/// right, inside the theme's own class, so colors stay defined only in themes.css.
#[component]
fn ThemeRow(
    /// Whether Enter in the search applies this theme, which the row shows as the cursor does.
    enter_target: bool,
    theme: String,
    mode: String,
    mut live: Signal<ThemeConfig>,
    dark: Memo<bool>,
    on_pick: EventHandler<ThemeConfig>,
    thumb: Option<Callback<ThemeConfig, Element>>,
) -> Element {
    let is_selected = live.read().name == theme;
    let tile = ThemeConfig {
        name: theme.clone(),
        is_dark: dark(),
    };
    let click_theme = theme.clone();
    rsx! {
        button {
            r#type: "button",
            class: match (is_selected, enter_target) {
                (true, true) => "pref-row selected enter-target",
                (true, false) => "pref-row selected",
                (false, true) => "pref-row enter-target",
                (false, false) => "pref-row",
            },
            onclick: move |_| {
                if live.peek().name == click_theme {
                    return;
                }
                let picked = ThemeConfig {
                    name: click_theme.clone(),
                    is_dark: dark(),
                };
                live.set(picked.clone());
                on_pick.call(picked);
            },
            div { class: "pref-row-inner",
                span { "{display_theme_name(&theme)}" }
                if let Some(thumb) = thumb {
                    div { class: "theme-thumb theme-{theme}-{mode}", {thumb.call(tile)} }
                } else {
                    div { class: "theme-swatches theme-{theme}-{mode}",
                        for n in 1..=6 {
                            span { class: "theme-dot", style: "background:var(--palette-{n})" }
                        }
                    }
                }
            }
        }
    }
}

/// Bottom sheet for picking a theme. A tap draws the app in the pick by
/// setting `theme`, the app's live theme, and hands it to `on_save` at
/// once, as a press on the header's light or dark ([`ModePair`]) does; the
/// sheet stays open to keep browsing, and the ×, a drag down and the
/// backdrop only close it. Undoing a pick is a tap on the row before.
///
/// On a keyboard the theme cursor walks the rows, Enter picks, and Enter with no row in focus closes (see the module
/// docs). With `search` off the sheet is the rows alone. Registers with the [`OverlayBackStack`](crate::OverlayBackStack)
/// through [`BottomSheet`].
///
/// A host that picks something other than the app's theme (an app icon, say) hands its own
/// signal as `theme`, its rows' look as `thumb`, a row of its own as `leading`, and its Save as
/// `children`. A `theme` whose name is no row's lights none, for a leading row that stands for no
/// theme.
#[component]
pub fn ThemeSheet(
    mut open: Signal<bool>,
    /// The app's live theme. Each pick is written here.
    mut theme: Signal<ThemeConfig>,
    /// Called with each pick as it is made.
    on_save: EventHandler<ThemeConfig>,
    /// A hint's open signal, for the sheet header's "?".
    #[props(default)]
    hint: Option<Signal<bool>>,
    /// Whether the search field sits over the themes. The sites and the web app keep it; a native
    /// app leaves it out.
    #[props(default = true)]
    search: bool,
    /// The sheet's title.
    #[props(default = "Themes".to_string())]
    title: String,
    /// Drawn in the header after the title, before the "?".
    #[props(default)]
    trailing: Option<Element>,
    /// Light and dark, in the header after the "?". `None` draws the kit's [`ModePair`]; a host
    /// with a mode control of its own passes it, and `rsx! {}` leaves the header without one.
    #[props(default)]
    modes: Option<Element>,
    /// What the kit's light and dark show as current when that should lag behind `theme`, as
    /// during a wipe. Defaults to `theme`.
    #[props(default)]
    shown: Option<Signal<ThemeConfig>>,
    /// What each row shows at its right, drawn inside the row's theme class. The swatch dots
    /// when `None`.
    #[props(default)]
    thumb: Option<Callback<ThemeConfig, Element>>,
    /// A row of the host's, before the first group.
    #[props(default)]
    leading: Option<Element>,
    /// After the rows, such as a Save dock.
    #[props(default)]
    children: Element,
) -> Element {
    use_effect(|| {
        document::eval(THEME_KEYS_JS);
    });
    crate::theme_cursor::use_theme_cursor(open);
    // The mode follows the live theme, so a mode flipped while the sheet is up shows in its dots
    // and stays through a pick.
    let dark = use_memo(move || theme.read().is_dark);
    let mut query = use_signal(String::new);

    // Each open starts with an empty search. The lit row is always the one `theme` names.
    use_effect(move || {
        if open() {
            query.set(String::new());
        }
    });

    let shown = shown.unwrap_or(theme);
    let modes = modes.unwrap_or_else(|| rsx! { ModePair { theme, shown, on_change: on_save } });
    let mode = (if dark() { "dark" } else { "light" }).to_string();
    let found = filter_theme_groups(&query());
    let top = top_theme(&found);
    let target = crate::theme_search::enter_target(&query(), top);
    // Enter in the search applies the highlighted match, as a click on its row does, and
    // closes; an empty search only closes; a search that matches nothing stays open.
    let apply_top = move |()| match enter_press(&query.peek(), top) {
        EnterPress::Apply(name) => {
            if theme.peek().name != name {
                let picked = ThemeConfig {
                    name: name.to_string(),
                    is_dark: *dark.peek(),
                };
                theme.set(picked.clone());
                on_save.call(picked);
            }
            open.set(false);
        }
        EnterPress::Close => open.set(false),
        EnterPress::Stay => {}
    };

    rsx! {
        BottomSheet {
            open,
            title,
            dim: SheetDim::Phone,
            hint,
            trailing,
            actions: modes,
            closable: true,
            on_dismiss: move |()| open.set(false),
            if search {
                ThemeSearch { query, on_enter: apply_top }
            }
            if found.is_empty() {
                NoThemeMatch {}
            }
            {leading}
            for group in found {
                h2 { class: "theme-group-label", "{group.label}" }
                for t in group.themes {
                    ThemeRow {
                        enter_target: target == Some(t),
                        theme: t.to_string(),
                        mode: mode.clone(),
                        live: theme,
                        dark,
                        on_pick: on_save,
                        thumb,
                    }
                }
            }
            {children}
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

    /// The open sheet as a host draws it by default, with a "?".
    fn open_sheet_html() -> String {
        render(|| {
            let open = use_signal(|| true);
            let theme = use_signal(ThemeConfig::default);
            let hint = use_signal(|| false);
            rsx! { ThemeSheet { open, theme, hint, on_save: |_| {} } }
        })
    }

    #[test]
    fn the_open_sheet_starts_with_its_search_field() {
        let html = open_sheet_html();
        let field = html.find(r#"theme-search""#);
        let first_group = html.find("theme-group-label");
        assert!(field.is_some(), "{html}");
        assert!(field < first_group, "above the themes: {html}");
        assert!(
            html.contains(r#"<div class="theme-search-bar"><label class="theme-search-row"><span class="theme-search-label">Search</span><div class="input-clear-wrap"><span class="search-field">"#),
            "in its sticky bar, its Search label on its left in the field's label, the kit's search field beside it: {html}"
        );
    }

    #[test]
    fn the_glass_sits_inside_the_field_at_its_start() {
        let html = open_sheet_html();
        let field = html.find(r#"<span class="search-field">"#);
        let glass = html.find(r#"<svg class="search-glass""#);
        let input = html.find(r#"<input class="search-input theme-search""#);
        assert!(
            field.is_some() && field < glass && glass < input,
            "the field's box holds the glass before its text: {html}"
        );
    }

    #[test]
    fn the_field_has_a_label_and_no_placeholder_repeating_it() {
        let html = open_sheet_html();
        assert!(
            html.contains(r#"<span class="theme-search-label">Search</span>"#),
            "{html}"
        );
        assert!(!html.contains("placeholder="), "{html}");
    }

    #[test]
    fn each_group_is_an_h2_holding_its_name() {
        let html = open_sheet_html();
        for group in crate::THEME_GROUPS {
            assert!(
                html.contains(&format!(
                    r#"<h2 class="theme-group-label">{}</h2>"#,
                    group.label.replace('&', "&#38;")
                )),
                "{} in {html}",
                group.label
            );
        }
        assert!(!html.contains("theme-group-name"), "{html}");
    }

    #[test]
    fn light_and_dark_sit_after_the_help_and_before_the_close() {
        let html = open_sheet_html();
        let help = html.find(r#"class="btn-action page-header-corner""#);
        let pair = html.find(r#"<div class="mode-pair""#);
        let close = html.find(r#"class="sheet-close""#);
        let content = html.find(r#"class="sheet-content""#);
        assert!(
            help.is_some() && help < pair && pair < close && close < content,
            "in the header, after the ? and before the x: {html}"
        );
        assert_eq!(html.matches(r#"aria-label="Light""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-label="Dark""#).count(), 1, "{html}");
    }

    #[test]
    fn a_host_s_own_modes_take_the_kit_s_place_after_the_help_or_none() {
        fn own() -> Element {
            let open = use_signal(|| true);
            let theme = use_signal(ThemeConfig::default);
            let hint = use_signal(|| false);
            rsx! {
                ThemeSheet {
                    open,
                    theme,
                    hint,
                    on_save: |_| {},
                    modes: rsx! { span { class: "modes" } },
                }
            }
        }
        fn none() -> Element {
            let open = use_signal(|| true);
            let theme = use_signal(ThemeConfig::default);
            rsx! { ThemeSheet { open, theme, on_save: |_| {}, modes: rsx! {} } }
        }
        let html = render(own);
        assert!(!html.contains("mode-pair"), "{html}");
        let help = html.find("page-header-corner");
        let modes = html.find(r#"<span class="modes">"#);
        assert!(help.is_some() && help < modes, "after the ?: {html}");
        let html = render(none);
        assert!(!html.contains("mode-pair"), "{html}");
        assert!(!html.contains(r#"aria-label="Light""#), "{html}");
    }

    #[test]
    fn a_host_fills_the_title_header_rows_and_foot() {
        fn app() -> Element {
            let open = use_signal(|| true);
            // A name no row has, as a held pick standing for the leading row.
            let theme = use_signal(|| ThemeConfig {
                name: String::new(),
                is_dark: true,
            });
            rsx! {
                ThemeSheet {
                    open,
                    theme,
                    on_save: |_| {},
                    search: false,
                    title: "App icon",
                    trailing: rsx! { span { class: "chip" } },
                    thumb: |t: ThemeConfig| rsx! { i { "{t.name}" } },
                    leading: rsx! { button { class: "pref-row", "Match theme" } },
                    span { class: "save" }
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains(r#"<span class="sheet-title">App icon</span><span class="chip">"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<div class="theme-thumb theme-nord-dark"><i>nord</i></div>"#),
            "{html}"
        );
        assert!(!html.contains("theme-swatches"), "{html}");
        let leading = html.find("Match theme");
        assert!(
            leading.is_some() && leading < html.find("theme-group-label"),
            "{html}"
        );
        assert!(
            html.find(r#"class="save""#) > html.rfind("theme-thumb"),
            "{html}"
        );
        assert!(!html.contains("pref-row selected"), "nothing lit: {html}");
    }

    #[test]
    fn the_lit_row_follows_the_theme_a_host_sets() {
        let mut dom = VirtualDom::new(|| {
            let open = use_signal(|| true);
            let theme = use_context_provider(|| {
                Signal::new(ThemeConfig {
                    name: "nord".to_owned(),
                    is_dark: true,
                })
            });
            rsx! { ThemeSheet { open, theme, on_save: |_| {}, search: false } }
        });
        dom.rebuild_in_place();
        let lit = |dom: &VirtualDom| dioxus_ssr::render(dom).matches("pref-row selected").count();
        assert_eq!(lit(&dom), 1);
        dom.in_scope(ScopeId::APP, || {
            consume_context::<Signal<ThemeConfig>>().write().name = String::new();
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(lit(&dom), 0, "a host's pick of no row lights none");
    }

    #[test]
    fn nothing_is_enter_s_target_with_an_empty_search() {
        let html = open_sheet_html();
        assert!(!html.contains("enter-target"), "{html}");
    }

    #[test]
    fn enter_finds_a_sheet_of_thumbnails_too() {
        assert!(
            THEME_KEYS_JS.contains("s.querySelector('.theme-swatches, .theme-thumb')"),
            "{THEME_KEYS_JS}"
        );
    }

    #[test]
    fn enter_in_the_search_is_the_fields_own() {
        assert!(
            THEME_KEYS_JS.contains("focus.closest('.theme-search')"),
            "{THEME_KEYS_JS}"
        );
    }
}
