//! A row link is one link holding a title in the link ink over a summary that wraps: flat at
//! rest, a menu row's fill under a mouse, the gray's press step while held on any device. A
//! read-only chip stating a plain fact is flat gray in the text color, the tone zwipe's fact
//! chips already draw.

use dioxus::prelude::*;
use orangui::{RowLevel, RowLink};

const COMPONENTS: &str = include_str!("../assets/components.css");

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The declarations of the first rule whose selector list is exactly `selector`.
fn rule<'css>(css: &'css str, selector: &str) -> &'css str {
    let open = format!("\n{selector} {{");
    let body = css.split_once(open.as_str()).map_or("", |(_, rest)| rest);
    body.split_once('}').map_or("", |(rule, _)| rule)
}

#[test]
fn a_row_link_is_one_link_around_its_title_and_summary() {
    let html = render(|| {
        rsx! {
            RowLink {
                href: "/projects/cairn/",
                title: "Cairn",
                summary: "Counters for the days you keep.",
                level: RowLevel::H2,
            }
            RowLink {
                href: "/projects/zwipe/",
                title: "Zwipe",
                summary: "Swipe to build a deck.",
                level: RowLevel::H3,
            }
        }
    });
    assert_eq!(
        html,
        r#"<a class="row-link" href="/projects/cairn/"><h2 class="row-link-title">Cairn</h2><p class="row-link-summary">Counters for the days you keep.</p></a><a class="row-link" href="/projects/zwipe/"><h3 class="row-link-title">Zwipe</h3><p class="row-link-summary">Swipe to build a deck.</p></a>"#
    );
}

#[test]
fn the_title_takes_the_link_ink_and_nothing_is_underlined() {
    let link = rule(COMPONENTS, ".row-link,\n.row-link:visited");
    assert!(
        link.contains("color: var(--ink-accent-primary, var(--accent-primary));"),
        "row link ink: {link:?}"
    );
    assert!(link.contains("text-decoration: none;"), "{link:?}");
    let title = rule(COMPONENTS, ".row-link-title");
    assert!(
        title.contains("color: var(--ink-accent-primary, var(--accent-primary));"),
        "title ink: {title:?}"
    );
    let summary = rule(COMPONENTS, ".row-link-summary");
    assert!(
        summary.contains("color: var(--ink-text-muted, var(--text-muted));"),
        "summary ink: {summary:?}"
    );
}

#[test]
fn the_row_rounds_and_pads_on_the_kit_s_tokens() {
    let soft = rule(COMPONENTS, ":where(.row-link)");
    assert!(soft.contains("padding: var(--space-3);"), "{soft:?}");
    assert!(
        soft.contains("border-radius: var(--panel-radius);"),
        "{soft:?}"
    );
}

#[test]
fn hover_takes_a_menu_row_s_fill_and_the_press_comes_after_it_outside_the_gate() {
    let fill = "background-color: color-mix(in srgb, var(--text-primary) 12%, transparent);";
    let menu = "background: color-mix(in srgb, var(--text-primary) 12%, transparent);";
    assert!(COMPONENTS.contains(menu), "the menu row's hover fill moved");
    let gate = COMPONENTS
        .split("@media (hover: hover) {\n    .row-link:hover {")
        .nth(1)
        .and_then(|rest| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(gate.contains(fill), "row link hover: {gate:?}");
    let hover = COMPONENTS.find(".row-link:hover {").unwrap_or(usize::MAX);
    let press = COMPONENTS.find("\n.row-link:active {").unwrap_or(0);
    assert!(hover < press, "the press follows the hover");
    assert!(
        rule(COMPONENTS, ".row-link:active").contains(
            "background-color: color-mix(in srgb, var(--text-primary) var(--gray-press), \
             transparent);"
        ),
        "row link press"
    );
}

#[test]
fn a_fact_chip_is_flat_gray_in_the_text_color() {
    let fact = rule(COMPONENTS, ".tag-fact,\n.stat-chip-fact");
    assert!(fact.contains("--tone: var(--text-primary);"), "{fact:?}");
    assert!(
        fact.contains("--tone-ink: var(--text-primary);"),
        "{fact:?}"
    );
    let base = rule(COMPONENTS, ".tag,\n.stat-chip");
    assert!(
        base.contains(
            "background-color: color-mix(in srgb, var(--tone) 12%, var(--tone-base, transparent));"
        ),
        "the tone tints at 12%: {base:?}"
    );
}
