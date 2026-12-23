// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Compares our parser with GHC's over any number of files.
//!
//! > ghc_trees_chirho compare <table>            what `ParsedTreesChirho.hs` wrote
//! > ghc_trees_chirho tree <file> <extension>…   our tree of a file
//! > ghc_trees_chirho places <file> <extension>… the same with places
//!
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (comparing with GHC)

#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

#[path = "../tests/ghc_trees_chirho/compare_chirho.rs"]
mod compare_chirho;
#[path = "../tests/ghc_trees_chirho/shape_chirho.rs"]
mod shape_chirho;

use std::collections::BTreeMap;
use std::io::Write;

use compare_chirho::{
    AgreementChirho, compared_chirho, for_each_chirho, parsed_chirho, refusal_chirho,
    set_extensions_chirho,
};
use haskelujah_flags_chirho::extension_chirho::ExtensionSetChirho;
use haskelujah_parser::ghc_chirho::source_chirho::decode_source_chirho;
use shape_chirho::shape_chirho;

fn read_chirho(path_chirho: &str) -> String {
    decode_source_chirho(&std::fs::read(path_chirho).expect("the file can be read"))
}

fn extensions_chirho<'a>(words_chirho: impl IntoIterator<Item = &'a str>) -> ExtensionSetChirho {
    let mut set_chirho = ExtensionSetChirho::default();
    set_extensions_chirho(&mut set_chirho, words_chirho);
    set_chirho
}

fn compare_table_chirho(table_chirho: &str) {
    let table_chirho = std::fs::read_to_string(table_chirho).expect("the table can be read");
    let rows_chirho: Vec<Vec<&str>> = table_chirho
        .lines()
        .map(|line_chirho| line_chirho.split('\t').collect())
        .collect();
    let results_chirho = for_each_chirho(&rows_chirho, |row_chirho| match row_chirho.as_slice() {
        [_, "", ..] => (AgreementChirho::SkippedChirho, String::new()),
        [_, path_chirho, words_chirho, ghc_chirho] => compared_chirho(
            &read_chirho(path_chirho),
            extensions_chirho(words_chirho.split_whitespace()),
            ghc_chirho,
        ),
        _ => panic!("a row has four fields: {row_chirho:?}"),
    });
    let mut counts_chirho = BTreeMap::<AgreementChirho, usize>::new();
    let mut out_chirho = std::io::stdout().lock();
    for (row_chirho, (agreement_chirho, detail_chirho)) in rows_chirho.iter().zip(results_chirho) {
        *counts_chirho.entry(agreement_chirho).or_default() += 1;
        if !agreement_chirho.is_full_chirho() {
            writeln!(
                out_chirho,
                "{agreement_chirho:?}\t{}\t{detail_chirho}",
                row_chirho[0]
            )
            .expect("the output takes a line");
        }
    }
    for (agreement_chirho, count_chirho) in counts_chirho {
        eprintln!("{count_chirho:7} {agreement_chirho:?}");
    }
}

fn main() {
    let arguments_chirho: Vec<String> = std::env::args().skip(1).collect();
    let words_chirho: Vec<&str> = arguments_chirho.iter().map(String::as_str).collect();
    match words_chirho.as_slice() {
        ["compare", table_chirho] => compare_table_chirho(table_chirho),
        [
            mode_chirho @ ("tree" | "places"),
            file_chirho,
            names_chirho @ ..,
        ] => {
            for_each_chirho(&[()], |()| {
                let source_chirho = read_chirho(file_chirho);
                let extensions_chirho = extensions_chirho(names_chirho.iter().copied());
                match parsed_chirho(&source_chirho, extensions_chirho) {
                    Ok(tree_chirho) => {
                        let places_chirho =
                            (*mode_chirho == "places").then_some(source_chirho.as_str());
                        print!("{}", shape_chirho(&tree_chirho, places_chirho));
                    }
                    Err(errors_chirho) => {
                        println!("refused {}", refusal_chirho(&errors_chirho, &source_chirho));
                        for error_chirho in errors_chirho {
                            println!("{error_chirho:?}");
                        }
                    }
                }
            });
        }
        _ => eprintln!(
            "usage: compare <table> | tree <file> <extension>… | places <file> <extension>…"
        ),
    }
}
