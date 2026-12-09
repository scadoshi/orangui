//! The gallery's host pieces: the section frame, a specimen with its caption,
//! and the page's query string.

use dioxus::prelude::*;

/// The six sections, in page order: the anchor and the title.
pub(crate) const SECTIONS: [(&str, &str); 6] = [
    ("header-nav", "Header and nav, footer"),
    ("buttons-chips", "Buttons and chips"),
    ("inputs-popouts", "Inputs and popouts"),
    ("drawers-dialogs", "Drawers and dialogs"),
    ("lists", "Lists"),
    (
        "settings-toasts",
        "Settings rows, toasts, hints, theme picker, Font option",
    ),
];

/// The page's query string without its `?`, empty off the browser.
#[cfg(target_arch = "wasm32")]
fn raw_query() -> String {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default()
        .trim_start_matches('?')
        .to_owned()
}

/// The page's query string without its `?`, empty off the browser.
#[cfg(not(target_arch = "wasm32"))]
fn raw_query() -> String {
    String::new()
}

/// The value of `key` in the page's query string.
pub(crate) fn query(key: &str) -> Option<String> {
    raw_query()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_owned())
}

/// One section: an anchored heading, a line saying what it holds, then its specimens.
#[component]
pub(crate) fn Section(
    id: &'static str,
    title: &'static str,
    lede: &'static str,
    children: Element,
) -> Element {
    rsx! {
        section { class: "gallery-section", id,
            h2 { "{title}" }
            p { class: "gallery-lede", "{lede}" }
            div { class: "specimens", {children} }
        }
    }
}

/// One state of one element with its plain caption. `bare` drops the stage's padding for a
/// specimen that fills its stage, such as a frame.
#[component]
pub(crate) fn Specimen(
    caption: &'static str,
    #[props(default)] bare: bool,
    children: Element,
) -> Element {
    rsx! {
        figure { class: "specimen", style: "margin:0",
            div { class: if bare { "specimen-stage is-bare" } else { "specimen-stage" }, {children} }
            figcaption { class: "specimen-caption", "{caption}" }
        }
    }
}

/// A specimen shown in a page of its own at a fixed width, so the bar folds or not whatever the
/// window is: `frame` names the nav case, and the theme and mode ride along.
#[component]
pub(crate) fn FrameSpecimen(
    caption: &'static str,
    frame: &'static str,
    width: u32,
    height: u32,
    theme: String,
    mode: String,
) -> Element {
    rsx! {
        Specimen { caption, bare: true,
            iframe {
                title: caption,
                src: "?frame={frame}&theme={theme}&mode={mode}",
                width: "{width}",
                height: "{height}",
            }
        }
    }
}
