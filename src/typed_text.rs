//! The text of a box the user types in, held by the box and followed by its page.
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

/// One box's text, from [`use_typed_text`], whose page reads it with `F`.
///
/// The box draws [`opening`](Self::opening) as its value and [`mark`](Self::mark) as its
/// `data-typed`, and hands each input event's text to [`typed`](Self::typed).
#[derive(Debug, Clone)]
pub struct TypedText<F> {
    /// The page's text when the box mounted. The box draws it as a quoted `"value"`, which Dioxus
    /// writes only when it changes, and it never does. An unquoted `value` is written on every
    /// draw.
    pub opening: String,
    /// The box's `data-typed`, one of its own in the app, by which a script finds it.
    pub mark: u64,
    page: F,
    /// The text the box holds, as far as its events have said.
    held: Signal<String>,
}

/// Holds the text of a box you draw yourself, for one [`TextInput`](crate::TextInput) doesn't
/// cover.
///
/// `page` reads the text the page keeps for the box. No draw writes the box again, so a slow draw
/// never takes letters out of a fast burst. When the page's text moves another way than typing, a
/// script writes it to the box.
///
/// Call it in the component that draws the box, so a box that mounts again opens on the page's
/// text as it stands then. `page` reads the same signals for as long as the box is mounted.
///
/// # Examples
///
/// A box the page keeps the digits of:
///
/// ```
/// use dioxus::prelude::*;
/// use orangui::use_typed_text;
///
/// #[component]
/// fn Year(mut year: Signal<String>) -> Element {
///     let text = use_typed_text(move || year.read().clone());
///     rsx! {
///         input {
///             "value": "{text.opening}",
///             "data-typed": "{text.mark}",
///             oninput: move |event| {
///                 text.typed(&event.value(), |typed| {
///                     year.set(typed.chars().filter(char::is_ascii_digit).collect());
///                 });
///             },
///         }
///     }
/// }
/// ```
pub fn use_typed_text<F: Fn() -> String + Copy + 'static>(page: F) -> TypedText<F> {
    use_text_of(page, &())
}

/// [`use_typed_text`] for a box bound to `value`, which may be another signal on a later draw.
pub(crate) fn use_bound_text(
    value: Signal<String>,
) -> TypedText<impl Fn() -> String + Copy + 'static> {
    use_text_of(move || value.read().clone(), &value)
}

/// [`use_typed_text`] whose `page` reads other signals once `source` changes.
fn use_text_of<F, S>(page: F, source: &S) -> TypedText<F>
where
    F: Fn() -> String + Copy + 'static,
    S: PartialEq + Clone + 'static,
{
    let opening = use_hook(page);
    let mark = use_hook(|| NEXT_MARK.fetch_add(1, Ordering::Relaxed));
    let mut held = use_signal(|| opening.clone());
    use_effect(use_reactive((source,), move |_| {
        let text = page();
        if *held.peek() != text {
            document::eval(&write_js(mark, None, &text));
            held.set(text);
        }
    }));
    TypedText {
        opening,
        mark,
        page,
        held,
    }
}

impl<F: Fn() -> String> TypedText<F> {
    /// Hands `typed`, the box's text after a key, to `keep`, which stores it on the page, changed
    /// or not.
    ///
    /// Text the page changed goes back in the box, unless newer keys are already there, whose own
    /// event brings the page to them. The caret stays by the characters the page kept: right after
    /// the last one before it, so a letter refused in the middle of a number leaves the caret where
    /// it was. Past about a thousand characters it goes to the end.
    pub fn typed(&self, typed: &str, keep: impl FnOnce(String)) {
        let mut held = self.held;
        keep(typed.to_owned());
        let kept = (self.page)();
        if kept != typed {
            document::eval(&filter_js(self.mark, typed, &kept));
        }
        held.set(kept);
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
///
/// Text refused whole is deleted as a key would delete it: iOS drops the keys that come right after
/// a script writes an empty text over the box being typed in. The delete sends the box an input
/// event of its own at once, so it waits for the page to be done with this one: a browser runs the
/// script inside the event that asked for it.
fn filter_js(mark: u64, typed: &str, kept: &str) -> String {
    if kept.is_empty() {
        return format!(
            "setTimeout(() => {{ const typed = document.querySelector('[data-typed=\"{mark}\"]'); if (typed && typed === document.activeElement && typed.value === {}) {{ typed.select(); document.execCommand('delete'); }} {} }});",
            js_str(typed),
            write_js(mark, Some(typed), kept)
        );
    }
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

    /// Deleting sends an input event at once, which panics Dioxus inside the event that asked.
    #[test]
    fn text_refused_whole_is_deleted_after_its_event() {
        let js = filter_js(3, "x", "");
        assert!(js.starts_with("setTimeout(() => {"), "{js}");
        assert!(js.ends_with("});"), "{js}");
    }
}
