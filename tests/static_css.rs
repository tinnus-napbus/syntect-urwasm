#[allow(dead_code)]
#[path = "../examples/generate-css.rs"]
mod generator;

use two_face::theme::EmbeddedThemeName;

#[test]
fn tracked_stylesheet_matches_fixed_themes() {
    let themes = two_face::theme::extra();
    let expected = generator::stylesheet(
        themes.get(EmbeddedThemeName::CatppuccinLatte),
        themes.get(EmbeddedThemeName::CatppuccinMocha),
    );

    assert_eq!(include_str!("../desk/lib/syntect/syntect.css"), expected);
}
