//! A banner floats over the page in the toasts' corner, so it takes the strong border that
//! panels and toasts take, `--border-primary`.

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
fn a_banner_takes_the_toast_s_strong_border() {
    let strong = "border: 1px solid var(--border-primary);";
    assert!(
        rule(TOAST, ".toast-container [role=\"alertdialog\"]").contains(strong),
        "a toast's border is the strong one"
    );
    assert!(
        rule(COMPONENTS, ".banner").contains(strong),
        "a banner's border matches a toast's"
    );
}
