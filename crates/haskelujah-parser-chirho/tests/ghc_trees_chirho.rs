// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Our parser against GHC 9.14.1's: the same grammar, and for each source the same tree with
//! the same places, or the same errors at the same places. GHC's answers are in
//! `reference-chirho/ghc-trees-chirho/`, where `ghc_trees_chirho.py` writes them.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (comparing with GHC)

#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

#[path = "../build_chirho/automaton_chirho.rs"]
mod automaton_chirho;
#[path = "ghc_trees_chirho/compare_chirho.rs"]
mod compare_chirho;
#[path = "../build_chirho/emit_chirho.rs"]
mod emit_chirho;
#[path = "../build_chirho/grammar_chirho.rs"]
mod grammar_chirho;
#[path = "ghc_trees_chirho/shape_chirho.rs"]
mod shape_chirho;

use std::path::{Path, PathBuf};

use compare_chirho::{AgreementChirho, compared_chirho, for_each_chirho, set_extensions_chirho};
use grammar_chirho::GrammarChirho;
use haskelujah_flags_chirho::extension_chirho::ExtensionSetChirho;
use haskelujah_parser::ghc_chirho::source_chirho::decode_source_chirho;

/// A function here goes on in a file that it includes, and GHC then says of no such thing
/// where it is.
const PLACE_UNKNOWN_TO_GHC_CHIRHO: &str = "ghc-tests-chirho/parser-chirho/should_compile/T15279.hs";

/// Compares every row of a table, whose first line has the extensions that rows start from.
/// `source_chirho` gives the source by the row's name and what is after its answer.
fn assert_agreement_chirho(
    table_chirho: &str,
    least_chirho: usize,
    source_chirho: impl Fn(&str, &str) -> Vec<u8> + Sync,
) {
    let (base_chirho, rows_chirho) = table_chirho.split_once('\n').expect("a table has lines");
    let mut base_set_chirho = ExtensionSetChirho::default();
    set_extensions_chirho(&mut base_set_chirho, base_chirho.split(' '));
    let rows_chirho: Vec<&str> = rows_chirho.lines().collect();
    assert!(rows_chirho.len() >= least_chirho, "the table is cut short");
    let differences_chirho: Vec<String> = for_each_chirho(&rows_chirho, |row_chirho| {
        let mut fields_chirho = row_chirho.splitn(4, '\t');
        let mut field_chirho = || fields_chirho.next().unwrap_or("");
        let (name_chirho, words_chirho) = (field_chirho(), field_chirho());
        let (ghc_chirho, text_chirho) = (field_chirho(), field_chirho());
        let mut extensions_chirho = base_set_chirho;
        set_extensions_chirho(&mut extensions_chirho, words_chirho.split_whitespace());
        let source_chirho = decode_source_chirho(&source_chirho(name_chirho, text_chirho));
        let (agreement_chirho, detail_chirho) =
            compared_chirho(&source_chirho, extensions_chirho, ghc_chirho);
        let expected_chirho = agreement_chirho.is_full_chirho()
            || (name_chirho == PLACE_UNKNOWN_TO_GHC_CHIRHO
                && agreement_chirho == AgreementChirho::SameTreeOtherPlacesChirho);
        (!expected_chirho).then(|| format!("{name_chirho}: {agreement_chirho:?} {detail_chirho}"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(
        differences_chirho.is_empty(),
        "{} of {} sources differ:\n{}",
        differences_chirho.len(),
        rows_chirho.len(),
        differences_chirho.join("\n")
    );
}

/// The bytes that a table writes as `\n`, `\t`, `\r`, `\\` or `\xff`, and the others.
fn unescaped_chirho(written_chirho: &str) -> Vec<u8> {
    let mut bytes_chirho = Vec::with_capacity(written_chirho.len());
    let mut rest_chirho = written_chirho.as_bytes();
    while let [first_chirho, after_chirho @ ..] = rest_chirho {
        let (byte_chirho, after_chirho) = match (first_chirho, after_chirho) {
            (b'\\', [b'n', after_chirho @ ..]) => (b'\n', after_chirho),
            (b'\\', [b't', after_chirho @ ..]) => (b'\t', after_chirho),
            (b'\\', [b'r', after_chirho @ ..]) => (b'\r', after_chirho),
            (b'\\', [b'\\', after_chirho @ ..]) => (b'\\', after_chirho),
            (b'\\', [b'x', high_chirho, low_chirho, after_chirho @ ..]) => {
                let digit_chirho = |digit_chirho: u8| {
                    char::from(digit_chirho)
                        .to_digit(16)
                        .and_then(|value_chirho| u8::try_from(value_chirho).ok())
                        .expect("a hexadecimal digit")
                };
                (
                    digit_chirho(*high_chirho) * 16 + digit_chirho(*low_chirho),
                    after_chirho,
                )
            }
            (b'\\', _) => panic!("an escape that the tables do not have"),
            _ => (*first_chirho, after_chirho),
        };
        bytes_chirho.push(byte_chirho);
        rest_chirho = after_chirho;
    }
    bytes_chirho
}

/// GHC's tests of the parser, the renamer, the type checker and modules, and its libraries,
/// as this repository has them.
#[test]
fn answers_as_ghc_does_for_the_files_here_chirho() {
    let repository_chirho = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_agreement_chirho(
        include_str!("../reference-chirho/ghc-trees-chirho/files-9.14.1-chirho.tsv"),
        3_500,
        |name_chirho, _| {
            std::fs::read(repository_chirho.join(name_chirho)).expect("the file is here")
        },
    );
}

/// GHC's tests of arrows, quotations, linear types, unboxed sums and other rarer syntax.
#[test]
fn answers_as_ghc_does_for_rarer_syntax_chirho() {
    assert_agreement_chirho(
        include_str!("../reference-chirho/ghc-trees-chirho/sources-9.14.1-chirho.tsv"),
        1_400,
        |_, text_chirho| unescaped_chirho(text_chirho),
    );
}

/// The tokens and the productions of a grammar, one to a line, in their order.
fn listing_chirho(grammar_chirho: &GrammarChirho) -> Vec<String> {
    let tokens_chirho = grammar_chirho
        .terminals_chirho
        .iter()
        .map(|terminal_chirho| format!("token {}", terminal_chirho.name_chirho));
    let productions_chirho = grammar_chirho
        .productions_chirho
        .iter()
        .map(|production_chirho| grammar_chirho.production_text_chirho(production_chirho));
    tokens_chirho.chain(productions_chirho).collect()
}

/// The grammar in some files, and the tables that our generator makes of it.
fn made_of_chirho(paths_chirho: &[PathBuf]) -> (Vec<String>, Vec<u8>) {
    let files_chirho: Vec<(String, String)> = paths_chirho
        .iter()
        .map(|path_chirho| {
            let text_chirho = std::fs::read_to_string(path_chirho).expect("a grammar file");
            (path_chirho.display().to_string(), text_chirho)
        })
        .collect();
    let grammar_chirho = grammar_chirho::read_chirho(&files_chirho).expect("a grammar");
    let tables_chirho = automaton_chirho::build_chirho(&grammar_chirho).expect("no conflicts");
    let [_, (_, numbers_chirho)] = emit_chirho::emit_chirho(&grammar_chirho, &tables_chirho);
    (listing_chirho(&grammar_chirho), numbers_chirho)
}

/// GHC's grammar gives the same tables as ours. The order of tokens and productions counts:
/// it decides which reduction is a state's default, and so what is read before an error is
/// found.
#[test]
fn has_the_grammar_of_ghc_chirho() {
    let crate_chirho = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files_chirho: Vec<PathBuf> =
        std::fs::read_dir(crate_chirho.join("src/ghc_chirho/grammar_chirho"))
            .expect("the grammar's folder")
            .map(|entry_chirho| entry_chirho.expect("a file").path())
            .collect();
    files_chirho.sort();
    let (ours_chirho, our_numbers_chirho) = made_of_chirho(&files_chirho);
    let (ghc_chirho, ghc_numbers_chirho) = made_of_chirho(&[
        crate_chirho.join("reference-chirho/ghc-trees-chirho/grammar-9.14.1-chirho.y")
    ]);
    assert!(ghc_chirho.len() > 1_000, "GHC's grammar is cut short");
    for (ours_chirho, ghc_chirho) in ours_chirho.iter().zip(&ghc_chirho) {
        assert_eq!(ours_chirho, ghc_chirho);
    }
    assert_eq!(ours_chirho.len(), ghc_chirho.len());
    assert!(
        our_numbers_chirho == ghc_numbers_chirho,
        "the tables differ"
    );
}
