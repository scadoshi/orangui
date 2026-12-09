//! The app's typeface: JetBrains Mono, the default, or Iosevka Aile, picked in Settings (house
//! rules, Font). [`FontFaces`] loads both bundled faces, [`use_persisted_font`] keeps the pick on
//! the device, [`font_first_paint_js`] applies it before the first paint on the web, and
//! [`FontChoice`] is the Settings row: the two faces as separate buttons, each named in its own
//! face. Under Iosevka Aile, logos, `pre` block art and anything a host marks `.font-fixed` (a
//! chart's ticks, figures in columns) keep JetBrains Mono. The sites stay JetBrains Mono and
//! use none of this.

use dioxus::prelude::*;
use orangui_core::font::Font;

use crate::js_str::js_str;

/// JetBrains Mono, regular.
const JBM_400: Asset = asset!("/assets/fonts/jetbrains-mono-400.woff2");
/// JetBrains Mono, bold.
const JBM_700: Asset = asset!("/assets/fonts/jetbrains-mono-700.woff2");
/// Iosevka Aile, regular, subset to JetBrains Mono's characters (`scripts/subset_font.py`).
const AILE_400: Asset = asset!("/assets/fonts/iosevka-aile-400.woff2");
/// Iosevka Aile, bold, subset the same way.
const AILE_700: Asset = asset!("/assets/fonts/iosevka-aile-700.woff2");

/// The `@font-face` rules for both faces at 400 and 700, from the kit's bundled files. Mount it
/// once in an app's head; the files ship in the bundle, so the hashed URLs are known only here.
#[component]
pub fn FontFaces() -> Element {
    rsx! {
        document::Style {
            "@font-face{{font-family:'JetBrains Mono';font-style:normal;font-weight:400;font-display:swap;src:url({JBM_400}) format('woff2');}}\
             @font-face{{font-family:'JetBrains Mono';font-style:normal;font-weight:700;font-display:swap;src:url({JBM_700}) format('woff2');}}\
             @font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:400;font-display:swap;src:url({AILE_400}) format('woff2');}}\
             @font-face{{font-family:'Iosevka Aile';font-style:normal;font-weight:700;font-display:swap;src:url({AILE_700}) format('woff2');}}"
        }
    }
}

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

    /// Puts the face's class on the page's root, where the first-paint script put it.
    pub(super) fn mark(picked: Font) {
        let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        else {
            return;
        };
        let on = picked == Font::IosevkaAile;
        if let Err(e) = root.class_list().toggle_with_force("font-aile", on) {
            dioxus::logger::tracing::warn!("font: could not set the font class: {e:?}");
        }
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

/// The script a web app inlines in its page head, before anything renders: it reads the pick
/// [`use_persisted_font`] stores under `key` and sets `.font-aile` on the page's root, so the
/// first paint is already in the picked face.
#[must_use]
pub fn font_first_paint_js(key: &str) -> String {
    let key = js_str(key);
    let aile = js_str(orangui_core::font::stored(Font::IosevkaAile));
    format!(
        "try{{if(localStorage.getItem({key})==={aile})document.documentElement.classList.add(\"font-aile\")}}catch(e){{}}"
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
