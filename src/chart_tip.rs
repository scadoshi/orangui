//! The chip that names a chart's point, hung just above it. Styled by
//! `assets/components.css`.

use dioxus::prelude::*;

/// A chip at `left`% and `top`% of the nearest positioned ancestor (the
/// chart's plot wrapper, which the host makes `position: relative`), hanging
/// centered above the point. Where its text would run past either end of the
/// chart it stops at that end instead, so it never leaves the chart whatever
/// its length, and a label wider than the chart wraps. It fades in on arrival
/// and glides between points, and takes no pointer events, so it never steals
/// the hover from the point under it.
///
/// `class` is the chip's look, a `.tag` by default; pass a tone such as
/// `"tag tag-p1"` or `"stat-chip"`.
#[component]
pub fn ChartTip(
    text: String,
    left: f64,
    top: f64,
    #[props(default = "tag".to_string())] class: String,
) -> Element {
    rsx! {
        span { class: "chart-tip-room",
            span {
                class: "chart-tip {class}",
                style: "--tip-at: {left}; top: {top}%;",
                "{text}"
            }
        }
    }
}
