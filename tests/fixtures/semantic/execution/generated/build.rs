use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    fs::write(root.join("build-executed"), "build script ran\n").unwrap();
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(output.join("built.rs"), "pub struct BuildGenerated;\n").unwrap();
    println!("cargo:rerun-if-changed=build.rs");
}
