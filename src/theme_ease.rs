//! Eases the page over to a newly picked theme.
//!
//! A host renders its theme class from the theme's signal and calls [`use_theme_ease`] once. The
//! script sees the class change before the page is painted, puts the old look back, and has the
//! browser fade from it to the new one in a view transition, whose timing is in components.css.

use dioxus::document::EvalError;
use dioxus::prelude::*;

use crate::Replay;

/// Receives the themed element's selector and watches it for a change of theme. Sends `true` for
/// each one the reader made.
///
/// A pick in a theme sheet moves its marker first, in the old theme, and the fade starts once the
/// marker is on the new row, so no frame draws two. A newer pick turns the marker, and only the
/// last one fades. The fade starts at once when there is no slide to see: a dark or light press, or
/// a lit row scrolled out of view.
///
/// Every class that changed with the theme goes back with it, except the rows' own, so the dots and
/// the mode buttons fade along with the page. They wait in `news` until the browser has its picture
/// of the old look; a class rendered in the meantime takes its place there. html gets the theme's
/// page, text and border colors too, for what shows outside the themed element, such as the page's
/// edge and the window's scrollbar.
///
/// While a fade runs the browser aims every press at html, so a press ends the fade and is sent on
/// to the element under it. The picture on screen can't scroll either: a wheel turn or a drag during
/// a fade ends it and moves what is under it, and one during the slide lands the theme with no fade.
///
/// `data-theme-flip` on html says the fade runs between dark and light. A change no press led to,
/// such as the stored or synced theme adopted on load, and every change under reduced motion,
/// lands at once.
const EASE_JS: &str = r#"
const target = document.querySelector(await dioxus.recv());
const root = document.documentElement;
if (!target) return;
const theme = () => target.className.match(/\btheme-\S+-(?:dark|light)\b/)?.[0];
let worn;
const dress = () => {
    worn = theme();
    const css = getComputedStyle(target);
    for (const name of ["--bg-primary", "--text-primary", "--border-secondary"]) {
        root.style.setProperty(name, css.getPropertyValue(name));
    }
};
const news = new Map();
let fade, picks = 0, scrolled;
// The slide of a theme sheet's marker to the picked row, where the reader can see it leave.
const markerSlide = () => {
    window.__oranguiThemeMarker?.();
    return document.getAnimations().filter((own) => own.transitionProperty === "--marker-y").find((own) => {
        const list = own.effect.target;
        const at = list.querySelector(".theme-marker").getBoundingClientRect();
        if (list.contains(document.elementFromPoint(at.x + at.width / 2, at.y + at.height / 2))) return true;
        own.finish();
    });
};
window.__oranguiThemeEase?.disconnect();
const watch = window.__oranguiThemeEase = new MutationObserver((records) => {
    for (const { target: el } of records) news.delete(el);
    const next = theme();
    if (!next || next === worn) return;
    // A browser that cannot say whether a press led here eases.
    const picked = navigator.userActivation?.isActive ?? true;
    if (!picked || !document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) {
        if (picked) dioxus.send(true);
        dress();
        return;
    }
    const held = records.filter(({ target: el }) => !el.matches(".theme-rows .pref-row"));
    for (const { target: el } of held) news.set(el, el.getAttribute("class"));
    for (const { target: el, oldValue } of held.reverse()) el.setAttribute("class", oldValue ?? "");
    watch.takeRecords();
    const pick = ++picks;
    // A later pick has its own turn, and one back to the theme on screen leaves nothing to fade.
    const turn = () => pick === picks && news.size && ease();
    const slide = markerSlide();
    slide ? slide.finished.then(turn, turn) : turn();
});
const land = () => {
    for (const [el, name] of news) el.setAttribute("class", name ?? "");
    news.clear();
    watch.takeRecords();
    root.toggleAttribute("data-theme-flip", worn.slice(-5) !== theme().slice(-5));
    dress();
    // A control's own color transition would lag behind the fade.
    for (const own of document.getAnimations()) {
        if (/color|fill|stroke|shadow/.test(own.transitionProperty)) own.finish();
    }
};
const ease = () => {
    dioxus.send(true);
    if (scrolled === picks) return land();
    fade = document.startViewTransition(land);
    // A pick or a press during the fade cuts it short, which rejects its `ready`.
    fade.ready.catch(() => {});
};
root.onpointerdown = root.onclick = (press) => {
    if (press.target !== root) return;
    fade?.skipTransition();
    const under = document.elementFromPoint(press.clientX, press.clientY);
    if (under && under !== root) under.dispatchEvent(new PointerEvent(press.type, press));
};
// Scrolls the box under a wheel turn or a drag the browser aimed at html. The page itself it scrolls.
const scroll = (at, by) => {
    fade?.skipTransition();
    let box = document.elementFromPoint(at.clientX, at.clientY);
    while (box && !(box.scrollHeight > box.clientHeight && /auto|scroll/.test(getComputedStyle(box).overflowY))) {
        box = box.parentElement;
    }
    if (box && box !== root && box !== document.body) box.scrollTop += by;
};
let finger;
root.onwheel = (turn) => {
    scrolled = picks;
    if (turn.target === root) scroll(turn, turn.deltaY);
};
root.ontouchstart = ({ target: el, touches }) => { finger = el === root ? touches[0] : null; };
root.ontouchmove = ({ touches }) => {
    scrolled = picks;
    if (!finger) return;
    scroll(finger, finger.clientY - touches[0].clientY);
    finger = touches[0];
};
dress();
watch.observe(target, { attributeFilter: ["class"], attributeOldValue: true, subtree: true });
"#;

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

/// Eases the page over whenever the reader changes the theme, for the element `target` selects,
/// which carries the theme class (`"body"`, `".app-shell"`) and sits below html.
///
/// The host renders that class from its theme signal, which anything may set. A visible theme
/// sheet's marker slides to the new row for 0.2s, then the page takes 0.2s to reach the new theme.
/// Under reduced motion, in a browser with no view transitions, and for a change no press led to,
/// such as a stored or synced theme adopted on load, it lands at once.
/// html has the theme's `--bg-primary`, `--text-primary` and `--border-secondary` from the mount
/// on, so html and body may name those (`background: var(--bg-primary)`).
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
