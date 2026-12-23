//! Eases the page's colors over to a newly picked theme.
//!
//! A host renders its theme class from the theme's signal and calls [`use_theme_ease`] once. The
//! script watches the themed element and, as its class changes, before the page is painted, mixes
//! every token of the old theme into the new one for [`EASE_JS`]'s fifth of a second. The mixes
//! sit on html and the themed element inherits them, so what shows outside that element, such as
//! the page's edge and the window's scrollbar, wears the same colors in the same frame. One
//! animated percentage drives them all, and nothing is snapshotted or masked.

use dioxus::document::EvalError;
use dioxus::prelude::*;

use crate::Replay;

/// Receives the themed element's selector, dresses html in the theme's tokens, then watches the
/// element for a change of theme. Sends `true` for each one the reader made.
///
/// Page and fills go from the old color to the new through one mix. A token drawn as text does
/// too, unless the change turns it from lighter than its ground to darker or back, as between
/// dark and light: a plain mix would meet the ground halfway and the words would vanish. Such a
/// text goes to white or black, whichever the ground is further from, turns over halfway, where
/// both read the same, and comes back to its new color.
///
/// A pick made during an ease starts from the colors on screen, which html still wears. A change
/// no press led to, such as the stored or synced theme adopted on load, and every change under
/// reduced motion, lands at once. While `data-theme-ease` is on html the controls' own color
/// transitions stand down, so none chases the colors.
const EASE_JS: &str = r##"
const target = document.querySelector(await dioxus.recv());
const root = document.documentElement;
const PERCENTS = ["--theme-ease", "--theme-lift", "--theme-turn"];
if (!target) return;
window.__oranguiThemeEase?.disconnect();
if (!window.__oranguiThemeEase && window.CSS?.registerProperty) {
    for (const name of PERCENTS) {
        CSS.registerProperty({ name, syntax: "<percentage>", inherits: true, initialValue: "0%" });
    }
}

// The rules that give a theme class its tokens, and none that only style a theme picker.
const THEMED = /\[class\*="theme-"\]|\.theme-[\w-]+-(?:dark|light)\b/;
const names = new Set();
for (const sheet of document.styleSheets) {
    let rules = [];
    // A sheet from another origin keeps its rules to itself.
    try { rules = sheet.cssRules; } catch (e) {}
    for (const rule of rules) {
        if (!THEMED.test(rule.selectorText)) continue;
        for (const name of rule.style) if (name.startsWith("--")) names.add(name);
    }
}
const read = (el) => {
    const style = getComputedStyle(el);
    return new Map(Array.from(names, (n) => [n, style.getPropertyValue(n).trim()]));
};
const land = (tokens) => {
    for (const [n, v] of tokens) {
        root.style.setProperty(n, v);
        target.style.removeProperty(n);
    }
    // The settled colors are in the styles before the controls' transitions come back.
    void root.offsetHeight;
    delete root.dataset.themeEase;
};

const pixel = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
const light = (color) => {
    pixel.fillStyle = color;
    pixel.fillRect(0, 0, 1, 1);
    const [r, g, b] = pixel.getImageData(0, 0, 1, 1).data;
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
// A page this light, of 255, reads the same against white and black.
const EVEN = 125;
const COLOR = /#[\da-f]{3,8}\b|\b(?:rgb|color-mix)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/gi;
const mix = (a, b) => `color-mix(in oklab, ${b} var(--theme-ease), ${a})`;
// A shadow mixes color by color where both themes draw the same one.
const mixAll = (a, b) => {
    if (CSS.supports("color", a) && CSS.supports("color", b)) return mix(a, b);
    const olds = a.match(COLOR);
    if (!olds || a.replace(COLOR, "") !== b.replace(COLOR, "")) return b;
    return b.replace(COLOR, (color) => mix(olds.shift(), color));
};
const isText = (n) => /^--(text|ink|on|syntax|logo)\b/.test(n);
const over = (tokens, n) => {
    const fill = n.startsWith("--on-") && tokens.get(`--${n.slice(5)}`);
    return light(tokens.get(n)) > light(fill || tokens.get("--bg-primary"));
};
const turning = (a, b, wasOver) => {
    const [pole, next] = wasOver ? ["#fff", "#000"] : ["#000", "#fff"];
    const at = (x, y) => `color-mix(in oklab, ${y} var(--theme-turn), ${x})`;
    return `color-mix(in oklab, ${at(pole, next)} var(--theme-lift), ${at(a, b)})`;
};

let run = null;
const change = (picked) => {
    // First, so no style read below starts a control's transition.
    root.dataset.themeEase = "";
    const from = read(root);
    for (const n of names) target.style.removeProperty(n);
    const to = read(target);
    run?.cancel();
    run = null;
    if (!picked || !window.CSS?.registerProperty || matchMedia("(prefers-reduced-motion: reduce)").matches) {
        land(to);
        return;
    }
    for (const [n, b] of to) {
        const a = from.get(n);
        if (!a || !b || a === b) {
            root.style.setProperty(n, b);
            continue;
        }
        const turns = isText(n) && over(from, n) !== over(to, n);
        root.style.setProperty(n, turns ? turning(a, b, over(from, n)) : mixAll(a, b));
        target.style.setProperty(n, "inherit");
    }
    const [page, next] = [light(from.get("--bg-primary")), light(to.get("--bg-primary"))];
    const share = (EVEN - page) / (next - page);
    const middle = `${share > 0 && share < 1 ? share * 100 : 50}%`;
    const at = (ease, lift, turn, more) => ({ "--theme-ease": ease, "--theme-lift": lift, "--theme-turn": turn, ...more });
    const ease = root.animate([
        at("0%", "0%", "0%", { easing: "ease-in" }),
        at(middle, "100%", "0%", { offset: 0.5 }),
        at(middle, "100%", "100%", { offset: 0.5, easing: "ease-out" }),
        at("100%", "0%", "100%"),
    ], { duration: 200, fill: "both" });
    run = ease;
    ease.finished.then(() => {
        run = null;
        land(to);
        ease.cancel();
    }, () => {});
};

const theme = () => target.className.match(/\btheme-\S+-(?:dark|light)\b/)?.[0];
let worn = theme();
window.__oranguiThemeEase = new MutationObserver(() => {
    if (theme() === worn) return;
    worn = theme();
    // A browser that cannot say whether a press led here eases.
    const picked = navigator.userActivation?.isActive ?? true;
    change(picked);
    if (picked) dioxus.send(true);
});
window.__oranguiThemeEase.observe(target, { attributes: true, attributeFilter: ["class"] });
if (!("themeEase" in root.dataset)) change(false);
"##;

/// Restarts the nav logo's entrance animation, as clicking it does, without
/// the scroll to top.
const LOGO_JS: &str = r#"
const logo = document.querySelector(".logo");
if (logo) {
    logo.style.animation = "none";
    void logo.offsetHeight;
    logo.style.animation = "";
}
"#;

/// Eases the page's colors whenever the reader changes the theme, for the element `target`
/// selects, which carries the theme class (`"body"`, `".app-shell"`) and sits below html.
///
/// The host renders that class from its theme signal, which anything may set. The colors take
/// 0.2s to reach the new theme; under reduced motion, and for a change no press led to, such as
/// a stored or synced theme adopted on load, they land at once. html wears the theme's tokens
/// from the mount on, so html and body may name them (`background: var(--bg-primary)`).
///
/// Where the host provides a [`Replay`], each pick also replays the page's entrance, as the nav
/// logo does: the logo's animation restarts, and every count-up and decode starts over.
pub fn use_theme_ease(target: &'static str) {
    let replay = try_use_context::<Replay>();
    use_effect(move || {
        spawn(async move {
            let mut js = document::eval(EASE_JS);
            // A script that fails leaves the theme to change without the ease.
            let _: Result<(), EvalError> = js.send(target);
            while js.recv::<bool>().await.is_ok() {
                if let Some(Replay(mut count)) = replay {
                    count.with_mut(|n| *n = n.saturating_add(1));
                    document::eval(LOGO_JS);
                }
            }
        });
    });
}
