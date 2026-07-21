#[allow(dead_code)]
#[path = "../examples/generate-syntaxes.rs"]
mod generator;

#[test]
fn tracked_hoon_dump_matches_source_grammar() {
    assert_eq!(
        include_bytes!("../assets/hoon.packdump").as_slice(),
        generator::syntax_dump()
    );
}
