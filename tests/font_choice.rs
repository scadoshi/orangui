//! The app's Font option (house rules, Font): JetBrains Mono by default, Iosevka Aile when
//! picked, as two separate buttons named in their own faces; the pick applies before the first
//! paint on the web; block art and anything marked `.font-fixed` keep JetBrains Mono.

use dioxus::prelude::*;
use orangui::{Font, FontChoice, font_first_paint_js};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_row_is_two_buttons_the_pick_lit_each_in_its_own_face() {
    let html = render(|| rsx! { FontChoice { font: Font::IosevkaAile, on_pick: |_| {} } });
    assert_eq!(html.matches("<button").count(), 2, "{html}");
    assert!(html.contains(r#"class="font-choice""#), "{html}");
    let mono = html
        .find("JetBrains Mono</button>")
        .expect("a JetBrains Mono button");
    let aile = html
        .find("Iosevka Aile</button>")
        .expect("an Iosevka Aile button");
    assert!(mono < aile, "the default first: {html}");
    let lit = html.split("<button").nth(2).unwrap_or_default();
    assert!(lit.contains(r#"class="chip selected""#), "{lit}");
    assert!(lit.contains(r#"aria-pressed="true""#), "{lit}");
    assert!(lit.contains("font-family: &#34;Iosevka Aile&#34;"), "{lit}");
    let rest = html.split("<button").nth(1).unwrap_or_default();
    assert!(rest.contains(r#"class="chip""#), "{rest}");
    assert!(rest.contains(r#"aria-pressed="false""#), "{rest}");
}

#[test]
fn a_host_keeps_its_own_option_buttons() {
    let html = render(|| {
        rsx! { FontChoice { font: Font::JetBrainsMono, on_pick: |_| {}, class: "opt fill sq", lit: "on" } }
    });
    assert!(html.contains(r#"class="opt fill sq on""#), "{html}");
    assert!(html.contains(r#"class="opt fill sq""#), "{html}");
}

#[test]
fn the_first_paint_script_sets_the_face_from_the_stored_pick() {
    assert_eq!(
        font_first_paint_js("zwiper-web.font"),
        r#"try{if(localStorage.getItem("zwiper-web.font")==="\"IosevkaAile\"")document.documentElement.classList.add("font-aile")}catch(e){}"#
    );
}

#[test]
fn iosevka_aile_reaches_every_word_but_block_art_and_fixed_columns() {
    let rule = orangui::APP_CSS
        .split_once("\n.font-aile,\n")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(
        rule.starts_with(
            ".font-aile :not(.font-fixed, .font-fixed *, pre, pre *, .nav-logo, .nav-logo *) {"
        ),
        "{rule}"
    );
    assert!(
        rule.contains(r#"font-family: "Iosevka Aile", "JetBrains Mono", sans-serif;"#),
        "JetBrains Mono stands in for what the subset lacks: {rule}"
    );
    assert_eq!(Font::IosevkaAile.class(), "font-aile");
    let fixed = orangui::APP_CSS
        .split_once("\n.font-aile :is(.font-fixed, pre, .nav-logo) {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body);
    assert!(
        fixed.contains(r#"font-family: "JetBrains Mono", monospace;"#),
        "a fixed element names the monospace, not inheriting the face from its parent: {fixed:?}"
    );
}
