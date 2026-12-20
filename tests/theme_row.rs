//! A host's own theme sheet row draws as the sheet's theme rows do: a `pref-row` button with the
//! name on the left and the host's look at the right, lit by the same classes.

use dioxus::prelude::*;
use orangui::ThemeRow;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_row_with_no_theme_is_a_plain_pref_row() {
    let html = render(|| {
        rsx! {
            ThemeRow {
                label: "Match theme",
                selected: true,
                on_click: |_| {},
                thumb: rsx! { div { class: "theme-thumb theme-nord-dark", i { "icon" } } },
            }
            ThemeRow {
                label: "Match theme",
                selected: false,
                on_click: |_| {},
                thumb: rsx! { div { class: "theme-thumb theme-nord-dark" } },
            }
        }
    });
    assert_eq!(
        html,
        r#"<button type="button" class="pref-row selected"><div class="pref-row-inner"><span>Match theme</span><div class="theme-thumb theme-nord-dark"><i>icon</i></div></div></button><button type="button" class="pref-row"><div class="pref-row-inner"><span>Match theme</span><div class="theme-thumb theme-nord-dark"></div></div></button>"#
    );
}

#[test]
fn a_row_for_a_theme_carries_it_for_the_marker() {
    let html = render(|| {
        rsx! {
            ThemeRow {
                label: "Nord",
                selected: true,
                enter_target: true,
                theme: Some("nord".to_owned()),
                on_click: |_| {},
                thumb: rsx! { div { class: "theme-swatches theme-nord-dark" } },
            }
        }
    });
    assert_eq!(
        html,
        r#"<button type="button" data-theme="nord" class="pref-row selected enter-target"><div class="pref-row-inner"><span class="pref-row-name">Nord</span><div class="theme-swatches theme-nord-dark"></div></div></button>"#
    );
}
