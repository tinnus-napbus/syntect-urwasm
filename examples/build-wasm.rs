use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn target_directory(root: &Path) -> PathBuf {
    match env::var_os("CARGO_TARGET_DIR") {
        Some(directory) => {
            let directory = PathBuf::from(directory);
            if directory.is_absolute() {
                directory
            } else {
                root.join(directory)
            }
        }
        None => root.join("target"),
    }
}

fn main() {
    let mode = env::args().nth(1).unwrap_or_default();
    if mode != "--write" && mode != "--check" {
        panic!("expected --write or --check");
    }

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(&root)
        .args([
            "build",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--lib",
        ])
        .status()
        .expect("run cargo build");
    assert!(status.success(), "WASM release build failed");

    let built = target_directory(&root).join("wasm32-unknown-unknown/release/syntect_urwasm.wasm");
    let embedded = root.join("desk/lib/syntect/syntect.wasm");

    if mode == "--write" {
        fs::copy(&built, &embedded).expect("copy embedded WASM");
    } else {
        let built = fs::read(built).expect("read built WASM");
        let embedded = fs::read(embedded).expect("read embedded WASM");
        assert_eq!(
            embedded, built,
            "desk/lib/syntect/syntect.wasm needs regeneration"
        );
    }
}
