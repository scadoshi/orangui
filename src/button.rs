//! Shared button component.
//!
//! The single source for a host's push buttons (the full-width form/dialog
//! `.btn`, the compact bar `.btn-action`, and the small `.btn-xs`) so every
//! button looks and behaves the same in every host. Every button is filled:
//! the neutral gray unless it is the screen's one primary action (`primary`,
//! the accent) or destructive (`danger`, the red). Styling lives in
//! `assets/components.css`.

use dioxus::prelude::*;

/// Which button style to render.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// Full-width form/dialog button (`.btn`). The name is its size; its fill is the gray unless
    /// the button is `primary`.
    #[default]
    Primary,
    /// Small inline button (`.btn-xs`).
    Small,
    /// Compact action-bar button (`.btn-action`).
    Action,
}

impl ButtonVariant {
    /// Base CSS class for the variant.
    fn base_class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "btn",
            ButtonVariant::Small => "btn-xs",
            ButtonVariant::Action => "btn-action",
        }
    }

    /// Danger modifier class for the variant (destructive actions).
    fn danger_class(self) -> &'static str {
        match self {
            ButtonVariant::Action => "btn-action-danger",
            // `.btn` and `.btn-xs` share the same danger treatment.
            ButtonVariant::Primary | ButtonVariant::Small => "btn-danger",
        }
    }
}

/// A push button.
///
/// `variant` picks the size, `primary` marks the one action a screen or form
/// exists for (Save, Log in) with `.btn-primary`, `danger` the red for a
/// destructive one, and `disabled` grays it out. Every other button is the
/// neutral gray, the primary one included: the accent fill means selected. `class` appends extra classes (e.g. an animation
/// or a one-off layout modifier) and `style` covers the rare inline-styled
/// site. Both keep the handful of special call sites migratable without a new
/// prop each.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default = false)] primary: bool,
    #[props(default = false)] danger: bool,
    #[props(default = false)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] style: Option<String>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    let mut full = String::from(variant.base_class());
    if primary && !danger {
        full.push_str(" btn-primary");
    }
    if danger {
        full.push(' ');
        full.push_str(variant.danger_class());
    }
    if let Some(extra) = &class {
        full.push(' ');
        full.push_str(extra);
    }

    rsx! {
        button {
            class: "{full}",
            disabled,
            style: style.unwrap_or_default(),
            onclick: move |evt| onclick.call(evt),
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(primary: bool, danger: bool) -> String {
        let mut dom = VirtualDom::new_with_props(
            |(primary, danger): (bool, bool)| {
                rsx! {
                    Button { primary, danger, onclick: |_| {}, "Go" }
                }
            },
            (primary, danger),
        );
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_button_is_gray_unless_marked_primary_or_danger() {
        assert!(render(false, false).contains(r#"class="btn""#));
        assert!(render(true, false).contains(r#"class="btn btn-primary""#));
        assert!(render(false, true).contains(r#"class="btn btn-danger""#));
        assert!(
            render(true, true).contains(r#"class="btn btn-danger""#),
            "a destructive button is red even when it is the primary action"
        );
    }
}
