//! A toggle chip says it is pressed and each `?` can say which row it explains, while a chip or
//! a `?` that passes neither renders exactly the markup it did before either existed.

use dioxus::prelude::*;
use orangui::{Chip, InfoButton};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_chip_with_no_toggle_keeps_its_markup() {
    let html = render(|| {
        rsx! {
            Chip { selected: true, onclick: |_| {}, "On" }
            Chip { selected: false, onclick: |_| {}, "Off" }
            Chip { selected: true, disabled: true, onclick: |_| {}, "None" }
        }
    });
    assert_eq!(
        html,
        r#"<button type="button" class="chip selected">On</button><button type="button" class="chip">Off</button><button type="button" class="chip disabled" disabled=true>None</button>"#
    );
}

#[test]
fn a_toggle_chip_says_whether_it_is_pressed() {
    let html = render(|| {
        rsx! {
            Chip { selected: true, toggle: true, onclick: |_| {}, "On" }
            Chip { selected: false, toggle: true, onclick: |_| {}, "Off" }
        }
    });
    assert_eq!(
        html,
        r#"<button type="button" class="chip selected" aria-pressed="true">On</button><button type="button" class="chip" aria-pressed="false">Off</button>"#
    );
}

#[test]
fn an_info_button_with_no_label_keeps_its_markup() {
    let html = render(|| rsx! { InfoButton { onclick: |_| {} } });
    assert_eq!(
        html,
        r#"<button class="info-button" type="button" aria-label="What is this?">?</button>"#
    );
}

#[test]
fn an_info_button_names_the_row_it_explains() {
    let html = render(|| {
        rsx! { InfoButton { label: "About Theme", onclick: |_| {} } }
    });
    assert_eq!(
        html,
        r#"<button class="info-button" type="button" aria-label="About Theme">?</button>"#
    );
}
