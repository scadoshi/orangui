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
fn the_first_paint_script_has_the_face_and_the_class_before_anything_renders() {
    let js = font_first_paint_js("zwiper-web.font", "/assets/fonts/");
    assert!(
        js.contains("@font-face{font-family:'Iosevka Aile';font-style:normal;font-weight:400;font-display:block;src:url(/assets/fonts/iosevka-aile-400.woff2)"),
        "the face rule, unconditionally: {js}"
    );
    for weight in [500, 700] {
        assert!(
            js.contains(&format!("font-weight:{weight};font-display:block;src:url(/assets/fonts/iosevka-aile-{weight}.woff2)")),
            "a face rule at {weight}: {js}"
        );
    }
    assert!(
        js.contains(r#"if(localStorage.getItem("zwiper-web.font")==="\"IosevkaAile\""){d.documentElement.classList.add("font-aile")"#),
        "the class only for a stored Iosevka pick: {js}"
    );
    assert!(js.contains(r#"l.rel="preload";l.as="font""#), "{js}");
    assert!(
        !js.contains("</"),
        "nothing that ends an inline script: {js}"
    );
}

#[test]
fn a_web_host_serves_the_iosevka_files_and_their_license() {
    let names: Vec<&str> = orangui::WEB_FONT_FILES
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "iosevka-aile-400.woff2",
            "iosevka-aile-500.woff2",
            "iosevka-aile-700.woff2",
            "OFL-Iosevka.txt"
        ]
    );
    for (name, bytes) in orangui::WEB_FONT_FILES {
        assert!(!bytes.is_empty(), "{name}");
    }
}

#[test]
fn iosevka_aile_switches_the_kit_s_face_and_fixed_pieces_keep_the_monospace() {
    let aile = css_rule(orangui::APP_CSS, "\n.font-aile,\n.font-aile body {");
    assert!(
        aile.contains(r#"--font-ui: "Iosevka Aile", "JetBrains Mono", sans-serif;"#),
        "{aile}"
    );
    let fixed = css_rule(
        orangui::APP_CSS,
        "\n.font-aile :is(.font-fixed, pre, code, kbd, samp, .nav-logo, .heat-label) {",
    );
    assert!(
        fixed.contains(r#"--font-ui: "JetBrains Mono", monospace;"#),
        "{fixed}"
    );
    assert!(
        !orangui::COMPONENTS_CSS.contains(r#"font-family: "JetBrains Mono", monospace;"#),
        "every kit rule draws in var(--font-ui)"
    );
}

fn css_rule<'css>(css: &'css str, head: &str) -> &'css str {
    css.split_once(head)
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}
