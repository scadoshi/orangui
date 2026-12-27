//! The card viewer's markup, and what its script and sheet have to agree on. The motion itself
//! needs a browser.

use dioxus::prelude::*;
use orangui::{CARD_VIEWER_CSS, CardSource, CardViewer};

const JS: &str = include_str!("../assets/card-viewer.js");

/// A viewer drawn with these optional parts, as HTML.
fn html(back: Option<&'static str>, foil: bool) -> String {
    #[component]
    fn Page(back: Option<&'static str>, foil: bool) -> Element {
        rsx! {
            CardViewer {
                source: CardSource::new("#card"),
                front: "/front.jpg",
                name: "Satya",
                back: back.map(str::to_owned),
                foil,
                on_close: |()| {},
            }
        }
    }
    let mut dom = VirtualDom::new_with_props(Page, PageProps { back, foil });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The declarations of the sheet's first rule for exactly `selector`.
fn rule(selector: &str) -> &'static str {
    let body = CARD_VIEWER_CSS
        .split_once(&format!("\n{selector} {{"))
        .and_then(|(_, rest)| rest.split_once('}'));
    assert!(body.is_some(), "no rule for {selector}");
    body.unwrap_or_default().0
}

#[test]
fn it_is_a_named_dialog_showing_the_picture() {
    let html = html(None, false);
    assert!(html.contains(r#"role="dialog""#), "{html}");
    assert!(html.contains(r#"aria-label="Satya""#), "{html}");
    assert!(
        html.contains(r#"<img src="/front.jpg" alt="Satya"/>"#),
        "{html}"
    );
}

#[test]
fn only_a_foil_shines() {
    assert!(!html(None, false).contains("card-viewer-shine"));
    assert!(html(None, true).contains("card-viewer-shine"));
}

#[test]
fn a_card_with_no_back_picture_gets_the_plain_back() {
    assert!(html(None, false).contains("card-viewer-back-plain"));
    let pictured = html(Some("/back.jpg"), false);
    assert!(!pictured.contains("card-viewer-back-plain"), "{pictured}");
    assert!(pictured.contains(r#"src="/back.jpg""#), "{pictured}");
}

/// The script marks a card turned away and the sheet hides the face that isn't toward the viewer,
/// so no engine has to work out a face's depth to do it.
#[test]
fn a_turned_card_shows_its_back_alone() {
    assert!(JS.contains(r#"toggleAttribute("data-turned", turnedAway(v))"#));
    let hides = rule(
        ".card-viewer-card:not([data-turned]) > .card-viewer-back,\n.card-viewer-card[data-turned] > .card-viewer-front",
    );
    assert_eq!(hides.trim(), "visibility: hidden;");
    let eye = JS
        .split_once("EYE = ")
        .and_then(|(_, rest)| rest.split_once(';'))
        .map(|(px, _)| px);
    assert_eq!(eye, Some("1400"));
    assert!(
        rule(".card-viewer-place").contains("perspective: 1400px;"),
        "the script and the sheet agree on where the eye is"
    );
}

#[test]
fn the_script_finds_every_part_it_moves() {
    let html = html(None, true);
    for part in ["stage", "place", "card", "shadow-up", "shadow-low", "shine"] {
        assert!(JS.contains(&format!("part(\"{part}\")")), "script: {part}");
        assert!(
            html.contains(&format!("card-viewer-{part}")),
            "markup: {part}"
        );
    }
}

#[test]
fn the_sheet_reads_every_value_the_script_writes() {
    for name in [
        "--viewer-x",
        "--viewer-y",
        "--viewer-rx",
        "--viewer-ry",
        "--viewer-shine",
    ] {
        assert!(JS.contains(&format!("set(\"{name}\"")), "script: {name}");
        assert!(
            CARD_VIEWER_CSS.contains(&format!("var({name}, ")),
            "sheet: {name}"
        );
    }
}

#[test]
fn the_dim_leaves_in_step_with_the_card() {
    for (constant, selector) in [
        (
            "GROW_MS = 400",
            ".card-viewer[data-leaving] .card-viewer-dim",
        ),
        (
            "FLY_MS = 420",
            ".card-viewer[data-leaving=\"flying\"] .card-viewer-dim",
        ),
    ] {
        assert!(JS.contains(constant), "{constant}");
        let ms = constant.rsplit(' ').next().unwrap_or_default();
        assert!(rule(selector).contains(&format!("{ms}ms")), "{selector}");
    }
}

#[test]
fn a_waiting_viewer_leaves_the_page_in_use() {
    assert!(rule(".card-viewer").contains("visibility: hidden;"));
    assert!(rule(".card-viewer[data-open]").contains("visibility: visible;"));
    assert!(rule(".card-viewer[data-leaving]").contains("pointer-events: none;"));
}

#[test]
fn an_emptied_source_keeps_its_room() {
    assert!(JS.contains("dataset.cardAway"));
    let body = rule("[data-card-away]");
    assert!(
        body.contains("visibility: hidden;") && !body.contains("display"),
        "{body}"
    );
}

#[test]
fn reduced_motion_only_fades() {
    let (_, reduced) = CARD_VIEWER_CSS
        .split_once("@media (prefers-reduced-motion: reduce)")
        .unwrap_or_default();
    assert!(reduced.contains("transition: none;"), "{reduced}");
    assert!(reduced.contains("transition: opacity 200ms"), "{reduced}");
    assert!(JS.contains("FADE_MS = 200"));
}

#[test]
fn the_phone_drag_starts_where_the_sheet_sizes_the_card_for_a_phone() {
    let phone = "(max-width: 599px)";
    assert!(JS.contains(&format!("PHONE = \"{phone}\"")));
    let sized = CARD_VIEWER_CSS
        .split_once(&format!("@media {phone} {{"))
        .and_then(|(_, rest)| rest.split_once("\n}"));
    assert!(sized.is_some_and(|(body, _)| body.contains("--viewer-width:")));
}
