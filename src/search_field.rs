//! The kit's search field: one compact box at the nav squares' height, the glass inside it at its
//! start edge and the kit's clear ([`ClearWrap`]) beside it while it holds text. Every search
//! (a nav search, a list's filter, the theme sheets') draws this one field; form fields keep
//! [`TextInput`](crate::TextInput)'s taller box. Styled by `assets/components.css`.

use dioxus::prelude::*;

use crate::ClearWrap;
use crate::icons::SearchGlass;

/// A search box bound to `query`, named `label` for screen readers. `class` adds to the input's
/// `search-input`, for a host's own hooks. The clear empties `query`, then calls `on_clear`, such
/// as to put focus back in the field; `onkeydown` sees every key pressed in it.
#[component]
pub fn SearchField(
    mut query: Signal<String>,
    label: String,
    #[props(default)] class: Option<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] on_clear: Option<EventHandler<()>>,
) -> Element {
    let class = match class {
        Some(extra) => format!("search-input {extra}"),
        None => "search-input".to_string(),
    };
    rsx! {
        ClearWrap {
            filled: !query().is_empty(),
            label: "Clear search".to_string(),
            on_clear: move |()| {
                query.set(String::new());
                if let Some(on_clear) = on_clear {
                    on_clear.call(());
                }
            },
            span { class: "search-field",
                SearchGlass {}
                input {
                    class,
                    id,
                    r#type: "text",
                    role: "searchbox",
                    enterkeyhint: "search",
                    placeholder,
                    "aria-label": "{label}",
                    autocomplete: "off",
                    spellcheck: "false",
                    value: "{query}",
                    oninput: move |e| query.set(e.value()),
                    onkeydown: move |e| {
                        if let Some(onkeydown) = onkeydown {
                            onkeydown.call(e);
                        }
                    },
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
    fn the_glass_sits_inside_the_box_before_the_text_and_the_clear_waits_beside_it() {
        fn app() -> Element {
            let query = use_signal(String::new);
            rsx! { SearchField { query, label: "Search decks" } }
        }
        let html = render(app);
        let field = html.find(r#"<span class="search-field">"#);
        let glass = html.find(r#"<svg class="search-glass""#);
        let input = html.find(r#"<input class="search-input""#);
        let clear = html.find(r#"class="input-clear-btn""#);
        assert!(
            field.is_some() && field < glass && glass < input && input < clear,
            "{html}"
        );
        assert!(html.contains(r#"aria-label="Search decks""#), "{html}");
        assert!(html.contains(r#"aria-label="Clear search""#), "{html}");
        assert!(!html.contains("placeholder="), "none unless asked: {html}");
        assert!(!html.contains("has-text"), "{html}");
    }

    #[test]
    fn a_query_shows_the_clear_and_a_host_class_joins_the_input_s() {
        fn app() -> Element {
            let query = use_signal(|| "gru".to_string());
            rsx! { SearchField { query, label: "Search themes", class: "theme-search" } }
        }
        let html = render(app);
        assert!(html.contains("input-clear-wrap has-text"), "{html}");
        assert!(
            html.contains(r#"<input class="search-input theme-search""#),
            "{html}"
        );
        assert!(html.contains(r#"value="gru""#), "{html}");
    }
}
