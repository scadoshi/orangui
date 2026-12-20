//! The app screen header, for the apps. Styled by `assets/app.css`.

use dioxus::prelude::*;

use crate::{Button, ButtonVariant};

/// A centered screen title, the screen's one heading, with a button at each corner: `leading` on the
/// left (the app's own help or about button, carrying the
/// `page-header-support` class), and a faded "?" on the right when
/// `on_hint` is given.
///
/// The hint dialog stays the screen's; `on_hint` only opens it. Without one
/// the corner stays empty rather than offering a dialog with nothing in it.
///
/// `trailing` is the host's own button or buttons at the right end, such as a
/// menu square. With it, the right corner becomes one `page-header-trailing`
/// row holding the "?" first and then `trailing`. Without it the header renders
/// exactly as a header with no slot.
#[component]
pub fn PageHeader(
    title: String,
    /// The left corner. The host's button, so what it opens stays the host's.
    leading: Element,
    #[props(default)] on_hint: Option<Callback<()>>,
    /// The right end after the "?". The host's buttons, so what they open stay the host's.
    #[props(default)]
    trailing: Option<Element>,
) -> Element {
    let hint = move || {
        on_hint.map(|open| {
            rsx! {
                Button {
                    variant: ButtonVariant::Action,
                    class: "page-header-corner",
                    onclick: move |_| open.call(()),
                    "?"
                }
            }
        })
    };
    rsx! {
        header { class: "page-header",
            {leading}
            h1 { "{title}" }
            if let Some(trailing) = trailing {
                div { class: "page-header-trailing",
                    {hint()}
                    {trailing}
                }
            } else {
                {hint()}
            }
        }
    }
}
