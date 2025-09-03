use std::env;
use std::path::PathBuf;

fn main() {
    // Get the crate directory
    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    // Configure cbindgen to generate C bindings
    let mut config: cbindgen::Config = Default::default();
    config.language = cbindgen::Language::C;

    // Generate the bindings and write them to the crate directory (root of the project)
    let bindings_path = PathBuf::from(crate_dir.clone()).join("bindings.h");

    if let Err(e) = cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
        .map(|bindings| bindings.write_to_file(&bindings_path))
    {
        panic!("Unable to generate bindings: {:?}", e);
    }

    // Ensure the build script is re-run if any of these files change
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/lib.rs");
}

