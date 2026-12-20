//! A content row that is one link: a title on a line over a summary that wraps.

use dioxus::prelude::*;

/// Which heading a [`RowLink`]'s title is, so the row sits under the right parent heading.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RowLevel {
    /// Under the page's h1.
    H2,
    /// Under a section's h2.
    H3,
}

/// A row in a list of pages, such as a project or a guide, the whole row a link to `href`: its
/// `title` as a heading in the link ink, then its `summary` wrapping under it in the muted ink.
///
/// The row is flat with no underline, takes a fill under a mouse and the press step while held.
/// A host that routes its own links (a Dioxus `Link`) draws the same markup with the classes
/// instead: `row-link` on the link, `row-link-title` on the heading, `row-link-summary` on the
/// paragraph.
#[component]
pub fn RowLink(href: String, title: String, summary: String, level: RowLevel) -> Element {
    rsx! {
        a { class: "row-link", href,
            match level {
                RowLevel::H2 => rsx! {
                    h2 { class: "row-link-title", {title} }
                },
                RowLevel::H3 => rsx! {
                    h3 { class: "row-link-title", {title} }
                },
            }
            p { class: "row-link-summary", {summary} }
        }
    }
}
