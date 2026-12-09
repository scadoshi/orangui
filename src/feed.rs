//! The feed: a page laid out as one narrow column on the page color, its sections set off by a
//! rule the width of the window.

use dioxus::prelude::*;

use crate::link_button::LinkButton;

/// The column a feed page sits in: 46rem wide, centered, at 14px type. Put [`FeedSection`]s
/// inside it; the first needs no rule above it, and each one after draws its own.
#[component]
pub fn Feed(children: Element) -> Element {
    rsx! {
        div { class: "feed", {children} }
    }
}

/// One section of a [`Feed`]: an optional small `eyebrow` label, an optional `title` as an h2,
/// then `children`. Every section after the first has a one-pixel rule at its top edge that runs
/// out to both sides of the window.
#[component]
pub fn FeedSection(
    #[props(default)] eyebrow: Option<String>,
    #[props(default)] title: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        section { class: "feed-section",
            if let Some(eyebrow) = eyebrow {
                p { class: "feed-eyebrow", "{eyebrow}" }
            }
            if let Some(title) = title {
                h2 { "{title}" }
            }
            {children}
        }
    }
}

/// One way to reach or support the host, as a [`FeedSection`]: how it recurs (`eyebrow`), an
/// optional `title`, a line on it (`summary`), then a [`LinkButton`] to `href` reading `action`.
#[component]
pub fn FeedChannel(
    #[props(default)] eyebrow: Option<String>,
    #[props(default)] title: Option<String>,
    summary: String,
    href: String,
    action: String,
) -> Element {
    rsx! {
        FeedSection { eyebrow, title,
            p { "{summary}" }
            LinkButton { href, "{action}" }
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
    fn a_section_reads_eyebrow_then_title_then_its_body() {
        let html = render(|| {
            rsx! {
                FeedSection { eyebrow: "One-time", title: "Stripe", p { "Body" } }
            }
        });
        let eyebrow = html.find("feed-eyebrow").expect("an eyebrow");
        let title = html.find("<h2>").expect("a title");
        let body = html.find("<p>Body</p>").expect("a body");
        assert!(eyebrow < title && title < body, "{html}");
    }

    #[test]
    fn a_section_leaves_out_the_eyebrow_and_title_it_was_not_given() {
        let html = render(|| rsx! { FeedSection { p { "Body" } } });
        assert!(
            !html.contains("feed-eyebrow") && !html.contains("<h2>"),
            "{html}"
        );
    }

    #[test]
    fn a_channel_ends_in_a_button_to_its_link() {
        let html = render(|| {
            rsx! {
                FeedChannel {
                    eyebrow: "Monthly",
                    summary: "A line.",
                    href: "https://example.com/give",
                    action: "Sponsors",
                }
            }
        });
        assert!(
            html.contains(r#"class="link-btn" href="https://example.com/give""#),
            "{html}"
        );
        assert!(html.find("A line.") < html.find("link-btn"), "{html}");
    }

    #[test]
    fn the_feed_wraps_what_it_is_given() {
        let html = render(|| rsx! { Feed { FeedSection { title: "A" } } });
        assert!(
            html.starts_with(r#"<div class="feed"><section class="feed-section">"#),
            "{html}"
        );
    }
}
