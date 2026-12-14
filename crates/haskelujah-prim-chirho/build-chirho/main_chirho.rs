// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Build-time entry to the primitive interfaces workflow. No host GHC,
//! generated Haskell binary, include path or network access is needed.
#![forbid(unsafe_code)]

mod emit_chirho;
mod families_chirho;
mod grammar_chirho;
mod interfaces_chirho;
mod wrappers_chirho;

use haskelujah_cpp_chirho::{ConfigChirho, preprocess_chirho};
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=vendor-chirho/ghc-9.14.1/primops.txt.pp");
    println!("cargo:rerun-if-changed=build-chirho");
    let config_chirho = ConfigChirho {
        macro_options_chirho: &[],
        forced_includes_chirho: &[],
        resolver_chirho: &|_: &str, _: bool, _: &str| None,
        limits_chirho: Default::default(),
    };
    let text_chirho = preprocess_chirho(
        "primops.txt.pp",
        include_str!("../vendor-chirho/ghc-9.14.1/primops.txt.pp"),
        &config_chirho,
    )
    .expect("preprocess the vendored GHC 9.14.1 primop input");
    let declarations_chirho = grammar_chirho::parse_chirho(&text_chirho);
    let generated_chirho = emit_chirho::emit_chirho(&declarations_chirho);
    let wrappers_chirho = wrappers_chirho::source_chirho(&declarations_chirho.operations_chirho);
    let directory_chirho =
        PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    for (name_chirho, contents_chirho) in [
        ("declarations_chirho.rs", generated_chirho),
        ("PrimopWrappers.hs", wrappers_chirho),
    ] {
        std::fs::write(directory_chirho.join(name_chirho), contents_chirho)
            .expect("write primitive interfaces");
    }
}
