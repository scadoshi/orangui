//! A sheet's body is the sheet's own panel color: no rule paints `.sheet-content`, so its title bar
//! and body read as one panel split only by the full-bleed rule under the title.

const COMPONENTS: &str = include_str!("../assets/components.css");
const APP: &str = include_str!("../assets/app.css");
const SITE: &str = include_str!("../assets/site.css");

#[test]
fn no_sheet_body_takes_a_fill_of_its_own() {
    for (name, sheet) in [("components", COMPONENTS), ("app", APP), ("site", SITE)] {
        for block in sheet.split('}') {
            let Some((selector, body)) = block.split_once('{') else {
                continue;
            };
            let paints = body.contains("background-color") || body.contains("background:");
            let last = selector.rsplit(',').map(str::trim);
            for one in last {
                let ends_on_body =
                    one.ends_with(".sheet-content") || one.ends_with(".sheet-content)");
                assert!(
                    !(paints && ends_on_body),
                    "{name}.css paints a sheet body: {one}"
                );
            }
        }
    }
}
