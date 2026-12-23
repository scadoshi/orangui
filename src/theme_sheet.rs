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
    BottomSheet, SheetDim, ThemeConfig, display_theme_name, filter_theme_groups, top_theme,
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
            .filter((s) => s.querySelector('.theme-swatches, .theme-thumb')).pop();
        if (!sheet) return;
        const focus = document.activeElement;
        if (focus && focus.closest('.theme-search')) return;
        const onControl = focus && (focus.tagName === 'BUTTON' || focus.tagName === 'A');
        if (e.key === 'Enter' && !(onControl && sheet.contains(focus))) {
            const close = sheet.querySelector(':scope > .sheet-header .sheet-close');
            e.preventDefault();
            if (close) close.click();
        }
    }, true);
}
"#;

/// Places the theme sheet's marker, the one fill that stands for the theme in use, over its row,
/// installed once per page and run after every render that can move the row: a pick, a search, a
/// mode press, an open. The marker glides when the pick changes and jumps when the list moves
/// under it or a theme wipe is sweeping the change in. Each name keeps its `--name-y`, so the band of the on-accent ink rides with the
/// marker's `--marker-y` frame by frame and every name reads at every frame. A list with no row
/// lit drops `data-marker`, and the lit row, if any, falls back to its own fill.
const THEME_MARKER_JS: &str = r"
if (!window.__oranguiThemeMarker) {
    const topIn = (el, list) => {
        let y = 0;
        while (el && el !== list) { y += el.offsetTop; el = el.offsetParent; }
        return y;
    };
    const measure = (list, row) => {
        list.style.setProperty('--marker-y', topIn(row, list) + 'px');
        list.style.setProperty('--marker-h', row.offsetHeight + 'px');
        for (const n of list.querySelectorAll('.pref-row-name')) {
            n.style.setProperty('--name-y', topIn(n, list) + 'px');
        }
        list.dataset.marker = row.dataset.theme;
    };
    const lit = (list) => {
        const row = list.querySelector('.pref-row.selected[data-theme]');
        return row && row.offsetHeight > 0 ? row : null;
    };
    const place = (list, glide) => {
        const token = (list.__oranguiMarker || 0) + 1;
        list.__oranguiMarker = token;
        const row = lit(list);
        if (!row) {
            delete list.dataset.marker;
            return;
        }
        const was = list.dataset.marker;
        if (glide && was && was !== row.dataset.theme
            && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
            const go = () => {
                const now = list.__oranguiMarker === token && lit(list);
                if (now) measure(list, now);
            };
            // Under a theme wipe the marker jumps to its row at once, so the sweep's new
            // snapshot holds it there and it changes with the rest of the sheet; with no wipe,
            // it glides from a frame on.
            if (!('wiping' in document.documentElement.dataset)) {
                requestAnimationFrame(() => requestAnimationFrame(go));
                return;
            }
        }
        list.style.transition = 'none';
        measure(list, row);
        void list.offsetHeight;
        list.style.transition = '';
    };
    const watched = new WeakSet();
    const sizes = new ResizeObserver((entries) => {
        for (const e of entries) place(e.target, false);
    });
    window.__oranguiThemeMarker = () => {
        for (const list of document.querySelectorAll('.theme-rows')) {
            if (!watched.has(list)) {
                watched.add(list);
                sizes.observe(list);
            }
            place(list, true);
        }
    };
}
window.__oranguiThemeMarker();
";

/// One row of a theme sheet: a name on the left and the host's look for it at the right, drawn
/// as a `pref-row` button, so a host's own rows (an App icon sheet's Match theme, say) look and
/// light like the theme rows [`ThemeSheet`] draws.
///
/// A row with a `theme` carries it as `data-theme`, which the sheet's marker finds when the row is
/// lit, and its name rides the marker's band of on-accent ink. A row with none stands for no theme:
/// the marker never lands on it, so a lit one shows its own fill, and its name is a plain span.
#[component]
pub fn ThemeRow(
    /// The name the row shows.
    label: String,
    /// Whether the row is the pick.
    selected: bool,
    /// Called on a tap. What a pick means stays the host's.
    on_click: EventHandler<MouseEvent>,
    /// What the row shows at its right, such as a `theme-thumb` in the theme's class.
    thumb: Element,
    /// The theme slug the row stands for, if any.
    #[props(default)]
    theme: Option<String>,
    /// Whether Enter in the search applies this row, which it shows as the cursor does.
    #[props(default)]
    enter_target: bool,
) -> Element {
    let name_class = theme.is_some().then_some("pref-row-name");
    rsx! {
        button {
            r#type: "button",
            "data-theme": theme,
            class: match (selected, enter_target) {
                (true, true) => "pref-row selected enter-target",
                (true, false) => "pref-row selected",
                (false, true) => "pref-row enter-target",
                (false, false) => "pref-row",
            },
            onclick: move |e| on_click.call(e),
            div { class: "pref-row-inner",
                span { class: name_class, "{label}" }
                {thumb}
            }
        }
    }
}

/// One of [`ThemeSheet`]'s theme rows: the theme's name and the host's thumbnail or the swatch
/// dots, inside the theme's own class, so colors stay defined only in themes.css.
#[component]
fn SheetRow(
    /// Whether Enter in the search applies this theme, which the row shows as the cursor does.
    enter_target: bool,
    theme: String,
    mut live: Signal<ThemeConfig>,
    /// The theme the page shows, which a wipe moves inside its sweep: the row lights and draws
    /// its dots by it, so the sheet changes with the page.
    shown: ReadSignal<ThemeConfig>,
    dark: Memo<bool>,
    on_pick: EventHandler<ThemeConfig>,
    thumb: Option<Callback<ThemeConfig, Element>>,
) -> Element {
    let is_selected = shown.read().name == theme;
    // A theme with no light mode shows, and is picked in, its dark one.
    let tile = ThemeConfig {
        name: theme.clone(),
        is_dark: dark(),
    }
    .in_supported_mode();
    let palette = tile.css_class();
    let click_theme = theme.clone();
    let look = if let Some(thumb) = thumb {
        rsx! {
            div { class: "theme-thumb {palette}", {thumb.call(tile)} }
        }
    } else {
        rsx! {
            div { class: "theme-swatches {palette}",
                for n in 1..=6 {
                    span { class: "theme-dot", style: "background:var(--palette-{n})" }
                }
            }
        }
    };
    rsx! {
        ThemeRow {
            label: display_theme_name(&theme),
            selected: is_selected,
            enter_target,
            theme: Some(theme.clone()),
            on_click: move |_| {
                if live.peek().name == click_theme {
                    return;
                }
                let picked = ThemeConfig {
                    name: click_theme.clone(),
                    is_dark: live.peek().is_dark,
                }
                .in_supported_mode();
                live.set(picked.clone());
                on_pick.call(picked);
            },
            thumb: look,
        }
    }
}

/// Puts an opening theme sheet's list at its top, or, where the top would leave the lit row out
/// of view, centers that row, so a reopened sheet never shows wherever the last one was left.
/// Waits a frame for the sheet to be shown.
const OPEN_SCROLL_JS: &str = r"
requestAnimationFrame(() => {
    for (const box of document.querySelectorAll('.bottom-sheet.show > .sheet-content')) {
        if (!box.querySelector('.theme-rows')) continue;
        box.scrollTop = 0;
        const row = box.querySelector('.theme-rows .pref-row.selected');
        if (!row) continue;
        const r = row.getBoundingClientRect();
        const b = box.getBoundingClientRect();
        if (r.bottom > b.bottom) box.scrollTop += r.top - b.top - (b.height - r.height) / 2;
    }
});
";

/// Bottom sheet for picking a theme. A tap draws the app in the pick by
/// setting `theme`, the app's live theme, and hands it to `on_save` at
/// once; the sheet stays open to keep browsing, and the ×, a drag down and
/// the backdrop only close it. Undoing a pick is a tap on the row before.
/// A pick keeps the mode in use, except that a theme with no light mode is
/// picked in dark, which leaves the app in dark mode.
///
/// On a keyboard the theme cursor walks the rows, Enter picks, and Enter with no row in focus closes (see the module
/// docs). With `search` off the sheet is the rows alone. Registers with the [`OverlayBackStack`](crate::OverlayBackStack)
/// through [`BottomSheet`].
///
/// A host that picks something other than the app's theme (an app icon, say) hands its own
/// signal as `theme`, its rows' look as `thumb`, a row of its own as `leading` (a [`ThemeRow`]
/// keeps it in the theme rows' look), and its Save as `children`. A `theme` whose name is no row's lights none, for a leading row that stands for no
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
    /// Drawn in the header after the title, such as light and dark.
    #[props(default)]
    trailing: Option<Element>,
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
    /// The theme the page shows, where a wipe moves it inside its sweep after `theme` changes:
    /// the lit row, the marker and the dots' mode follow it, so the sheet switches with the
    /// page. `theme` itself when left out.
    #[props(default)]
    shown: Option<ReadSignal<ThemeConfig>>,
) -> Element {
    let shown: ReadSignal<ThemeConfig> = shown.unwrap_or_else(|| theme.into());
    use_effect(|| {
        document::eval(THEME_KEYS_JS);
    });
    crate::theme_cursor::use_theme_cursor(open);
    // The dots' mode follows the shown theme, so a mode flipped while the sheet is up turns them
    // with the sweep, and stays through a pick.
    let dark = use_memo(move || shown.read().is_dark);
    let mut query = use_signal(String::new);

    // Each open starts with an empty search, at the top of the list, or with the lit row
    // centered when the top would leave it out of view. The lit row is always the one `theme`
    // names.
    use_effect(move || {
        if open() {
            query.set(String::new());
            document::eval(OPEN_SCROLL_JS);
        }
    });

    // The marker follows the lit row wherever a render moves it.
    use_effect(move || {
        let _pick = shown.read();
        let _search = query.read();
        let _mode = dark();
        let _open = open();
        document::eval(THEME_MARKER_JS);
    });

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
                    is_dark: theme.peek().is_dark,
                }
                .in_supported_mode();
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
            closable: true,
            on_dismiss: move |()| open.set(false),
            if search {
                ThemeSearch { query, on_enter: apply_top }
            }
            if found.is_empty() {
                NoThemeMatch {}
            }
            div { class: "theme-rows",
                div { class: "theme-marker", "aria-hidden": "true" }
                {leading}
                for group in found {
                    div { class: "theme-group-label",
                        span { class: "theme-group-name", "{group.label}" }
                    }
                    for t in group.themes {
                        SheetRow {
                            enter_target: target == Some(t),
                            theme: t.to_string(),
                            live: theme,
                            shown,
                            dark,
                            on_pick: on_save,
                            thumb,
                        }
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

    #[test]
    fn the_open_sheet_starts_with_its_search_field() {
        fn app() -> Element {
            let open = use_signal(|| true);
            let theme = use_signal(ThemeConfig::default);
            rsx! { ThemeSheet { open, theme, on_save: |_| {} } }
        }
        let html = render(app);
        let field = html.find(r#"class="theme-search""#);
        let first_group = html.find("theme-group-label");
        assert!(field.is_some(), "{html}");
        assert!(field < first_group, "above the themes: {html}");
        assert!(
            html.contains(r#"type="text""#) && html.contains(r#"role="searchbox""#),
            "a text field, so no browser draws its own clear: {html}"
        );
        assert!(!html.contains(r#"type="search""#), "{html}");
        assert!(
            html.contains(r#"<div class="theme-search-bar"><label class="theme-search-row"><span class="theme-search-label">Search</span><div class="input-clear-wrap"><input class="theme-search""#),
            "in its sticky bar, its Search chip on its left in the field's label, with the kit's clear: {html}"
        );
        assert!(
            html.contains(r#"class="input-clear-btn""#) && !html.contains("has-text"),
            "the clear waits, hidden, for text: {html}"
        );
        assert!(!html.contains("placeholder="), "no placeholder: {html}");
        assert!(html.contains(r#"aria-label="Search themes""#), "{html}");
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
                    trailing: rsx! { span { class: "modes" } },
                    thumb: |t: ThemeConfig| rsx! { i { "{t.name}" } },
                    leading: rsx! { button { class: "pref-row", "Match theme" } },
                    span { class: "save" }
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains(r#"<span class="sheet-title">App icon</span><span class="modes">"#),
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
    fn in_light_mode_a_dark_only_theme_s_row_shows_its_dark_palette() {
        fn app() -> Element {
            let open = use_signal(|| true);
            let theme = use_signal(|| ThemeConfig {
                name: "gruvbox".to_string(),
                is_dark: false,
            });
            rsx! { ThemeSheet { open, theme, on_save: |_| {} } }
        }
        let html = render(app);
        assert!(
            html.contains(r#"class="theme-swatches theme-github-light""#),
            "{html}"
        );
        for slug in crate::DARK_ONLY_THEMES {
            assert!(
                html.contains(&format!(r#"class="theme-swatches theme-{slug}-dark""#)),
                "{slug}: {html}"
            );
            assert!(!html.contains(&format!("theme-{slug}-light")), "{slug}");
        }
    }

    #[test]
    fn nothing_is_enter_s_target_with_an_empty_search() {
        fn app() -> Element {
            let open = use_signal(|| true);
            let theme = use_signal(ThemeConfig::default);
            rsx! { ThemeSheet { open, theme, on_save: |_| {} } }
        }
        let html = render(app);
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

    #[test]
    fn enter_acts_on_the_last_shown_sheet_that_holds_themes_and_its_own_close() {
        assert!(
            THEME_KEYS_JS
                .contains(".filter((s) => s.querySelector('.theme-swatches, .theme-thumb')).pop()")
                && THEME_KEYS_JS.contains("':scope > .sheet-header .sheet-close'"),
            "{THEME_KEYS_JS}"
        );
    }
}
