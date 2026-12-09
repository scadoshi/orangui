//! A leaving toast's copy sits in the live toasts' own stacking context, beside their container,
//! so a host whose app shell isolates its layers can't lift it over them, and always behind every
//! live toast, so the toasts closing up over its space pass over it as it drifts away.

const LEAVE: &str = include_str!("../assets/toast-leave.js");

#[test]
fn the_copy_sits_beside_the_live_toasts_not_on_the_page() {
    assert!(
        LEAVE.contains("container.after(holder);"),
        "beside the container, in its stacking context: {LEAVE}"
    );
    assert!(
        !LEAVE.contains("document.body.appendChild(holder)"),
        "not on the page, over an isolated app shell"
    );
    assert!(
        LEAVE.contains("holder.getBoundingClientRect()"),
        "corrects its place under a transformed parent: {LEAVE}"
    );
}

#[test]
fn the_copy_always_goes_behind_the_live_toasts() {
    let toasts = include_str!("../assets/toast.css");
    assert!(toasts.contains("z-index: 9999;"), "the live stack's layer");
    assert!(LEAVE.contains("z-index: 9998;"), "{LEAVE}");
    assert!(!LEAVE.contains("10000"), "never in front: {LEAVE}");
}
