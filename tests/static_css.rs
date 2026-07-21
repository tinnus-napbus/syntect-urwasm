#[allow(dead_code)]
#[path = "../examples/generate-css.rs"]
mod generator;

use two_face::theme::EmbeddedThemeName;

#[test]
fn tracked_stylesheet_matches_fixed_themes() {
    let themes = two_face::theme::extra();
    let light = themes.get(EmbeddedThemeName::CatppuccinLatte);
    let dark = themes.get(EmbeddedThemeName::CatppuccinMocha);

    assert_eq!(
        include_str!("../desk/lib/syntect/syntect.css"),
        generator::stylesheet(light, dark)
    );
    assert_eq!(
        include_str!("../desk/lib/syntect/syntect-light.css"),
        generator::light_stylesheet(light)
    );
    assert_eq!(
        include_str!("../desk/lib/syntect/syntect-dark.css"),
        generator::dark_stylesheet(dark)
    );
}
