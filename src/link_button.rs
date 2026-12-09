//! A link drawn as a button: for a link that leaves the site or app.

use dioxus::prelude::*;

use crate::icons::ExternalArrow;

/// A link to `href` that leaves the site or app, drawn as a filled neutral squircle: its words,
/// then the [`ExternalArrow`]. For a page's main outward links, such as a project's site or a way
/// to contribute, where a plain text link would get lost.
#[component]
pub fn LinkButton(href: String, children: Element) -> Element {
    rsx! {
        a { class: "link-btn", href, {children} ExternalArrow {} }
    }
}
