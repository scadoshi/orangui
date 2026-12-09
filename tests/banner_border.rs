//! A banner floats over the page in the toasts' corner, so it reads as floating chrome as a toast
//! does: a filled block with no outline.

const COMPONENTS: &str = include_str!("../assets/components.css");
const TOAST: &str = include_str!("../assets/toast.css");

/// The declarations of the first rule whose selector is exactly `selector`.
fn rule<'css>(sheet: &'css str, selector: &str) -> &'css str {
    let head = format!("\n{selector} {{");
    let (_, rest) = sheet
        .split_once(head.as_str())
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let (body, _) = rest
        .split_once('}')
        .unwrap_or_else(|| panic!("no end for {selector}"));
    body
}

#[test]
fn a_banner_and_a_toast_are_filled_with_no_outline() {
    for (name, body) in [
        (
            "toast",
            rule(TOAST, ".toast-container [role=\"alertdialog\"]"),
        ),
        ("banner", rule(COMPONENTS, ".banner")),
    ] {
        assert!(
            !body.contains("border:"),
            "a {name} has no outline: {body:?}"
        );
        assert!(body.contains("background:"), "a {name} is filled: {body:?}");
    }
}
