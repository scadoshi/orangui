//! A labeled form field: the label with an optional "?", the input, and an
//! optional error line under it. Styled by `assets/app.css`.

use dioxus::prelude::*;

use crate::typed_text::use_bound_text;
use crate::{ClearWrap, InfoButton, PasswordInput};

/// A form label, with a "?" beside it when `on_info` is given. The label
/// and the "?" are centered together, with a little more room below them
/// than a bare label gets, since the "?" stands taller than the text.
/// `for_id` ties it to its input.
///
/// [`TextInput`] draws one; a field the kit has no input for, such as a row
/// of chips, puts one above it.
#[component]
pub fn FieldLabel(
    label: String,
    #[props(default)] for_id: Option<String>,
    #[props(default)] on_info: Option<EventHandler<MouseEvent>>,
) -> Element {
    match on_info {
        Some(onclick) => rsx! {
            div { class: "label-hint",
                span { class: "label-hint-anchor",
                    label { class: "label", r#for: for_id, "{label}" }
                    InfoButton { onclick }
                }
            }
        },
        None => rsx! {
            label { class: "label", r#for: for_id, "{label}" }
        },
    }
}

/// A labeled text field bound to `value`. What is typed stays in the input
/// however far the host's draws run behind; it is written again only when
/// `value` moves another way.
///
/// - `label` draws a [`FieldLabel`] above the input, with a "?" when
///   `on_info` is given. What the "?" opens stays the host's.
/// - `input_type` is the input's `type`, `text` by default. `password` draws
///   a [`PasswordInput`] with its Show/Hide toggle instead.
/// - `error` marks the input with `input-error` and puts the message under
///   it in a `message-error` line.
/// - `filter` maps each typed value before it is stored, such as keeping
///   only the digits of an amount. The caret stays by the characters it
///   keeps.
/// - `name` and `autocomplete` go on the input as given, for browsers and
///   password managers: `username`, `email`, `current-password`,
///   `new-password`.
/// - `on_blur` is called when the input loses focus, so a form can hold a
///   field's error line until the user has left the field.
/// - `on_clear` puts a `×` beside the input's right end while it holds
///   text ([`ClearWrap`]); the tap empties `value` and then calls it.
///
/// Autocapitalize, autocorrect and spellcheck are off: a field here holds a
/// name, an email or an amount, which the keyboard's fixes only get wrong.
#[component]
pub fn TextInput(
    value: Signal<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] autocomplete: Option<String>,
    #[props(default)] label: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] input_type: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default)] on_info: Option<EventHandler<MouseEvent>>,
    /// The keyboard to bring up, such as `numeric`, for a field typed as
    /// text.
    #[props(default)]
    inputmode: Option<String>,
    #[props(default)] maxlength: Option<usize>,
    #[props(default)] filter: Option<Callback<String, String>>,
    #[props(default = false)] disabled: bool,
    #[props(default)] on_clear: Option<EventHandler<()>>,
    #[props(default)] on_blur: Option<EventHandler<FocusEvent>>,
) -> Element {
    let input_type = input_type.unwrap_or_else(|| "text".to_string());
    let class = input_class(error.is_some());
    let for_id = id.clone();

    let field = rsx! {
        if input_type == "password" {
            PasswordInput {
                value,
                id,
                name,
                autocomplete,
                placeholder,
                maxlength,
                disabled,
                class: class.to_string(),
                on_blur,
            }
        } else {
            TextBox {
                value,
                id,
                name,
                autocomplete,
                input_type,
                placeholder,
                inputmode,
                maxlength,
                filter,
                disabled,
                class,
                on_blur,
            }
        }
    };
    rsx! {
        if let Some(label) = label {
            FieldLabel { label, for_id, on_info }
        }
        if let Some(on_clear) = on_clear {
            ClearWrap {
                filled: !value.read().is_empty(),
                on_clear: move |()| {
                    value.set(String::new());
                    on_clear.call(());
                },
                {field}
            }
        } else {
            {field}
        }
        if let Some(error) = error {
            div { class: "message-error", "{error}" }
        }
    }
}

/// [`TextInput`]'s own input, for every type but `password`.
#[component]
fn TextBox(
    mut value: Signal<String>,
    id: Option<String>,
    name: Option<String>,
    autocomplete: Option<String>,
    input_type: String,
    placeholder: Option<String>,
    inputmode: Option<String>,
    maxlength: Option<usize>,
    filter: Option<Callback<String, String>>,
    disabled: bool,
    class: &'static str,
    on_blur: Option<EventHandler<FocusEvent>>,
) -> Element {
    let text = use_bound_text(value);
    rsx! {
        input {
            class,
            id,
            name,
            autocomplete,
            r#type: "{input_type}",
            placeholder,
            inputmode,
            maxlength: maxlength.map(|n| n.to_string()),
            "value": "{text.opening}",
            disabled,
            autocapitalize: "none",
            autocorrect: "off",
            spellcheck: "false",
            "data-typed": "{text.mark}",
            oninput: move |event| {
                text.typed(&event.value(), |typed| {
                    value.set(match filter {
                        Some(filter) => filter.call(typed),
                        None => typed,
                    });
                });
            },
            onblur: move |event| {
                if let Some(on_blur) = on_blur {
                    on_blur.call(event);
                }
            },
        }
    }
}

/// The input's classes: `input`, plus `input-error` while it shows an error.
fn input_class(is_error: bool) -> &'static str {
    if is_error {
        "input input-error"
    } else {
        "input"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn input_class_marks_an_error() {
        assert_eq!(input_class(false), "input");
        assert_eq!(input_class(true), "input input-error");
    }

    #[test]
    fn a_plain_field_has_its_label_and_no_hint() {
        fn app() -> Element {
            let value = use_signal(|| "ada".to_string());
            rsx! {
                TextInput { value, id: "name", label: "Name", maxlength: 40usize }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<label class="label" for="name">Name</label>"#));
        assert!(!html.contains("label-hint"));
        assert!(!html.contains("info-button"));
        assert!(html.contains(r#"class="input""#));
        assert!(html.contains(r#"type="text""#));
        assert!(html.contains(r#"maxlength="40""#));
        assert!(html.contains(r#"value="ada""#));
        assert!(html.contains(r#"spellcheck="false""#));
        assert!(!html.contains("message-error"));
    }

    #[test]
    fn on_info_puts_a_hint_beside_the_label() {
        fn app() -> Element {
            let value = use_signal(String::new);
            rsx! {
                TextInput { value, label: "Goal", on_info: move |_| {} }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="label-hint"><span class="label-hint-anchor"><label class="label">Goal</label><button class="info-button""#));
    }

    #[test]
    fn an_error_marks_the_input_and_shows_under_it() {
        fn app() -> Element {
            let value = use_signal(String::new);
            rsx! {
                TextInput { value, error: "Required" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="input input-error""#));
        assert!(html.contains(r#"<div class="message-error">Required</div>"#));
    }

    #[test]
    fn a_password_field_takes_the_toggle() {
        fn app() -> Element {
            let value = use_signal(String::new);
            rsx! {
                TextInput { value, input_type: "password", error: "Too short" }
            }
        }
        let html = render(app);
        assert!(html.contains("password-input-wrapper"));
        assert!(html.contains(r#"class="input input-error input-password""#));
        assert!(html.contains(r#"type="password""#));
        assert!(html.contains("password-toggle-btn"));
    }

    #[test]
    fn name_and_autocomplete_reach_the_input() {
        fn app() -> Element {
            let user = use_signal(String::new);
            let password = use_signal(String::new);
            rsx! {
                TextInput { value: user, name: "username", autocomplete: "username" }
                TextInput {
                    value: password,
                    input_type: "password",
                    name: "password",
                    autocomplete: "current-password",
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains(r#"name="username" autocomplete="username""#),
            "{html}"
        );
        assert!(
            html.contains(r#"name="password" autocomplete="current-password""#),
            "{html}"
        );
    }

    #[test]
    fn a_password_field_takes_its_maxlength() {
        fn app() -> Element {
            let value = use_signal(String::new);
            rsx! {
                TextInput { value, input_type: "password", maxlength: 128usize }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"maxlength="128""#), "{html}");
        assert!(html.contains(r#"type="password""#), "{html}");
    }

    #[test]
    fn a_field_without_hints_has_no_name_or_autocomplete() {
        fn app() -> Element {
            let value = use_signal(String::new);
            rsx! {
                TextInput { value }
            }
        }
        let html = render(app);
        assert!(!html.contains("name="), "{html}");
        assert!(!html.contains("autocomplete="), "{html}");
    }
}
