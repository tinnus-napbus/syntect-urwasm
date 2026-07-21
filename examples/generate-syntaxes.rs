use std::env;
use std::fs;
use std::path::PathBuf;

use syntect::parsing::SyntaxSetBuilder;

pub fn syntax_dump() -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut builder = SyntaxSetBuilder::new();
    builder
        .add_from_folder(root.join("assets"), true)
        .expect("load custom syntaxes");
    bincode::serialize(&builder.build()).expect("serialize custom syntaxes")
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("assets/hoon.packdump");
    let dump = syntax_dump();

    match env::args().nth(1).as_deref() {
        Some("--write") => fs::write(path, dump).expect("write syntax dump"),
        Some("--check") => {
            let existing = fs::read(path).expect("read syntax dump");
            assert_eq!(existing, dump, "assets/hoon.packdump needs regeneration");
        }
        _ => panic!("expected --write or --check"),
    }
}
