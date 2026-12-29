//! The numbers behind the backdrop's field of shaded cells and how it rains in.
//!
//! orangui draws the field in `grid-cells.js`, and a test there holds the
//! script to these constants.

/// How far apart the rows land, in milliseconds.
pub const RAIN_STEP_MS: u32 = 18;
/// The scatter of landing times inside a row, in milliseconds: each cell
/// lands up to this much after its row.
pub const JITTER_MS: u32 = 160;
/// How long one cell takes to fall, in milliseconds.
pub const DROP_MS: u32 = 350;
/// How far a cell falls, in cells.
pub const DROP_CELLS: u32 = 3;
/// The cells' opacities over the theme's text color, lightest first.
pub const SHADES: [f64; 5] = [0.015, 0.03, 0.05, 0.075, 0.1];
/// The seed every field starts from.
pub const SEED: u32 = 0x9e37_79b9;
/// A cell's side when the host sets no `--grid-size`, in CSS pixels.
pub const CELL_PX: u32 = 28;
