//! The filled icons the apps' icon buttons draw, and the paths behind them.
//!
//! Every icon is a filled outline on a 24-unit grid in the current color, its
//! inner detail cut out as a hole and nothing stroked, class
//! `action-dock-icon`, so [`COMPONENTS_CSS`] sizes it the same in a dock
//! button, a nav icon button and a hint key. Most are `&str` constants a host
//! passes to [`DockIcon`]; a few are components of their own. A fold's caret,
//! a menu's caret and [`ExternalArrow`] are stroked instead, each by a class
//! of its own and from a path private to the kit. The same icons sit inside a hint's key
//! chip when copy names an icon button: `HintKey { DockIcon { path: PLUS } }`
//! draws the button's own squircle, so the copy never describes the icon in
//! words. The palette has its own component, [`PaletteIcon`], and the sun
//! and moon are [`ModeIcon`].
//!
//! Several are Feather's or Lucide's, redrawn as filled outlines: `LICENSE-FEATHER`
//! (MIT) and `LICENSE-LUCIDE` (ISC) at the crate's root name each one and carry the notice.
//!
//! [`COMPONENTS_CSS`]: crate::COMPONENTS_CSS
//! [`PaletteIcon`]: crate::PaletteIcon
//! [`ModeIcon`]: crate::ModeIcon

use dioxus::prelude::*;

/// The GitHub mark, a filled logo on a 24-unit grid (Simple Icons, CC0): an outline to fill, like
/// the other icons.
pub const GITHUB: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
/// The add icon: a plus.
pub const PLUS: &str = "M13.4 5V10.6H19Q20.4 10.6 20.4 12Q20.4 13.4 19 13.4H13.4V19Q13.4 20.4 12 20.4Q10.6 20.4 10.6 19V13.4H5Q3.6 13.4 3.6 12Q3.6 10.6 5 10.6H10.6V5Q10.6 3.6 12 3.6Q13.4 3.6 13.4 5Z";
/// The remove icon: a minus.
pub const MINUS: &str =
    "M5 10.6H19Q20.4 10.6 20.4 12Q20.4 13.4 19 13.4H5Q3.6 13.4 3.6 12Q3.6 10.6 5 10.6Z";
/// The filter icon: a funnel.
pub const FUNNEL: &str = "M4 4.2H20Q20.8 4.2 20.8 5Q20.8 5.28 20.62 5.5L14.8 12.78V19Q14.8 19.62 14.19 19.78L10.19 20.78Q9.81 20.87 9.56 20.73Q9.32 20.58 9.22 20.19Q9.2 20.1 9.2 20V12.78L3.38 5.5Q3.13 5.19 3.16 4.91Q3.19 4.63 3.5 4.38Q3.72 4.2 4 4.2Z";
/// The undo icon: an arrow turning back.
pub const UNDO: &str = "M8.01 14.99 3.3 10.28Q2.82 10.08 2.67 9.55Q2.52 9.28 2.52 9Q2.52 8.72 2.67 8.45Q2.82 7.92 3.3 7.72L8.01 3.01Q8.51 2.52 9 2.52Q9.49 2.52 9.99 3.01Q10.98 4 9.99 4.99L7.38 7.6H14Q17.07 7.6 19.23 9.77Q21.4 11.93 21.4 15Q21.4 18.07 19.23 20.23Q17.07 22.4 14 22.4H11Q9.6 22.4 9.6 21Q9.6 19.6 11 19.6H14Q15.91 19.6 17.25 18.25Q18.6 16.91 18.6 15Q18.6 13.09 17.25 11.75Q15.91 10.4 14 10.4H7.38L9.99 13.01Q10.98 14 9.99 14.99Q9 15.98 8.01 14.99Z";
/// An eraser: a sheet's reset, wiping the form back to its defaults.
pub const ERASER: &str = "M15.2 19.93 5.07 9.8 11.73 3.13Q12.67 2.19 14 2.19Q15.33 2.19 16.27 3.14L21.87 8.73Q22.81 9.67 22.81 11Q22.81 12.33 21.86 13.27ZM22 22H7Q6.07 22 6 21.14L2.13 17.27Q1.19 16.33 1.19 15Q1.19 13.67 2.14 12.73L3.8 11.07L12.73 20H22Q23 20 23 21Q23 22 22 22Z";
/// The refresh icon: an arrow circling round.
pub const REFRESH: &str = "M21.4 12Q21.4 15.36 19.26 17.96Q17.13 20.56 13.83 21.21Q10.53 21.87 7.56 20.28Q4.6 18.69 3.31 15.59Q2.03 12.48 3.01 9.26Q3.98 6.04 6.78 4.17Q9.58 2.31 12.93 2.64Q16.24 2.97 18.6 5.3V4Q18.6 2.6 20 2.6Q21.4 2.6 21.4 4V9Q21.4 10.4 20 10.4H15Q13.6 10.4 13.6 9Q13.6 7.6 15 7.6H16.99Q16.83 7.49 16.67 7.33Q12.84 3.5 8.34 6.5Q3.83 9.51 5.9 14.52Q7.97 19.52 13.28 18.47Q18.6 17.42 18.6 12Q18.6 10.6 20 10.6Q21.4 10.6 21.4 12ZM18.6 7.38Q18.46 7.51 18.33 7.6H18.6V7.38Z";
/// The save icon: a checkmark.
pub const CHECK: &str = "M5.99 11.51 9.47 14.99 17.99 6.04Q18.47 5.53 18.96 5.52Q19.46 5.5 19.96 5.99Q20.98 6.95 20.01 7.96L10.51 17.96Q10.5 17.98 10.49 17.99Q9.5 18.98 8.51 17.99L4.01 13.49Q3.52 12.99 3.52 12.5Q3.52 12.01 4.01 11.51Q5 10.52 5.99 11.51Z";
/// The copy icon: two stacked sheets.
pub const COPY: &str = "M8.2 20V9Q8.2 8.2 9 8.2H19Q19.8 8.2 19.8 9V20Q19.8 20.8 19 20.8H9Q8.2 20.8 8.2 20ZM3.9 15V4Q3.9 2.9 5 2.9H15Q16.1 2.9 16.1 4Q16.1 5.1 15 5.1H6.1V15Q6.1 16.1 5 16.1Q3.9 16.1 3.9 15Z";
/// The go icon: an arrow pointing right, for Log in and Create profile.
pub const ARROW: &str = "M5 10.6H15.62L12.01 6.99Q11.02 6 12.01 5.01Q13 4.02 13.99 5.01L19.7 10.72Q20.18 10.92 20.33 11.45Q20.64 12 20.33 12.55Q20.18 13.08 19.7 13.28L13.99 18.99Q13.49 19.48 13 19.48Q12.51 19.48 12.01 18.99Q11.02 18 12.01 17.01L15.62 13.4H5Q3.6 13.4 3.6 12Q3.6 10.6 5 10.6Z";
/// An arrow pointing left: a shaft and its head, for a move or a swipe
/// that way.
pub const ARROW_LEFT: &str = "M19 13.4H8.38L11.99 17.01Q12.98 18 11.99 18.99Q11.49 19.48 11 19.48Q10.51 19.48 10.01 18.99L4.3 13.28Q3.82 13.08 3.67 12.55Q3.52 12.28 3.52 12Q3.52 11.72 3.67 11.45Q3.82 10.92 4.3 10.72L10.01 5.01Q11 4.02 11.99 5.01Q12.98 6 11.99 6.99L8.38 10.6H19Q20.4 10.6 20.4 12Q20.4 13.4 19 13.4Z";
/// An arrow pointing right: a shaft and its head, for a move or a swipe
/// that way. The same drawing as [`ARROW`].
pub const ARROW_RIGHT: &str = ARROW;
/// An arrow pointing up: a shaft and its head, for a move or a swipe that
/// way.
pub const ARROW_UP: &str = "M10.6 19V8.38L6.99 11.99Q6 12.98 5.01 11.99Q4.02 11 5.01 10.01L10.72 4.3Q10.92 3.82 11.45 3.67Q11.72 3.52 12 3.52Q12.28 3.52 12.55 3.67Q13.08 3.82 13.28 4.3L18.99 10.01Q19.48 10.51 19.48 11Q19.48 11.49 18.99 11.99Q18 12.98 17.01 11.99L13.4 8.38V19Q13.4 20.4 12 20.4Q10.6 20.4 10.6 19Z";
/// An arrow pointing down: a shaft and its head, for a move or a swipe
/// that way.
pub const ARROW_DOWN: &str = "M13.4 5V15.62L17.01 12.01Q18 11.02 18.99 12.01Q19.48 12.51 19.48 13Q19.48 13.49 18.99 13.99L13.28 19.7Q13.08 20.18 12.55 20.33Q12 20.64 11.45 20.33Q10.92 20.18 10.72 19.7L5.01 13.99Q4.02 13 5.01 12.01Q6 11.02 6.99 12.01L10.6 15.62V5Q10.6 3.6 12 3.6Q13.4 3.6 13.4 5Z";
/// The send icon: a paper plane.
pub const SEND: &str = "M22.36 2.66 15.76 21.66Q15.49 22.42 14.74 22.16Q14.42 22.05 14.28 21.74L10.4 13.6L2.06 9.73Q1.34 9.39 1.67 8.66Q1.82 8.35 2.14 8.24L21.34 1.64Q22.1 1.38 22.36 2.14Q22.45 2.4 22.36 2.66ZM20.53 4.53Q20.8 4.27 20.8 4Q20.8 3.73 20.53 3.47Q20 2.94 19.47 3.47L11.07 11.87Q10.54 12.4 11.07 12.93Q11.6 13.46 12.13 12.93Z";
/// The play icon: a triangle pointing right.
pub const PLAY: &str = "M6.2 5Q6.2 4.77 6.33 4.57Q6.54 4.23 6.82 4.17Q7.09 4.11 7.43 4.33L18.43 11.33Q18.58 11.42 18.67 11.57Q19.1 12.25 18.43 12.67L7.43 19.67Q7.23 19.8 7 19.8Q6.2 19.8 6.2 19Z";
/// The back caret: a chevron pointing left.
pub const CHEVRON_LEFT: &str = "M15.99 5.99 9.98 12 15.99 18.01Q16.98 19 15.99 19.99Q15.49 20.48 15 20.48Q14.51 20.48 14.01 19.99L7.01 12.99Q6.52 12.49 6.52 12Q6.52 11.51 7.01 11.01L14.01 4.01Q14.51 3.52 15 3.52Q15.49 3.52 15.99 4.01Q16.98 5 15.99 5.99Z";
/// A dropdown's caret: the back caret's chevron pointing down.
pub const CHEVRON_DOWN: &str = "M5.99 8.01 12 14.02 18.01 8.01Q19 7.02 19.99 8.01Q20.48 8.51 20.48 9Q20.48 9.49 19.99 9.99L12.99 16.99Q12 17.98 11.01 16.99L4.01 9.99Q3.52 9.49 3.52 9Q3.52 8.51 4.01 8.01Q5 7.02 5.99 8.01Z";
/// The fold icon: two chevrons pointing up, for shutting every group at
/// once.
pub const FOLD: &str = "M6.01 17.01 11.01 12.01Q12 11.02 12.99 12.01L17.99 17.01Q18.98 18 17.99 18.99Q17 19.98 16.01 18.99L12 14.98L7.99 18.99Q7.49 19.48 7 19.48Q6.51 19.48 6.01 18.99Q5.02 18 6.01 17.01ZM6.01 10.01 11.01 5.01Q11.51 4.52 12 4.52Q12.49 4.52 12.99 5.01L17.99 10.01Q18.48 10.51 18.48 11Q18.48 11.49 17.99 11.99Q17 12.98 16.01 11.99L12 7.98L7.99 11.99Q7 12.98 6.01 11.99Q5.02 11 6.01 10.01Z";
/// The unfold icon: two chevrons pointing down, for opening every group at
/// once.
pub const UNFOLD: &str = "M7.99 12.01 12 16.02 16.01 12.01Q17 11.02 17.99 12.01Q18.48 12.51 18.48 13Q18.48 13.49 17.99 13.99L12.99 18.99Q12 19.98 11.01 18.99L6.01 13.99Q5.02 13 6.01 12.01Q7 11.02 7.99 12.01ZM7.99 5.01 12 9.02 16.01 5.01Q17 4.02 17.99 5.01Q18.48 5.51 18.48 6Q18.48 6.49 17.99 6.99L12.99 11.99Q12 12.98 11.01 11.99L6.01 6.99Q5.02 6 6.01 5.01Q7 4.02 7.99 5.01Z";
/// The printings icon: three sheets stacked, for a card's other printings.
pub const LAYERS: &str = "M12.39 2.3 21.39 7.3Q21.74 7.49 21.82 7.77Q21.89 8.04 21.7 8.39Q21.59 8.59 21.39 8.7L12.39 13.7Q12 13.92 11.61 13.7L2.61 8.7Q2.26 8.51 2.18 8.23Q2.11 7.96 2.3 7.61Q2.41 7.41 2.61 7.3L11.61 2.3Q12 2.08 12.39 2.3ZM3.49 12.13 12 16.86 20.51 12.13Q21.39 11.64 21.87 12.51Q22.36 13.39 21.49 13.87L12.49 18.87Q12 19.14 11.51 18.87L2.51 13.87Q1.64 13.39 2.13 12.51Q2.37 12.08 2.71 11.98Q3.05 11.88 3.49 12.13ZM3.49 16.33 12 21.06 20.51 16.33Q21.39 15.84 21.87 16.71Q22.36 17.59 21.49 18.07L12.49 23.07Q12 23.34 11.51 23.07L2.51 18.07Q1.64 17.59 2.13 16.71Q2.37 16.28 2.71 16.18Q3.05 16.08 3.49 16.33Z";
/// The flip icon: two arrows turning over each other, for a card's other
/// face.
pub const FLIP: &str = "M17.66 0.67 21.17 4.17Q21.62 4.36 21.76 4.86Q22.05 5.38 21.76 5.91Q21.62 6.41 21.17 6.59L17.66 10.1Q16.73 11.04 15.79 10.1Q14.85 9.16 15.79 8.23L17.31 6.71H7.27Q6.26 6.71 5.54 7.43Q4.82 8.15 4.82 9.16V11.05Q4.82 12.38 3.49 12.38Q2.17 12.38 2.17 11.05V9.16Q2.17 7.05 3.67 5.56Q5.16 4.06 7.27 4.06H17.31L15.79 2.54Q14.85 1.6 15.79 0.67Q16.73 -0.27 17.66 0.67ZM6.34 23.33 2.83 19.83Q2.38 19.64 2.24 19.14Q1.95 18.62 2.24 18.09Q2.38 17.59 2.83 17.41L6.34 13.9Q7.27 12.96 8.21 13.9Q9.15 14.84 8.21 15.77L6.69 17.29H16.73Q19.18 17.29 19.18 14.84V12.95Q19.18 11.62 20.51 11.62Q21.83 11.62 21.83 12.95V14.84Q21.83 16.95 20.33 18.44Q18.84 19.94 16.73 19.94H6.69L8.21 21.46Q9.15 22.4 8.21 23.33Q7.74 23.8 7.27 23.8Q6.81 23.8 6.34 23.33Z";
/// The Home icon: a house.
pub const HOUSE: &str = "M11.47 3.2Q12 2.73 12.53 3.2L21.13 10.8Q21.4 11.04 21.4 11.4Q21.4 12.2 20.6 12.2H19.4V20Q19.4 20.8 18.6 20.8H14Q13.2 20.8 13.2 20V15.3H10.8V20Q10.8 20.8 10 20.8H5.4Q4.6 20.8 4.6 20V12.2H3.4Q3.04 12.2 2.8 11.93Q2.27 11.33 2.87 10.8Z";
/// The Account icon: a person.
pub const PERSON: &str = "M20.4 20.6Q20.4 21.4 19.6 21.4H4.4Q3.6 21.4 3.6 20.6Q3.6 17.27 6.08 14.93Q8.12 12.99 10.87 12.67C8.76 12.16 7.2 10.26 7.2 8C7.2 5.35 9.35 3.2 12 3.2C14.65 3.2 16.8 5.35 16.8 8C16.8 10.26 15.24 12.16 13.13 12.67Q15.88 12.99 17.92 14.93Q20.4 17.27 20.4 20.6Z";
/// The Settings icon: a cog, an eight-toothed gear around a hole.
pub const COG: &str = "M19.83 9.76 21.99 10.11Q22.5 10.19 22.5 10.7V13.3Q22.5 13.81 21.99 13.89L19.83 14.24L19.09 16.01L20.38 17.74Q20.69 18.16 20.32 18.52L18.52 20.32Q18.16 20.69 17.74 20.38L16.01 19.09L14.24 19.83L13.89 21.99Q13.81 22.5 13.3 22.5H10.7Q10.19 22.5 10.11 21.99L9.76 19.83L7.99 19.09L6.26 20.38Q5.84 20.69 5.48 20.32L3.68 18.52Q3.31 18.16 3.62 17.74L4.91 16.01L4.17 14.24L2.01 13.89Q1.5 13.81 1.5 13.3L1.5 10.7Q1.5 10.19 2.01 10.11L4.17 9.76L4.91 7.99L3.62 6.26Q3.31 5.84 3.68 5.48L5.48 3.68Q5.84 3.31 6.26 3.62L7.99 4.91L9.76 4.17L10.11 2.01Q10.19 1.5 10.7 1.5L13.3 1.5Q13.81 1.5 13.89 2.01L14.24 4.17L16.01 4.91L17.74 3.62Q18.16 3.31 18.52 3.68L20.32 5.48Q20.69 5.84 20.38 6.26L19.09 7.99ZM8.9 12C8.9 13.71 10.29 15.1 12 15.1C13.71 15.1 15.1 13.71 15.1 12C15.1 10.29 13.71 8.9 12 8.9C10.29 8.9 8.9 10.29 8.9 12Z";
/// The About icon: a circled i.
pub const INFO: &str = "M2 12C2 6.48 6.48 2 12 2C17.52 2 22 6.48 22 12C22 17.52 17.52 22 12 22C6.48 22 2 17.52 2 12ZM13.2 11Q13.2 9.8 12 9.8Q10.8 9.8 10.8 11V16.5Q10.8 17.7 12 17.7Q13.2 17.7 13.2 16.5ZM10.6 7.4C10.6 8.17 11.23 8.8 12 8.8C12.77 8.8 13.4 8.17 13.4 7.4C13.4 6.63 12.77 6 12 6C11.23 6 10.6 6.63 10.6 7.4Z";
/// Two chain links.
pub const LINK: &str = "M12.89 16.57Q12.94 16.62 12.99 16.67Q13.98 17.66 12.99 18.65L11.99 19.65Q10.41 21.23 8.17 21.23Q5.93 21.23 4.35 19.65Q2.77 18.07 2.77 15.83Q2.77 13.59 4.35 12.01L7.35 9.01Q8.91 7.45 11.11 7.43Q11.06 7.38 11.01 7.33Q10.02 6.34 11.01 5.35L12.01 4.35Q13.59 2.77 15.83 2.77Q18.07 2.77 19.65 4.35Q21.23 5.93 21.23 8.17Q21.23 10.41 19.65 11.99L16.65 14.99Q15.09 16.55 12.89 16.57ZM10.99 13.01Q11.75 13.77 12.83 13.77Q13.91 13.77 14.67 13.01L17.67 10.01Q19.51 8.17 17.67 6.33Q15.83 4.49 13.99 6.33L12.99 7.33Q12.82 7.5 12.64 7.62Q13.96 7.98 14.99 9.01Q15.98 10 14.99 10.99Q14 11.98 13.01 10.99Q12.25 10.23 11.17 10.23Q10.09 10.23 9.33 10.99L6.33 13.99Q4.49 15.83 6.33 17.67Q7.09 18.43 8.17 18.43Q9.25 18.43 10.01 17.67L11.01 16.67Q11.18 16.5 11.36 16.38Q10.04 16.02 9.01 14.99Q8.02 14 9.01 13.01Q10 12.02 10.99 13.01Z";

/// The external-link arrow: a shaft rising to the right under its head.
pub const ARROW_UP_RIGHT: &str = "M6.01 16.01 13.62 8.4H8Q6.6 8.4 6.6 7Q6.6 5.6 8 5.6H16.59Q17.07 5.4 17.55 5.67Q18.16 5.84 18.33 6.45Q18.48 6.72 18.48 7Q18.48 7.21 18.4 7.41V16Q18.4 17.4 17 17.4Q15.6 17.4 15.6 16V10.38L7.99 17.99Q7.49 18.48 7 18.48Q6.51 18.48 6.01 17.99Q5.02 17 6.01 16.01Z";

/// The edit icon: a pencil, the same drawing as [`EditIcon`], for an [`IconButton`](crate::IconButton)
/// that changes a setting.
pub const PENCIL: &str = "M4 20.8Q3.2 20.8 3.2 20V16Q3.2 15.67 3.43 15.43L11.97 6.9L17.1 12.03L8.57 20.57Q8.33 20.8 8 20.8ZM13.1 5.77 14.43 4.43Q15.5 3.37 17 3.37Q18.5 3.37 19.57 4.43Q22.13 7 19.57 9.57L18.23 10.9L13.1 5.77Z";

/// A fold's caret as a line to stroke, for `.collapse-caret-glyph`.
pub(crate) const FOLD_CARET_LINE: &str = "M15 5 8 12l7 7";
/// A menu's caret as a line to stroke, for `.nav-dropdown-caret-glyph`.
pub(crate) const MENU_CARET_LINE: &str = "M5 9l7 7 7-7";
/// [`ExternalArrow`]'s drawing as a line to stroke, for `.external-arrow`.
const EXTERNAL_ARROW_LINE: &str = "M7 17L17 7M8 7h9v9";

/// [`EyeIcon`]'s outline.
const EYE: &str = "M1.07 11.71Q2.11 9.79 3.97 7.88Q7.75 4 12 4Q16.25 4 20.03 7.88Q21.89 9.79 22.93 11.71L22.93 11.71Q23.08 12 22.93 12.29Q21.89 14.21 20.03 16.12Q16.25 20 12 20Q7.75 20 3.97 16.12Q2.11 14.21 1.07 12.29Q0.92 12 1.07 11.71ZM8 12C8 14.21 9.79 16 12 16C14.21 16 16 14.21 16 12C16 9.79 14.21 8 12 8C9.79 8 8 9.79 8 12ZM10.1 12C10.1 10.95 10.95 10.1 12 10.1C13.05 10.1 13.9 10.95 13.9 12C13.9 13.05 13.05 13.9 12 13.9C10.95 13.9 10.1 13.05 10.1 12Z";
/// [`CloneIcon`]'s outline.
const CLONE: &str = "M16.1 8.2H18Q19.16 8.2 19.98 9.02Q20.8 9.84 20.8 11V18Q20.8 19.16 19.98 19.98Q19.16 20.8 18 20.8H11Q8.2 20.8 8.2 18V16.1H6Q4.72 16.1 3.81 15.19Q2.9 14.28 2.9 13V6Q2.9 4.72 3.81 3.81Q4.72 2.9 6 2.9H13Q14.28 2.9 15.19 3.81Q16.1 4.72 16.1 6V8.2ZM11 8.2H13.9V6Q13.9 5.1 13 5.1H6Q5.1 5.1 5.1 6V13Q5.1 13.9 6 13.9H8.2V11Q8.2 9.84 9.02 9.02Q9.84 8.2 11 8.2Z";
/// [`ShareIcon`]'s outline.
const SHARE: &str = "M6 10.2H9.2V15Q9.2 17.8 12 17.8Q14.8 17.8 14.8 15V10.2H18Q19.8 10.2 19.8 12V20Q19.8 21.8 18 21.8H6Q4.2 21.8 4.2 20V12Q4.2 10.2 6 10.2ZM7.22 6.22 10.99 2.45Q11.15 2.07 11.57 1.95Q12 1.71 12.43 1.95Q12.85 2.07 13.01 2.45L16.78 6.22Q17.56 7 16.78 7.78Q16.39 8.17 16 8.17Q15.61 8.17 15.22 7.78L13.1 5.66V15Q13.1 16.1 12 16.1Q10.9 16.1 10.9 15V5.66L8.78 7.78Q8 8.56 7.22 7.78Q6.44 7 7.22 6.22Z";

/// One icon drawn from a single SVG path, one of the constants here or a host's own.
///
/// The path is a filled outline on the 24-unit grid: every shape closed, and a hole wound against
/// the shape around it. Nothing strokes it, so an open line drawn for a stroke fills as a wedge or
/// draws nothing.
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
            path { d: EXTERNAL_ARROW_LINE }
        }
    }
}

/// The details icon: an eye.
#[component]
pub fn EyeIcon() -> Element {
    rsx! {
        DockIcon { path: EYE }
    }
}

/// The edit icon: a pencil.
#[component]
pub fn EditIcon() -> Element {
    rsx! {
        DockIcon { path: PENCIL }
    }
}

/// The clone icon: two overlapping squares.
#[component]
pub fn CloneIcon() -> Element {
    rsx! {
        DockIcon { path: CLONE }
    }
}

/// The share icon: a box with an arrow rising out of it.
#[component]
pub fn ShareIcon() -> Element {
    rsx! {
        DockIcon { path: SHARE }
    }
}

/// The synergy icon: a solid lightning bolt.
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
