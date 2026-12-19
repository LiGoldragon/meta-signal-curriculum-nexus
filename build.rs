//! The wire contract is generated from ethos/signal.ethos by ethos-zero; the
//! committed src/generated/signal.rs must equal fresh generation.

use ethos_zero::{Actualizing, File, Generating, Potential};

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let source_path = "ethos/signal.ethos";
    let generated_path = "src/generated/signal.rs";
    println!("cargo:rerun-if-changed={source_path}");
    println!("cargo:rerun-if-changed={generated_path}");
    let source = std::fs::read_to_string(root.join(source_path)).expect("source");
    let file = Potential::<File>::from(source)
        .actualize()
        .unwrap_or_else(|_| panic!("read {source_path}"));
    let generated = file
        .generate()
        .unwrap_or_else(|_| panic!("generate {source_path}"));
    assert_eq!(
        generated.rust,
        std::fs::read_to_string(root.join(generated_path)).expect("generated"),
        "{generated_path} is stale; regenerate it from {source_path}"
    );
}
