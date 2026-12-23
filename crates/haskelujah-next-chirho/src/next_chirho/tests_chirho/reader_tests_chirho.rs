// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The source reader on what GHC's lexer decides before any parsing: line markers, and
//! which `#` is a bracket. The sources and GHC 9.14.1's answers are the parser crate's
//! reference tables (`haskelujah_parser_chirho::lexer_chirho::reference_cases_chirho`).
//! workflow: next-pipeline-chirho/check-and-elaborate-chirho,
//! next-pipeline-chirho/sources-chirho/line-markers-chirho

use std::collections::BTreeSet;

use haskelujah_parser_chirho::lexer_chirho::reference_cases_chirho::{
    GhcAnswerChirho, GhcCaseChirho, HASH_BRACKET_CASES_CHIRHO, LINE_MARKER_CASES_CHIRHO,
    LITERAL_LINE_CASES_CHIRHO, cases_chirho,
};
use haskelujah_span_chirho::FileIdChirho;

use super::NextErrorKindChirho;
use super::parse_chirho::{ParseReportChirho, ReadOptionsChirho, read_source_chirho};

/// Reads a source as a program is read, and goes on after a refusal to collect them all.
fn report_chirho(source_chirho: &str) -> ParseReportChirho {
    read_source_chirho(
        source_chirho,
        FileIdChirho::SYNTHETIC_CHIRHO,
        ReadOptionsChirho {
            permitted_pragmas_chirho: &BTreeSet::new(),
            compiler_source_chirho: false,
            header_language_chirho: None,
            tolerant_chirho: true,
        },
    )
}

/// What the reader makes of a source: `None` when it refuses nothing, else the kind of its
/// first refusal. A strict reading stops there, so that is the verdict on a program.
type VerdictChirho = Option<NextErrorKindChirho>;

const UNSUPPORTED_CHIRHO: VerdictChirho = Some(NextErrorKindChirho::UnsupportedChirho);
const INVALID_CHIRHO: VerdictChirho = Some(NextErrorKindChirho::InvalidChirho);

fn read_chirho(source_chirho: &str) -> (VerdictChirho, Vec<String>) {
    let faults_chirho = report_chirho(source_chirho).faults_chirho;
    let read_chirho = faults_chirho
        .first()
        .map(|fault_chirho| fault_chirho.kind_chirho);
    let said_chirho = faults_chirho
        .into_iter()
        .map(|fault_chirho| fault_chirho.message_chirho)
        .collect();
    (read_chirho, said_chirho)
}

/// The cases the reader does not read as GHC does: what it does with each, and why.
type GapsChirho = [(&'static str, VerdictChirho, &'static str)];

const PLAIN_HASH_CHIRHO: &str =
    "with neither extension GHC reads a bracket and an operator, which the reused parser does not";
const PRAGMA_CHIRHO: &str = "the pragma is not checked yet";
const MARKER_FORM_CHIRHO: &str = "a form of line marker the lexer does not read yet";
const MULTILINE_CHIRHO: &str = "multiline strings are not read yet";

const HASH_GAPS_CHIRHO: &GapsChirho = &[
    ("off-right-section", UNSUPPORTED_CHIRHO, PLAIN_HASH_CHIRHO),
    ("off-tuple-type", UNSUPPORTED_CHIRHO, PLAIN_HASH_CHIRHO),
    (
        "off-open-close-mixed",
        UNSUPPORTED_CHIRHO,
        PLAIN_HASH_CHIRHO,
    ),
];

const MARKER_GAPS_CHIRHO: &GapsChirho = &[
    ("column-pragma", UNSUPPORTED_CHIRHO, PRAGMA_CHIRHO),
    ("linefoo-pragma", UNSUPPORTED_CHIRHO, PRAGMA_CHIRHO),
    ("pragma-marker-inside", UNSUPPORTED_CHIRHO, PRAGMA_CHIRHO),
    (
        "unknown-pragma-marker-hides-close",
        UNSUPPORTED_CHIRHO,
        PRAGMA_CHIRHO,
    ),
    ("place-in-pragma", UNSUPPORTED_CHIRHO, PRAGMA_CHIRHO),
    (
        "hash-line-comment-before-number",
        UNSUPPORTED_CHIRHO,
        MARKER_FORM_CHIRHO,
    ),
    (
        "line-pragma-comments",
        UNSUPPORTED_CHIRHO,
        MARKER_FORM_CHIRHO,
    ),
    (
        "comment-hash-line-dashes",
        UNSUPPORTED_CHIRHO,
        MARKER_FORM_CHIRHO,
    ),
    (
        "marker-exact-open-comment",
        UNSUPPORTED_CHIRHO,
        MARKER_FORM_CHIRHO,
    ),
    (
        "unicode-marker-name",
        UNSUPPORTED_CHIRHO,
        MARKER_FORM_CHIRHO,
    ),
    (
        "multiline-string-hash",
        UNSUPPORTED_CHIRHO,
        MULTILINE_CHIRHO,
    ),
];

const LITERAL_GAPS_CHIRHO: &GapsChirho = &[
    ("multiline-string", UNSUPPORTED_CHIRHO, MULTILINE_CHIRHO),
    (
        "multiline-string-on-one-line",
        UNSUPPORTED_CHIRHO,
        MULTILINE_CHIRHO,
    ),
    (
        "multiline-string-with-quotes-inside",
        UNSUPPORTED_CHIRHO,
        MULTILINE_CHIRHO,
    ),
    (
        "multiline-string-without-the-extension",
        UNSUPPORTED_CHIRHO,
        MULTILINE_CHIRHO,
    ),
];

/// Every case of a table is read as GHC reads it, apart from the named gaps. A source GHC
/// accepts is read, and one its lexer or parser refuses is called wrong. What a later
/// stage of GHC refuses is no matter of the reader's, which reads it.
fn differing_chirho(table_chirho: &'static str, gaps_chirho: &GapsChirho) -> Vec<String> {
    let cases_chirho = cases_chirho(table_chirho);
    let mut differing_chirho: Vec<String> = gaps_chirho
        .iter()
        .filter(|(name_chirho, _, _)| {
            !cases_chirho
                .iter()
                .any(|case_chirho| case_chirho.name_chirho == *name_chirho)
        })
        .map(|(name_chirho, _, _)| format!("no case {name_chirho}"))
        .collect();
    for case_chirho in &cases_chirho {
        let expected_chirho = expected_chirho(case_chirho, gaps_chirho);
        let (read_chirho, said_chirho) = read_chirho(&case_chirho.source_chirho);
        if read_chirho != expected_chirho {
            differing_chirho.push(format!(
                "{}: GHC {:?}, expected {expected_chirho:?}, the reader {read_chirho:?} {said_chirho:?}",
                case_chirho.name_chirho, case_chirho.answer_chirho
            ));
        }
    }
    differing_chirho
}

fn expected_chirho(case_chirho: &GhcCaseChirho, gaps_chirho: &GapsChirho) -> VerdictChirho {
    if let Some((_, read_chirho, _)) = gaps_chirho
        .iter()
        .find(|(name_chirho, _, _)| *name_chirho == case_chirho.name_chirho)
    {
        return *read_chirho;
    }
    match case_chirho.answer_chirho {
        GhcAnswerChirho::AcceptedChirho | GhcAnswerChirho::LaterErrorChirho => None,
        GhcAnswerChirho::LexicalErrorChirho | GhcAnswerChirho::ParseErrorChirho => INVALID_CHIRHO,
    }
}

#[test]
fn hash_brackets_pair_as_ghc_pairs_them_chirho() {
    let differing_chirho = differing_chirho(HASH_BRACKET_CASES_CHIRHO, HASH_GAPS_CHIRHO);
    assert!(differing_chirho.is_empty(), "{differing_chirho:#?}");
}

#[test]
fn sources_with_line_markers_are_read_as_ghc_reads_them_chirho() {
    let differing_chirho = differing_chirho(LINE_MARKER_CASES_CHIRHO, MARKER_GAPS_CHIRHO);
    assert!(differing_chirho.is_empty(), "{differing_chirho:#?}");
}

#[test]
fn literals_at_line_ends_are_read_as_ghc_reads_them_chirho() {
    let differing_chirho = differing_chirho(LITERAL_LINE_CASES_CHIRHO, LITERAL_GAPS_CHIRHO);
    assert!(differing_chirho.is_empty(), "{differing_chirho:#?}");
}

/// A line marker before the header's pragmas leaves the header open, as a comment does:
/// the pragma behind it sets the module's language. The marker itself reaches the reader
/// only as the file and line of the bytes behind it.
#[test]
fn a_line_marker_leaves_the_header_open_chirho() {
    let source_chirho = "# 1 \"lib/SampleChirho.hs\"\n{-# LANGUAGE ScopedTypeVariables #-}\n# 30 \"lib/SampleChirho.hs\"\nmodule SampleChirho where\nvalueChirho :: Bool\nvalueChirho = True\n";
    let report_chirho = report_chirho(source_chirho);
    assert!(
        report_chirho.faults_chirho.is_empty(),
        "{:?}",
        report_chirho.faults_chirho
    );
    let read_chirho = report_chirho.read_chirho.expect("a tree");
    assert_eq!(
        read_chirho.lowered_chirho.module_chirho.extensions_chirho,
        ["ScopedTypeVariables"]
    );
    assert_eq!(
        read_chirho.green_chirho.text_len_chirho(),
        source_chirho.len()
    );
    assert_eq!(
        report_chirho
            .lines_chirho
            .place_chirho(source_chirho.find("valueChirho = ").unwrap()),
        (Some("lib/SampleChirho.hs"), 32)
    );
}

/// Text GHC's lexer reads and the reused one does not yet is unsupported, with the bytes it
/// is about. Text no lexer reads is wrong. Neither is ever passed over.
#[test]
fn an_unread_marker_is_unsupported_and_a_broken_one_is_wrong_chirho() {
    for (source_chirho, kind_chirho) in [
        (
            "module SampleChirho where\n#line {- why -} 5 \"sample.hs\"\nvalueChirho = True\n",
            NextErrorKindChirho::UnsupportedChirho,
        ),
        (
            "module SampleChirho where\n# 5\nvalueChirho = True\n",
            NextErrorKindChirho::InvalidChirho,
        ),
        (
            "module SampleChirho where\n{-# LINE five #-}\nvalueChirho = True\n",
            NextErrorKindChirho::InvalidChirho,
        ),
    ] {
        let faults_chirho = report_chirho(source_chirho).faults_chirho;
        // The lexer's refusal is the first, which is the verdict of a strict reading.
        assert_eq!(
            faults_chirho[0].kind_chirho, kind_chirho,
            "{source_chirho}: {faults_chirho:?}"
        );
        let second_line_chirho = source_chirho.find('\n').unwrap() + 1;
        assert_eq!(
            faults_chirho[0].span_chirho.expect("its bytes").0,
            second_line_chirho,
            "{source_chirho}"
        );
        // Nothing is refused outside the marker's line.
        for fault_chirho in &faults_chirho {
            let (start_chirho, end_chirho) = fault_chirho.span_chirho.expect("its bytes");
            assert!(
                second_line_chirho <= start_chirho
                    && end_chirho < source_chirho.find("valueChirho").unwrap(),
                "{source_chirho}: {fault_chirho:?}"
            );
        }
    }
}

/// The language the file's header was read to decides which `#` is a bracket, where that
/// reading happened before this one.
#[test]
fn the_language_read_before_decides_the_brackets_chirho() {
    let source_chirho = "module SampleChirho where\nvalueChirho :: (# Bool, Bool #)\nvalueChirho = (# True, False #)\n";
    let read_under_chirho = |language_chirho: &[String]| {
        read_source_chirho(
            source_chirho,
            FileIdChirho::SYNTHETIC_CHIRHO,
            ReadOptionsChirho {
                permitted_pragmas_chirho: &BTreeSet::new(),
                compiler_source_chirho: true,
                header_language_chirho: Some(language_chirho),
                tolerant_chirho: true,
            },
        )
    };
    let on_chirho = read_under_chirho(&["Haskell2010".to_owned(), "UnboxedTuples".to_owned()]);
    assert!(
        on_chirho.faults_chirho.is_empty(),
        "{:?}",
        on_chirho.faults_chirho
    );
    assert_eq!(
        on_chirho
            .read_chirho
            .expect("a tree")
            .lowered_chirho
            .module_chirho
            .extensions_chirho,
        ["Haskell2010", "UnboxedTuples"]
    );
    for language_chirho in [
        vec!["Haskell2010".to_owned()],
        vec!["UnboxedTuples".to_owned(), "NoUnboxedTuples".to_owned()],
    ] {
        let off_chirho = read_under_chirho(&language_chirho);
        assert_eq!(
            off_chirho.faults_chirho.len(),
            2,
            "{:?}",
            off_chirho.faults_chirho
        );
        for fault_chirho in &off_chirho.faults_chirho {
            assert_eq!(
                fault_chirho.kind_chirho,
                NextErrorKindChirho::UnsupportedChirho
            );
        }
    }
}
