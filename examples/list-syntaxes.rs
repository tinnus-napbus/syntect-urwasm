use syntect::parsing::SyntaxSet;

fn main() {
    let built_in = two_face::syntax::extra_newlines();
    let hoon: SyntaxSet =
        syntect::dumps::from_uncompressed_data(include_bytes!("../assets/hoon.packdump"))
            .expect("valid Hoon syntax dump");
    let mut syntaxes: Vec<_> = built_in.syntaxes().iter().chain(hoon.syntaxes()).collect();
    syntaxes.sort_by_key(|syntax| syntax.name.to_lowercase());

    for syntax in syntaxes {
        println!("{}\t{}", syntax.name, syntax.file_extensions.join(", "));
    }
}
