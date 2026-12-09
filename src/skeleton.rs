//! Skeletons: the shapes a screen shows in place of what is still loading, never a spinner.
//!
//! A skeleton copies the real layout as plain shapes, the same size and in the same place, and
//! shows none of the content that hasn't loaded. Three pieces cover it: [`SkeletonBar`], a block
//! the host sizes to the element it stands for (an image, a row, a chart); [`GhostText`], a line
//! of text's ghost that sits inside the element that holds the text, so the line keeps its height;
//! and the `ghost-box` class, put on a real control (a chip, a button) drawn with its real label,
//! which the class hides, so the ghost has the control's exact box and nothing inside it. All
//! three pulse softly, and hold still under reduced motion. [`Skeleton`] wraps them as one region
//! that tells a screen reader it is loading. Styled by `assets/components.css`.

use dioxus::prelude::*;

/// A loading region: its shapes hidden from screen readers, which hear `label` instead.
#[component]
pub fn Skeleton(
    /// What is loading, as a screen reader hears it, such as "Loading decks".
    label: String,
    /// Extra classes, for the host's layout of the shapes.
    #[props(default)]
    class: String,
    /// The shapes.
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "skeleton {class}",
            role: "status",
            aria_busy: "true",
            aria_label: "{label}",
            div { aria_hidden: "true", {children} }
        }
    }
}

/// A block standing in for one element. Its size and corner are the element's: give them in
/// `class` from the host's own rules, so the block and the real element can't drift apart.
#[component]
pub fn SkeletonBar(#[props(default)] class: String) -> Element {
    rsx! {
        span { class: "skeleton-bar {class}" }
    }
}

/// A line of text's ghost, `chars` characters wide, placed where the text goes inside the element
/// that holds it.
#[component]
pub fn GhostText(chars: u16) -> Element {
    rsx! {
        span { class: "skeleton-bar ghost-text", style: "width: {chars}ch" }
    }
}
