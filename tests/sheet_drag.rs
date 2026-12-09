//! A pulled sheet springs back once let go. The pull rides a class and a custom property, not an
//! inline `transform`: Dioxus keeps any inline property a new `style` value leaves out, so a
//! sheet whose style also carries its layer would keep the pull's transform after release.

#[test]
fn the_pull_writes_only_its_distance_inline() {
    let style = orangui::SheetDrag::style_for(40.0);
    assert_eq!(style, "--sheet-drag: 40px;");
    assert!(!style.contains("transform"), "{style}");
    assert!(!style.contains("transition"), "{style}");
}

#[test]
fn a_sheet_pulls_to_the_right_on_its_own_class() {
    assert_eq!(orangui::Pull::default(), orangui::Pull::Right);
    assert_eq!(orangui::Pull::Right.class(), " sheet-dragging-right");
    let css = orangui::COMPONENTS_CSS;
    let rule = ".bottom-sheet.sheet-dragging-right {";
    let at = css.find(rule).unwrap_or_else(|| panic!("no rule {rule}"));
    let body = css
        .get(at..)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    assert!(
        body.contains("transform: translateX(var(--sheet-drag, 0px)) !important;"),
        "{body}"
    );
    assert!(body.contains("transition: none !important;"), "{body}");
}

#[test]
fn a_drawer_on_the_left_pulls_to_the_left_on_its_own_class() {
    assert_eq!(orangui::Pull::Left.class(), " sheet-dragging-left");
    let css = orangui::COMPONENTS_CSS;
    let rule = ".bottom-sheet.sheet-dragging-left {";
    let at = css.find(rule).unwrap_or_else(|| panic!("no rule {rule}"));
    let body = css
        .get(at..)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    assert!(
        body.contains("transform: translateX(calc(-1 * var(--sheet-drag, 0px))) !important;"),
        "{body}"
    );
    assert!(body.contains("transition: none !important;"), "{body}");
}

#[test]
fn a_sheet_on_the_left_insets_and_slides_from_the_left() {
    let css = orangui::COMPONENTS_CSS;
    let rule = "\n.bottom-sheet.drawer-left {";
    let at = css.find(rule).unwrap_or_else(|| panic!("no rule {rule}"));
    let body = css
        .get(at..)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    for want in [
        "left: calc(env(safe-area-inset-left, 0px) + var(--space-3));",
        "right: auto;",
        "transform: translateX(calc(-100% - var(--space-4)));",
    ] {
        assert!(body.contains(want), "{want} in {body}");
    }
    assert!(
        css.contains("\n.bottom-sheet.drawer-left.show {\n    transform: none;"),
        "the shown left sheet rests in place"
    );
    assert!(
        css.contains("    .sheet-form-drawer > .bottom-sheet.drawer-left {\n        left: calc(env(safe-area-inset-left, 0px) + var(--sheet-edge, 1rem));\n        right: auto;"),
        "a wide drawer on the left keeps the page gutter"
    );
}
