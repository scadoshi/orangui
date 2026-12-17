//! A field's clear × sits outside the field's box, immediately to its right, never inside it: the
//! clear wrap puts it in a column of its own, and no sheet orangui ships lays a clear over its
//! field, pins it inside the field's cell or pads the field to make room for it. zwipe holds its
//! own sheets with the same check.

#[path = "support/clear_outside.rs"]
mod clear_outside;

/// Every sheet orangui ships.
const SHEETS: [(&str, &str); 8] = [
    ("app.css", include_str!("../assets/app.css")),
    ("components.css", include_str!("../assets/components.css")),
    ("dialog.css", include_str!("../assets/dialog.css")),
    ("nav_fold.css", include_str!("../assets/nav_fold.css")),
    ("screen.css", include_str!("../assets/screen.css")),
    ("site.css", include_str!("../assets/site.css")),
    ("themes.css", include_str!("../assets/themes.css")),
    ("toast.css", include_str!("../assets/toast.css")),
];

#[test]
fn every_field_clear_sits_outside_its_box() {
    for (sheet, css) in SHEETS {
        assert!(
            !css.trim().is_empty(),
            "{sheet} is empty, so the check would pass on nothing"
        );
    }
    clear_outside::check(&clear_outside::misses(&SHEETS));
}

#[test]
fn the_wrap_gives_the_clear_its_own_column() {
    let off = clear_outside::kit_layout_misses(include_str!("../assets/components.css"));
    assert!(off.is_empty(), "{}", off.join("\n"));
}

#[test]
fn the_check_catches_a_clear_inside_its_field() {
    clear_outside::catches_planted_clears();
}
