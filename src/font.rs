//! The app's typeface: JetBrains Mono, the default, or Iosevka Aile, picked in Settings (house
//! rules, Font). The kit draws its words in `var(--font-ui)`, and `.font-aile` switches it to
//! Iosevka Aile; block art, code, the heatmap's labels and anything a host marks `.font-fixed`
//! (a chart's ticks, figures in columns) keep JetBrains Mono. The sites stay JetBrains Mono and
//! use none of this.
//!
//! A native app mounts [`FontFaces`], whose files load from the app bundle, and puts
//! [`Font::class`] on its themed element from its own settings. A web app serves
//! [`WEB_FONT_FILES`] at a path of its own and inlines [`font_first_paint_js`] in its page head,
//! so the face rule and the class are both in place before the first paint and the picked face
//! is already downloading; [`use_persisted_font`] keeps the pick in the browser and the class in
//! step with it. [`FontChoice`] is the Settings row: the two faces as separate buttons, each named
//! in its own face.

use std::fmt::Write;

use dioxus::prelude::*;
use orangui_core::font::Font;

use crate::js_str::js_str;

/// JetBrains Mono, regular.
const JBM_400: Asset = asset!("/assets/fonts/jetbrains-mono-400.woff2");
/// JetBrains Mono, medium, the nav links' weight.
const JBM_500: Asset = asset!("/assets/fonts/jetbrains-mono-500.woff2");
/// JetBrains Mono, bold.
const JBM_700: Asset = asset!("/assets/fonts/jetbrains-mono-700.woff2");
/// Iosevka Aile, regular, subset to JetBrains Mono's characters (`scripts/subset_font.py`).
const AILE_400: Asset = asset!("/assets/fonts/iosevka-aile-400.woff2");
/// Iosevka Aile, medium, the nav links' weight, subset the same way.
const AILE_500: Asset = asset!("/assets/fonts/iosevka-aile-500.woff2");
/// Iosevka Aile, bold, subset the same way.
const AILE_700: Asset = asset!("/assets/fonts/iosevka-aile-700.woff2");
/// JetBrains Mono's SIL Open Font License, shipped beside its files.
const OFL_JBM: Asset = asset!("/assets/fonts/OFL-JetBrainsMono.txt");
/// Iosevka's SIL Open Font License, shipped beside its files.
const OFL_AILE: Asset = asset!("/assets/fonts/OFL-Iosevka.txt");

/// The faces' weights a page asks for: 400, the nav's 500 and 700. Both faces ship all three.
const AILE_WEIGHTS: [u16; 3] = [400, 500, 700];

/// The `@font-face` rules for both faces, each at 400, 500 and 700, from the kit's bundled files,
/// with each face's license linked beside them. For a native app, whose bundle serves the files at
/// once; mount it once in the app's head. A web app uses [`font_first_paint_js`] instead, which
/// has the face before the first paint.
#[component]
pub fn FontFaces() -> Element {
    rsx! {
        document::Style {
            "@font-face{{font-family:'JetBrains Mono';font-style:normal;font-weight:400;font-display:swap;src:url({JBM_400}) format('woff2');}}\
             @font-face{{font-family:'JetBrains Mono';font-style:normal;font-weight:500;font-display:swap;src:url({JBM_500}) format('woff2');}}\
             @font-face{{font-family:'JetBrains Mono';font-style:normal;font-weight:700;font-display:swap;src:url({JBM_700}) format('woff2');}}\
             @font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:400;font-display:swap;src:url({AILE_400}) format('woff2');}}\
             @font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:500;font-display:swap;src:url({AILE_500}) format('woff2');}}\
             @font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:700;font-display:swap;src:url({AILE_700}) format('woff2');}}"
        }
        document::Link { rel: "license", href: OFL_JBM }
        document::Link { rel: "license", href: OFL_AILE }
    }
}

/// The Iosevka Aile files and its license as a web app serves them, by file name: copy them to
/// the path passed to [`font_first_paint_js`] (a host test that compares the bytes keeps the
/// copies current). JetBrains Mono stays the host's own, as its pages load it already.
pub const WEB_FONT_FILES: [(&str, &[u8]); 4] = [
    (
        "iosevka-aile-400.woff2",
        include_bytes!("../assets/fonts/iosevka-aile-400.woff2"),
    ),
    (
        "iosevka-aile-500.woff2",
        include_bytes!("../assets/fonts/iosevka-aile-500.woff2"),
    ),
    (
        "iosevka-aile-700.woff2",
        include_bytes!("../assets/fonts/iosevka-aile-700.woff2"),
    ),
    (
        "OFL-Iosevka.txt",
        include_bytes!("../assets/fonts/OFL-Iosevka.txt"),
    ),
];

#[cfg(target_arch = "wasm32")]
mod imp {
    use orangui_core::font::{self, Font};

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub(super) fn load(key: &str) -> Font {
        storage()
            .and_then(|s| s.get_item(key).ok().flatten())
            .map_or_else(Font::default, |raw| Font::from_stored(&raw))
    }

    pub(super) fn save(key: &str, picked: Font) {
        if let Some(storage) = storage()
            && let Err(e) = storage.set_item(key, font::stored(picked))
        {
            // Private browsing or a full quota: the pick lasts until the page closes.
            dioxus::logger::tracing::warn!("font: could not save the picked font: {e:?}");
        }
    }

    /// Puts the face's class on the page's root, where the first-paint script put it. The class
    /// is written even when it already stands, since a font on its way in is off the root until
    /// its fade, and [`use_theme_ease`](crate::use_theme_ease) has to see a pick back.
    pub(super) fn mark(picked: Font) {
        let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        else {
            return;
        };
        let on = picked == Font::IosevkaAile;
        if let Err(e) = root
            .class_list()
            .toggle_with_force(Font::IosevkaAile.class(), on)
        {
            dioxus::logger::tracing::warn!("font: could not set the font class: {e:?}");
        }
        root.set_class_name(&root.class_name());
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use orangui_core::font::Font;

    pub(super) fn load(_key: &str) -> Font {
        Font::default()
    }

    pub(super) fn save(_key: &str, _picked: Font) {}

    pub(super) fn mark(_picked: Font) {}
}

/// The app's typeface, kept on the device under `key` and applied on every change. On the web it
/// reads the browser's `localStorage` as the app starts, so the first render already has the
/// pick, and sets `.font-aile` on the page's root, the class [`font_first_paint_js`] sets before
/// the first paint. Off the web it starts at the default and stores nothing: a native app keeps
/// the pick in its own settings and puts [`Font::class`] on its themed element.
///
/// In an app that calls [`use_theme_ease`](crate::use_theme_ease), a font the reader picks
/// crossfades in; without it the font lands at once.
#[must_use]
pub fn use_persisted_font(key: &'static str) -> Signal<Font> {
    let font = use_signal(|| imp::load(key));
    use_effect(move || {
        let picked = font();
        imp::save(key, picked);
        imp::mark(picked);
    });
    font
}

/// The script a web app inlines in its page head, before anything renders. It adds the Iosevka
/// Aile `@font-face` rules for the files [`WEB_FONT_FILES`] holds, served under `base` (a path
/// such as `/assets/fonts`); then, when the pick [`use_persisted_font`] stores under `key` is
/// Iosevka Aile, it sets `.font-aile` on the page's root and preloads the face, so the first
/// words draw in it with no swap. `font-display: block` holds the words back for the moment the
/// face is still on its way rather than drawing them in the wrong one.
#[must_use]
pub fn font_first_paint_js(key: &str, base: &str) -> String {
    let base = base.trim_end_matches('/');
    let mut faces = String::new();
    for w in AILE_WEIGHTS {
        let _: std::fmt::Result = write!(
            faces,
            "@font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:{w};font-display:block;src:url({base}/iosevka-aile-{w}.woff2) format('woff2');}}"
        );
    }
    let preloads: String = AILE_WEIGHTS
        .iter()
        .map(|w| js_str(&format!("{base}/iosevka-aile-{w}.woff2")))
        .collect::<Vec<_>>()
        .join(",");
    let key = js_str(key);
    let aile = js_str(orangui_core::font::stored(Font::IosevkaAile));
    let class = js_str(Font::IosevkaAile.class());
    let faces = js_str(&faces);
    format!(
        "try{{var d=document,s=d.createElement(\"style\");s.textContent={faces};d.head.appendChild(s);\
if(localStorage.getItem({key})==={aile}){{d.documentElement.classList.add({class});\
[{preloads}].forEach(function(u){{var l=d.createElement(\"link\");l.rel=\"preload\";l.as=\"font\";l.type=\"font/woff2\";l.crossOrigin=\"anonymous\";l.href=u;d.head.appendChild(l)}})}}}}catch(e){{}}"
    )
}

/// The Settings row's two faces as separate buttons, the picked one lit, each label drawn in its
/// own face. `class` is the buttons' class and `lit` the picked one's extra class, the kit's
/// chip by default, so a host with its own option buttons keeps one look across Settings.
#[component]
pub fn FontChoice(
    font: Font,
    on_pick: EventHandler<Font>,
    #[props(default = "chip")] class: &'static str,
    #[props(default = "selected")] lit: &'static str,
) -> Element {
    rsx! {
        div { class: "font-choice", role: "group", "aria-label": "Font",
            for face in Font::ALL {
                button {
                    key: "{face.label()}",
                    r#type: "button",
                    class: if face == font { "{class} {lit}" } else { "{class}" },
                    style: "font-family: {face.family()}",
                    "aria-pressed": if face == font { "true" } else { "false" },
                    onclick: move |_| on_pick.call(face),
                    "{face.label()}"
                }
            }
        }
    }
}
