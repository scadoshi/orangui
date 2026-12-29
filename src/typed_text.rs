//! The text of a box the user types in, held by the box and followed by its signal.
//!
//! Dioxus writes a bound `value` back to the box on every draw. An app's draws run behind its
//! keyboard, so a fast typist's box gets older text back and the keys since are lost. A field
//! here draws its text once and writes it again only when it moves another way than typing: a
//! `×`, a form that resets, a filter that changes what was typed.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::caret_places::caret_places;
use crate::js_str::js_str;

/// The number the next box is marked with, so a script finds its own box.
static NEXT_MARK: AtomicU64 = AtomicU64::new(0);

/// One box's text. The box draws `opening` as a quoted `"value"`, which Dioxus writes only when
/// it changes, takes `mark` as its `data-typed`, and hands each input event to [`Self::typed`].
#[derive(Clone)]
pub(crate) struct TypedText {
    pub(crate) opening: String,
    pub(crate) mark: u64,
    value: Signal<String>,
    /// The text the box holds, as far as its events have said.
    held: Signal<String>,
}

/// Holds the text of a box bound to `value`, and writes the box when `value` moves another way
/// than typing.
pub(crate) fn use_typed_text(value: Signal<String>) -> TypedText {
    let opening = use_hook(|| value.peek().clone());
    let mark = use_hook(|| NEXT_MARK.fetch_add(1, Ordering::Relaxed));
    let mut held = use_signal(|| opening.clone());
    use_effect(use_reactive((&value,), move |(value,)| {
        let text = value();
        if *held.peek() != text {
            document::eval(&write_js(mark, None, &text));
            held.set(text);
        }
    }));
    TypedText {
        opening,
        mark,
        value,
        held,
    }
}

impl TypedText {
    /// Stores `typed`, the box's text after a key, as `filter` leaves it. Text the filter changed
    /// goes back in the box unless newer keys are already there, whose own event brings the
    /// filter to them. The caret stays by the characters the filter kept.
    pub(crate) fn typed(&self, typed: &str, filter: Option<Callback<String, String>>) {
        let (mut value, mut held) = (self.value, self.held);
        let kept = match filter {
            Some(filter) => filter.call(typed.to_owned()),
            None => typed.to_owned(),
        };
        if kept != typed {
            document::eval(&filter_js(self.mark, typed, &kept));
        }
        held.set(kept.clone());
        value.set(kept);
    }
}

/// Puts `text` in the box marked `mark`, only over `from` when it is given.
fn write_js(mark: u64, from: Option<&str>, text: &str) -> String {
    let text = js_str(text);
    let over = from.map_or_else(
        || format!("box.value !== {text}"),
        |from| format!("box.value === {}", js_str(from)),
    );
    format!(
        "const box = document.querySelector('[data-typed=\"{mark}\"]'); if (box && {over}) box.value = {text};"
    )
}

/// Puts `kept`, which a filter made of `typed`, over it in the box marked `mark`. A write sends
/// the caret to the end, so the box the user is in gets it back at its place in [`caret_places`].
fn filter_js(mark: u64, typed: &str, kept: &str) -> String {
    let places: Vec<String> = caret_places(typed, kept)
        .iter()
        .map(ToString::to_string)
        .collect();
    format!(
        "const caret = ((box) => box && box === document.activeElement && box.value === {} ? box.selectionStart : null)(document.querySelector('[data-typed=\"{mark}\"]')); {} const place = [{}][caret]; if (place !== undefined) box.setSelectionRange(place, place);",
        js_str(typed),
        write_js(mark, Some(typed), kept),
        places.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filters_text_goes_only_over_what_it_was_given() {
        assert_eq!(
            write_js(3, Some("1234"), "1,234"),
            r#"const box = document.querySelector('[data-typed="3"]'); if (box && box.value === "1234") box.value = "1,234";"#
        );
    }

    #[test]
    fn other_text_goes_over_anything_and_cannot_leave_its_quotes() {
        assert_eq!(
            write_js(3, None, r#"a"b"#),
            r#"const box = document.querySelector('[data-typed="3"]'); if (box && box.value !== "a\"b") box.value = "a\"b";"#
        );
    }
}
