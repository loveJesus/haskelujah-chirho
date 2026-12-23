// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Tests of the scanner that finds a module's name.

use crate::{DEFAULT_MODULE_NAME_CHIRHO, scan_module_header_chirho};
use haskelujah_span_chirho::SourceMapChirho;
use haskelujah_syntax_chirho::SourceFileChirho;

#[test]
fn parses_explicit_module_header_chirho() {
    let mut source_map_chirho = SourceMapChirho::new_chirho();
    let source_file_chirho = SourceFileChirho::from_source_map_chirho(
        &mut source_map_chirho,
        "SampleChirho.hs",
        "module SampleChirho where\nvalueChirho = 1\n",
    );

    let parsed_module_chirho = scan_module_header_chirho(source_file_chirho)
        .expect("parser should accept a valid module header");

    assert_eq!(
        parsed_module_chirho.module_header_chirho.module_name_chirho,
        "SampleChirho"
    );
}

#[test]
fn defaults_to_main_when_no_module_header_exists_chirho() {
    let mut source_map_chirho = SourceMapChirho::new_chirho();
    let source_file_chirho = SourceFileChirho::from_source_map_chirho(
        &mut source_map_chirho,
        "MainChirho.hs",
        "mainChirho = putStrLn \"hi\"\n",
    );

    let parsed_module_chirho = scan_module_header_chirho(source_file_chirho)
        .expect("parser should accept scripts without a module header");

    assert_eq!(
        parsed_module_chirho.module_header_chirho.module_name_chirho,
        DEFAULT_MODULE_NAME_CHIRHO
    );
}
