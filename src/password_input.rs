//! A password field with a Show/Hide toggle, for any form that takes a
//! password. Styled by `assets/components.css`.

use dioxus::prelude::*;

use crate::typed_text::use_bound_text;

/// A password input whose Show/Hide toggle reveals what is typed. `class`
/// appends the host's own input classes; the host's label and error line sit
/// outside it. `name` and `autocomplete` go on the input as given, so a
/// password manager can tell a sign-in (`current-password`) from a new
/// password (`new-password`). `maxlength` caps what can be typed. `on_blur`
/// is called when the input loses focus.
#[component]
pub fn PasswordInput(
    mut value: Signal<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] autocomplete: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] maxlength: Option<usize>,
    #[props(default = false)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] on_blur: Option<EventHandler<FocusEvent>>,
) -> Element {
    let mut shown = use_signal(|| false);
    let text = use_bound_text(value);
    let input_class = match class {
        Some(class) => format!("{class} input-password"),
        None => "input-password".to_string(),
    };

    rsx! {
        div { class: "password-input-wrapper",
            input {
                class: "{input_class}",
                id,
                name,
                autocomplete,
                r#type: if shown() { "text" } else { "password" },
                placeholder,
                maxlength: maxlength.map(|n| n.to_string()),
                "value": "{text.opening}",
                disabled,
                autocapitalize: "none",
                autocorrect: "off",
                spellcheck: "false",
                "data-typed": "{text.mark}",
                oninput: move |event| text.typed(&event.value(), |typed| value.set(typed)),
                onblur: move |event| {
                    if let Some(on_blur) = on_blur {
                        on_blur.call(event);
                    }
                },
            }
            button {
                r#type: "button",
                class: "password-toggle-btn",
                aria_label: if shown() { "Hide password" } else { "Show password" },
                onclick: move |_| shown.toggle(),
                if shown() { "Hide" } else { "Show" }
            }
        }
    }
}
