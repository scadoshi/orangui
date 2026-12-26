//! A site's [`NavBar`] that follows the page's scroll at phone widths: it moves up pixel for
//! pixel and fades as the page scrolls down, comes back the same way on any scroll up, and eases
//! to the nearer end once the scroll rests partway.
//!
//! [`slide`] holds the arithmetic and [`page`] the listeners, which only a browser build has.
//!
//! [`NavBar`]: crate::NavBar

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(any(target_arch = "wasm32", test))]
mod slide;

/// The widths the bar hides at, the same as `.nav-hides` in the stylesheet.
#[cfg(any(target_arch = "wasm32", test))]
const PHONE: &str = "(max-width: 767px)";

/// Has the bar follow the page's scroll while `hides` is set. `toggle` is the `data-nav-fold`
/// mark on the bar's toggle, which finds the bar in the page. It is there once `folded`, whether
/// the hamburger shows, has its first answer. The listeners go with the bar.
#[cfg(target_arch = "wasm32")]
pub(crate) fn use_hide_on_scroll(
    hides: bool,
    folded: Signal<Option<bool>>,
    toggle: Signal<Option<u64>>,
) {
    use std::cell::RefCell;
    use std::rc::Rc;

    let following = use_hook(|| Rc::new(RefCell::new(None)));
    let is_marked = use_memo(move || folded().is_some());
    use_effect(use_reactive!(|hides| {
        let mark = toggle().filter(|_| hides && is_marked());
        let started = mark.and_then(page::Following::start);
        following.replace(started);
    }));
}

/// Without a browser no page scrolls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn use_hide_on_scroll(
    _hides: bool,
    _folded: Signal<Option<bool>>,
    _toggle: Signal<Option<u64>>,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stylesheet_hides_the_bar_at_the_widths_the_listeners_do() {
        let rule = format!("@media {PHONE} {{\n    .nav-wrapper.nav-hides {{");
        assert!(crate::COMPONENTS_CSS.contains(&rule), "{rule}");
    }
}
