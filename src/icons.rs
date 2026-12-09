//! The stroke icons the apps' icon buttons draw, and the paths behind them.
//!
//! Every icon is a 24-unit stroked drawing in the current color, class
//! `action-dock-icon`, so [`COMPONENTS_CSS`] sizes it the same in a dock
//! button, a nav icon button and a hint key. The one-path icons are `&str`
//! constants a host passes to [`DockIcon`]; the ones that need more than one
//! shape are components of their own. The same icons sit inside a hint's key
//! chip when copy names an icon button: `HintKey { DockIcon { path: PLUS } }`
//! draws the button's own squircle, so the copy never describes the icon in
//! words. The palette has its own component, [`PaletteIcon`], and the sun
//! and moon are [`ModeIcon`].
//!
//! Several are Feather's or Lucide's, as published or redrawn in this stroke: `LICENSE-FEATHER`
//! (MIT) and `LICENSE-LUCIDE` (ISC) at the crate's root name each one and carry the notice.
//!
//! [`COMPONENTS_CSS`]: crate::COMPONENTS_CSS
//! [`PaletteIcon`]: crate::PaletteIcon
//! [`ModeIcon`]: crate::ModeIcon

use dioxus::prelude::*;

/// The GitHub mark, a filled logo on a 24-unit grid (Simple Icons, CC0): draw it with `fill`, not
/// the stroke the other icons take.
pub const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
/// The add icon: a plus.
pub const PLUS: &str = "M12 5v14M5 12h14";
/// The remove icon: a minus.
pub const MINUS: &str = "M5 12h14";
/// The filter icon: a funnel.
pub const FUNNEL: &str = "M4 5h16l-6 7.5V19l-4 1v-7.5z";
/// The undo icon: an arrow turning back.
pub const UNDO: &str = "M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3";
/// An eraser: a sheet's reset, wiping the form back to its defaults.
pub const ERASER: &str = "M7 21l-4.3-4.3a2.4 2.4 0 0 1 0-3.4l9.6-9.6a2.4 2.4 0 0 1 3.4 0l5.6 5.6a2.4 2.4 0 0 1 0 3.4L13 21M22 21H7M5 11l9 9";
/// The refresh icon: an arrow circling round.
pub const REFRESH: &str = "M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5";
/// The save icon: a checkmark.
pub const CHECK: &str = "M5 12.5l4.5 4.5L19 7";
/// The copy icon: two stacked sheets.
pub const COPY: &str = "M9 9h10v11H9zM5 15V4h10";
/// The go icon: an arrow pointing right, for Log in and Create profile.
pub const ARROW: &str = "M5 12h14M13 6l6 6-6 6";
/// An arrow pointing left: a shaft and its head, for a move or a swipe
/// that way.
pub const ARROW_LEFT: &str = "M19 12H5M11 6l-6 6 6 6";
/// An arrow pointing right: a shaft and its head, for a move or a swipe
/// that way. The same drawing as [`ARROW`].
pub const ARROW_RIGHT: &str = ARROW;
/// An arrow pointing up: a shaft and its head, for a move or a swipe that
/// way.
pub const ARROW_UP: &str = "M12 19V5M6 11l6-6 6 6";
/// An arrow pointing down: a shaft and its head, for a move or a swipe
/// that way.
pub const ARROW_DOWN: &str = "M12 5v14M6 13l6 6 6-6";
/// The send icon: a paper plane.
pub const SEND: &str = "M22 2L11 13M22 2l-7 20-4-9-9-4z";
/// The play icon: a triangle pointing right.
pub const PLAY: &str = "M7 5v14l11-7z";
/// The fold icon: two chevrons pointing up, for shutting every group at
/// once.
pub const FOLD: &str = "M7 11l5-5 5 5M7 18l5-5 5 5";
/// The unfold icon: two chevrons pointing down, for opening every group at
/// once.
pub const UNFOLD: &str = "M7 6l5 5 5-5M7 13l5 5 5-5";
/// The printings icon: three sheets stacked, for a card's other printings.
pub const LAYERS: &str = "M12 3l9 5-9 5-9-5 9-5zM3 13l9 5 9-5M3 17l9 5 9-5";
/// The flip icon: two arrows turning over each other, for a card's other
/// face.
pub const FLIP: &str =
    "M17 1l4 4-4 4M3 11V9a4 4 0 0 1 4-4h14M7 23l-4-4 4-4M21 13v2a4 4 0 0 1-4 4H3";
/// The Home icon: a house.
pub const HOUSE: &str = "M3 11.5l9-8 9 8M5 10v10h5v-6h4v6h5V10";
/// The Account icon: a person.
pub const PERSON: &str = "M20 21a8 8 0 0 0-16 0M12 4a4 4 0 1 0 0 8 4 4 0 1 0 0-8";
/// The Settings icon: a cog, an eight-toothed gear around a hole.
pub const COG: &str = "M19.4 10.3L21.9 10.7L21.9 13.3L19.4 13.7L18.4 16.1L19.9 18.1L18.1 19.9L16.1 18.4L13.7 19.4L13.3 21.9L10.7 21.9L10.3 19.4L7.9 18.4L5.9 19.9L4.1 18.1L5.6 16.1L4.6 13.7L2.1 13.3L2.1 10.7L4.6 10.3L5.6 7.9L4.1 5.9L5.9 4.1L7.9 5.6L10.3 4.6L10.7 2.1L13.3 2.1L13.7 4.6L16.1 5.6L18.1 4.1L19.9 5.9L18.4 7.9zM12 8.8a3.2 3.2 0 1 0 0 6.4 3.2 3.2 0 1 0 0-6.4";
/// The About icon: a circled i.
pub const INFO: &str = "M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18M12 11v5M12 8v0.01";
/// Two chain links.
pub const LINK: &str = "M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1";

/// The external-link arrow: a shaft rising to the right under its head.
pub const ARROW_UP_RIGHT: &str = "M7 17L17 7M8 7h9v9";

/// The edit icon: a pencil, the same drawing as [`EditIcon`], for an [`IconButton`](crate::IconButton)
/// that changes a setting.
pub const PENCIL: &str = "M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16v4zM13.5 6.5l4 4";

/// The search glass: a lens and a short handle, drawn by [`SearchGlass`].
pub const SEARCH: &str = "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 1 0 0-13M20 20l-4.8-4.8";

/// One stroke icon drawn from a single SVG path, one of the constants here.
#[component]
pub fn DockIcon(path: &'static str) -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: path }
        }
    }
}

/// The arrow after a link that leaves the site or app, in the link's own color and sized to its
/// text: a heavy stroke with round caps and joins, so it matches the logo icons' weight and the
/// squircle corners where a thin `↗` glyph would look frail. Hidden from screen readers; the link's
/// words name it.
#[component]
pub fn ExternalArrow() -> Element {
    rsx! {
        svg {
            class: "external-arrow",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: ARROW_UP_RIGHT }
        }
    }
}

/// The magnifying glass inside a search field at its left edge, in the field's muted ink: a heavier
/// stroke than the other icons, with round caps and joins, so the lens reads at its small size.
/// Hidden from screen readers; the field's label names it.
#[component]
pub fn SearchGlass() -> Element {
    rsx! {
        svg {
            class: "search-glass",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: SEARCH }
        }
    }
}

/// The details icon: an eye.
#[component]
pub fn EyeIcon() -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" }
            circle { cx: "12", cy: "12", r: "3" }
        }
    }
}

/// The edit icon: a pencil.
#[component]
pub fn EditIcon() -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: "M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16v4z" }
            path { d: "M13.5 6.5l4 4" }
        }
    }
}

/// The clone icon: two overlapping squares.
#[component]
pub fn CloneIcon() -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            rect { x: "9", y: "9", width: "11", height: "11", rx: "2" }
            path { d: "M15 9V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h3" }
        }
    }
}

/// The share icon: a box with an arrow rising out of it.
#[component]
pub fn ShareIcon() -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: "M12 3v12" }
            path { d: "M8 7l4-4 4 4" }
            path { d: "M8 11H6a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-8a1 1 0 0 0-1-1h-2" }
        }
    }
}

/// The synergy icon: a solid lightning bolt, filled in the current color
/// where the other icons are stroked.
#[component]
pub fn BoltIcon() -> Element {
    rsx! {
        svg {
            class: "action-dock-icon",
            style: "fill: currentColor; stroke: none;",
            view_box: "0 0 24 24",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            path { d: "M13 2L4 14h7l-1 8 9-12h-7z" }
        }
    }
}
