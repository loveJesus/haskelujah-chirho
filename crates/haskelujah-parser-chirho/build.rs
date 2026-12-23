// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Turns the grammar files of `src/ghc_chirho/grammar_chirho/` into a parser: LALR(1)
//! tables and one Rust function for each production. A grammar with a conflict does not
//! build, as GHC's own (`%expect 0`) does not.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (making the parser)

#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

#[path = "build_chirho/automaton_chirho.rs"]
mod automaton_chirho;
#[path = "build_chirho/emit_chirho.rs"]
mod emit_chirho;
#[path = "build_chirho/grammar_chirho.rs"]
mod grammar_chirho;

use std::path::PathBuf;
use std::{env, fs};

const GRAMMAR_CHIRHO: &str = "src/ghc_chirho/grammar_chirho";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build_chirho");
    println!("cargo::rerun-if-changed={GRAMMAR_CHIRHO}");
    if let Err(message_chirho) = generate_chirho() {
        for line_chirho in message_chirho.lines() {
            println!("cargo::error={line_chirho}");
        }
        std::process::exit(1);
    }
}

fn generate_chirho() -> Result<(), String> {
    let mut paths_chirho: Vec<PathBuf> = fs::read_dir(GRAMMAR_CHIRHO)
        .map_err(|error_chirho| error_chirho.to_string())?
        .filter_map(|entry_chirho| Some(entry_chirho.ok()?.path()))
        .filter(|path_chirho| {
            path_chirho
                .extension()
                .is_some_and(|kind_chirho| kind_chirho == "y")
        })
        .collect();
    paths_chirho.sort();
    let mut files_chirho = Vec::new();
    for path_chirho in paths_chirho {
        let text_chirho = fs::read_to_string(&path_chirho)
            .map_err(|error_chirho| format!("{}: {error_chirho}", path_chirho.display()))?;
        files_chirho.push((path_chirho.display().to_string(), text_chirho));
    }
    let grammar_chirho = grammar_chirho::read_chirho(&files_chirho)?;
    let tables_chirho = automaton_chirho::build_chirho(&grammar_chirho)?;
    let target_chirho =
        PathBuf::from(env::var("OUT_DIR").map_err(|error_chirho| error_chirho.to_string())?);
    let output_chirho = emit_chirho::emit_chirho(&grammar_chirho, &tables_chirho);
    for (name_chirho, bytes_chirho) in output_chirho {
        fs::write(target_chirho.join(name_chirho), bytes_chirho)
            .map_err(|error_chirho| format!("{name_chirho}: {error_chirho}"))?;
    }
    Ok(())
}
