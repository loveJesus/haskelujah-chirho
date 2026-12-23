// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Line markers in the lexer, and the literals a line end can stand in, held against what
//! GHC 9.14.1 does with the same sources ([`super::reference_cases_chirho`]).
//! workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho

use haskelujah_span_chirho::FileIdChirho;

use super::reference_cases_chirho::{
    GhcAnswerChirho, GhcCaseChirho, HASH_BRACKET_CASES_CHIRHO, LINE_MARKER_CASES_CHIRHO,
    LITERAL_LINE_CASES_CHIRHO, cases_chirho,
};
use super::{
    LexerChirho, LineTableChirho, MULTILINE_STRING_UNREAD_CHIRHO, RawTokenChirho,
    RawTokenKindChirho,
};

/// What the lexer makes of a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadChirho {
    /// Every byte is a token it knows.
    CleanChirho,
    /// It stopped at text GHC's lexer reads and it does not yet, and says so.
    UnreadChirho,
    /// It found text no lexer reads.
    ErrorChirho,
}

struct LexedChirho {
    tokens_chirho: Vec<RawTokenChirho>,
    read_chirho: ReadChirho,
    lines_chirho: LineTableChirho,
    markers_chirho: usize,
}

fn lexed_chirho(source_chirho: &str) -> LexedChirho {
    let mut lexer_chirho = LexerChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO);
    let tokens_chirho = lexer_chirho.lex_all_chirho();
    let mut read_chirho = ReadChirho::CleanChirho;
    for token_chirho in &tokens_chirho {
        if token_chirho.kind_chirho != RawTokenKindChirho::ErrorChirho {
            continue;
        }
        let start_chirho = token_chirho.span_chirho.start_chirho().as_usize_chirho();
        if lexer_chirho.unread_reason_chirho(start_chirho).is_none() {
            read_chirho = ReadChirho::ErrorChirho;
        } else if read_chirho == ReadChirho::CleanChirho {
            read_chirho = ReadChirho::UnreadChirho;
        }
    }
    LexedChirho {
        read_chirho,
        lines_chirho: LineTableChirho::new_chirho(source_chirho, lexer_chirho.markers_chirho()),
        markers_chirho: lexer_chirho.markers_chirho().len(),
        tokens_chirho,
    }
}

fn text_chirho<'a>(source_chirho: &'a str, token_chirho: &RawTokenChirho) -> &'a str {
    token_chirho
        .span_chirho
        .text_chirho(source_chirho)
        .expect("a token lies on character boundaries of its text")
}

/// The texts of the tokens of one kind.
fn texts_chirho<'a>(source_chirho: &'a str, kind_chirho: RawTokenKindChirho) -> Vec<&'a str> {
    lexed_chirho(source_chirho)
        .tokens_chirho
        .iter()
        .filter(|token_chirho| token_chirho.kind_chirho == kind_chirho)
        .map(|token_chirho| text_chirho(source_chirho, token_chirho))
        .collect()
}

/// The cases this lexer does not read as GHC does: what it does with each, and why.
type GapsChirho = [(&'static str, ReadChirho, &'static str)];

const COMMENT_IN_MARKER_CHIRHO: &str = "a comment inside a line marker is not read yet";
const MULTILINE_CHIRHO: &str =
    "three quotes open a multiline string under MultilineStrings; the lexer is told of no language";

/// Each of these stops the reading at the marker and never guesses.
const MARKER_GAPS_CHIRHO: &GapsChirho = &[
    (
        "hash-line-comment-before-number",
        ReadChirho::UnreadChirho,
        COMMENT_IN_MARKER_CHIRHO,
    ),
    (
        "line-pragma-comments",
        ReadChirho::UnreadChirho,
        COMMENT_IN_MARKER_CHIRHO,
    ),
    (
        "comment-hash-line-dashes",
        ReadChirho::UnreadChirho,
        COMMENT_IN_MARKER_CHIRHO,
    ),
    (
        "marker-exact-open-comment",
        ReadChirho::UnreadChirho,
        "a comment that opens on a marker's line is not read yet",
    ),
    (
        "unicode-marker-name",
        ReadChirho::UnreadChirho,
        "a file name outside ASCII needs GHC's table of graphic characters",
    ),
    (
        "multiline-string-hash",
        ReadChirho::UnreadChirho,
        MULTILINE_CHIRHO,
    ),
];

/// GHC's lexer refuses the second of these, which has no MultilineStrings: the lexer
/// stops at all three the same way and calls none of them wrong.
const LITERAL_GAPS_CHIRHO: &GapsChirho = &[
    (
        "multiline-string",
        ReadChirho::UnreadChirho,
        MULTILINE_CHIRHO,
    ),
    (
        "multiline-string-without-the-extension",
        ReadChirho::UnreadChirho,
        MULTILINE_CHIRHO,
    ),
    (
        "multiline-string-with-quotes-inside",
        ReadChirho::UnreadChirho,
        MULTILINE_CHIRHO,
    ),
];

fn expected_chirho(case_chirho: &GhcCaseChirho, gaps_chirho: &GapsChirho) -> ReadChirho {
    if let Some((_, read_chirho, _)) = gaps_chirho
        .iter()
        .find(|(name_chirho, _, _)| *name_chirho == case_chirho.name_chirho)
    {
        return *read_chirho;
    }
    match case_chirho.answer_chirho {
        GhcAnswerChirho::LexicalErrorChirho => ReadChirho::ErrorChirho,
        // What GHC's parser or a later stage refuses, its lexer read.
        GhcAnswerChirho::AcceptedChirho
        | GhcAnswerChirho::ParseErrorChirho
        | GhcAnswerChirho::LaterErrorChirho => ReadChirho::CleanChirho,
    }
}

/// The cases of a table the lexer reads otherwise than GHC's lexer, the named gaps aside.
fn differing_chirho(table_chirho: &'static str, gaps_chirho: &GapsChirho) -> Vec<String> {
    let cases_chirho = cases_chirho(table_chirho);
    let mut differing_chirho: Vec<String> = gaps_chirho
        .iter()
        .filter(|(name_chirho, _, _)| {
            !cases_chirho
                .iter()
                .any(|case_chirho| case_chirho.name_chirho == *name_chirho)
        })
        .map(|(name_chirho, _, why_chirho)| format!("no case {name_chirho} ({why_chirho})"))
        .collect();
    differing_chirho.extend(cases_chirho.iter().filter_map(|case_chirho| {
        let read_chirho = lexed_chirho(&case_chirho.source_chirho).read_chirho;
        let expected_chirho = expected_chirho(case_chirho, gaps_chirho);
        (read_chirho != expected_chirho).then(|| {
            format!(
                "{}: GHC {:?}, expected {expected_chirho:?}, the lexer {read_chirho:?}",
                case_chirho.name_chirho, case_chirho.answer_chirho
            )
        })
    }));
    differing_chirho
}

#[test]
fn the_lexer_reads_each_marker_case_as_ghc_does_chirho() {
    let differing_chirho = differing_chirho(LINE_MARKER_CASES_CHIRHO, MARKER_GAPS_CHIRHO);
    assert!(differing_chirho.is_empty(), "{differing_chirho:#?}");
}

#[test]
fn the_lexer_reads_each_literal_case_as_ghc_does_chirho() {
    let differing_chirho = differing_chirho(LITERAL_LINE_CASES_CHIRHO, LITERAL_GAPS_CHIRHO);
    assert!(differing_chirho.is_empty(), "{differing_chirho:#?}");
}

/// A literal that cannot be read to its end is an error from where it opens to the end of
/// that line, and the lines behind it are lexed as lines of their own.
#[test]
fn a_broken_literal_ends_with_its_line_chirho() {
    for (source_chirho, broken_chirho) in [
        ("s = \"ab\ncd\"\nt = 1\n", "\"ab"),
        ("s = \"ab\\\n  x\\cd\"\nt = 1\n", "\"ab\\"),
        ("s = \"a\tb\" ++ u\nt = 1\n", "\"a\tb\" ++ u"),
        ("s = \"ab\r\nt = 1\n", "\"ab"),
    ] {
        assert_eq!(
            texts_chirho(source_chirho, RawTokenKindChirho::ErrorChirho)[0],
            broken_chirho,
            "{source_chirho:?}"
        );
        // The last line is read whatever stands before it.
        let lexed_chirho = lexed_chirho(source_chirho);
        let last_chirho: Vec<&str> = lexed_chirho
            .tokens_chirho
            .iter()
            .filter(|token_chirho| {
                token_chirho.span_chirho.start_chirho().as_usize_chirho()
                    >= source_chirho.find("t = 1").unwrap()
                    && !token_chirho.kind_chirho.is_trivia_chirho()
            })
            .map(|token_chirho| text_chirho(source_chirho, token_chirho))
            .collect();
        assert_eq!(last_chirho, ["t", "=", "1", ""], "{source_chirho:?}");
        assert_eq!(
            lexed_chirho.read_chirho,
            ReadChirho::ErrorChirho,
            "{source_chirho:?}"
        );
    }
}

/// Three quotes with a line end behind them are not called wrong, and are not read: the
/// reason says what they are under MultilineStrings. A string that merely stands behind
/// an empty one, with something between them, is an error like any other.
#[test]
fn three_quotes_over_a_line_end_are_unread_chirho() {
    let source_chirho = "s = \"\"\"\n  ab\n  \"\"\"\n";
    let mut lexer_chirho = LexerChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO);
    let tokens_chirho = lexer_chirho.lex_all_chirho();
    let unread_chirho: Vec<(&str, Option<&str>)> = tokens_chirho
        .iter()
        .filter(|token_chirho| token_chirho.kind_chirho == RawTokenKindChirho::ErrorChirho)
        .map(|token_chirho| {
            (
                text_chirho(source_chirho, token_chirho),
                lexer_chirho.unread_reason_chirho(
                    token_chirho.span_chirho.start_chirho().as_usize_chirho(),
                ),
            )
        })
        .collect();
    assert_eq!(
        unread_chirho,
        [
            ("\"", Some(MULTILINE_STRING_UNREAD_CHIRHO)),
            ("\"", Some(MULTILINE_STRING_UNREAD_CHIRHO)),
        ]
    );
    assert_eq!(
        lexed_chirho("s = \"\" ++ \"ab\nt = 1\n").read_chirho,
        ReadChirho::ErrorChirho
    );
    assert_eq!(
        lexed_chirho("s = \"\"\"ab\"\"\"\n").read_chirho,
        ReadChirho::CleanChirho
    );
}

/// A token's place is its bytes in the text that was lexed, whatever stands before it:
/// characters of several bytes, carriage returns, comments, markers. The tokens of every
/// case cover its text byte for byte, in order.
#[test]
fn tokens_keep_the_bytes_of_the_text_chirho() {
    for case_chirho in [
        LINE_MARKER_CASES_CHIRHO,
        LITERAL_LINE_CASES_CHIRHO,
        HASH_BRACKET_CASES_CHIRHO,
    ]
    .into_iter()
    .flat_map(cases_chirho)
    {
        let source_chirho = &case_chirho.source_chirho;
        let mut at_chirho = 0;
        let mut rebuilt_chirho = String::new();
        for token_chirho in &lexed_chirho(source_chirho).tokens_chirho {
            assert_eq!(
                token_chirho.span_chirho.start_chirho().as_usize_chirho(),
                at_chirho,
                "{}",
                case_chirho.name_chirho
            );
            rebuilt_chirho.push_str(text_chirho(source_chirho, token_chirho));
            at_chirho = token_chirho.span_chirho.end_chirho().as_usize_chirho();
        }
        assert_eq!(
            &rebuilt_chirho, source_chirho,
            "{}",
            case_chirho.name_chirho
        );
    }
}

#[test]
fn a_marker_is_one_token_at_its_own_bytes_chirho() {
    let source_chirho =
        "-- é 漢字\nx :: Int\r\n# 10 \"g.hs\"\r\nx = 1 {-# LINE 20 \"h.hs\" #-} + 2\n";
    let lexed_chirho = lexed_chirho(source_chirho);
    let markers_chirho: Vec<(usize, &str)> = lexed_chirho
        .tokens_chirho
        .iter()
        .filter(|token_chirho| token_chirho.kind_chirho == RawTokenKindChirho::LineMarkerChirho)
        .map(|token_chirho| {
            (
                token_chirho.span_chirho.start_chirho().as_usize_chirho(),
                text_chirho(source_chirho, token_chirho),
            )
        })
        .collect();
    // The carriage return is of the marker's line, which the marker takes to its end.
    assert_eq!(
        markers_chirho,
        [
            (source_chirho.find("# 10").unwrap(), "# 10 \"g.hs\"\r"),
            (
                source_chirho.find("{-# LINE").unwrap(),
                "{-# LINE 20 \"h.hs\" #-}"
            ),
        ]
    );
    assert!(RawTokenKindChirho::LineMarkerChirho.is_trivia_chirho());
    assert_eq!(lexed_chirho.read_chirho, ReadChirho::CleanChirho);
    // Nothing of a marker reaches the parser as a token of the program.
    let written_chirho: Vec<&str> = lexed_chirho
        .tokens_chirho
        .iter()
        .filter(|token_chirho| !token_chirho.kind_chirho.is_trivia_chirho())
        .map(|token_chirho| text_chirho(source_chirho, token_chirho))
        .collect();
    assert_eq!(
        written_chirho,
        ["x", "::", "Int", "x", "=", "1", "+", "2", ""]
    );
}

/// A string and a line comment are what they are, whatever their text resembles.
#[test]
fn no_marker_is_read_inside_a_string_or_a_line_comment_chirho() {
    for source_chirho in [
        "s = \"# 99 \\\"no.hs\\\"\"\n",
        "s = \"{-# LINE 99 \\\"no.hs\\\" #-}\"\n",
        "x = 1 -- # 99 \"no.hs\"\n",
        "x = 1 -- {-# LINE 99 \"no.hs\" #-}\n",
        "x = 1\n  # 99 \"no.hs\"\n",
    ] {
        let lexed_chirho = lexed_chirho(source_chirho);
        assert_eq!(lexed_chirho.markers_chirho, 0, "{source_chirho}");
        assert!(
            texts_chirho(source_chirho, RawTokenKindChirho::LineMarkerChirho).is_empty(),
            "{source_chirho}"
        );
        // No file is named for any byte of it.
        assert_eq!(
            lexed_chirho
                .lines_chirho
                .place_chirho(source_chirho.len() - 1)
                .0,
            None
        );
    }
}

/// GHC reads a marker that starts a line inside a block comment or a pragma: it says where
/// the text came from and takes the rest of its line, a `-}` there among it. The comment
/// stays the one token.
#[test]
fn a_marker_inside_a_comment_is_read_and_is_no_token_chirho() {
    let source_chirho = "{-\n# 10 \"g.hs\" -}\nstill a comment\n-}\nx = 1\n";
    let lexed_chirho = lexed_chirho(source_chirho);
    assert_eq!(lexed_chirho.markers_chirho, 1);
    assert_eq!(
        texts_chirho(source_chirho, RawTokenKindChirho::BlockCommentChirho),
        ["{-\n# 10 \"g.hs\" -}\nstill a comment\n-}"]
    );
    assert!(texts_chirho(source_chirho, RawTokenKindChirho::LineMarkerChirho).is_empty());
    assert_eq!(
        lexed_chirho
            .lines_chirho
            .place_chirho(source_chirho.find("x = 1").unwrap()),
        (Some("g.hs"), 12)
    );
}

/// A `#pragma` or `#!` line is passed over as a comment is, its line end left in place.
#[test]
fn a_line_the_lexer_passes_over_is_a_comment_chirho() {
    let source_chirho = "#!/usr/bin/env runghc\nx = 1\n#pragma once\n #!again\ny = 2\n";
    assert_eq!(
        texts_chirho(source_chirho, RawTokenKindChirho::LineCommentChirho),
        ["#!/usr/bin/env runghc", "#pragma once", " #!again"]
    );
    assert_eq!(
        lexed_chirho(source_chirho).read_chirho,
        ReadChirho::CleanChirho
    );
}

/// Behind a word that opens a block every `#` in the first column begins a marker, so a
/// line the lexer passes over elsewhere is an error there, as it is in GHC.
#[test]
fn the_start_of_a_line_is_read_by_the_state_the_lexer_is_in_chirho() {
    assert_eq!(
        lexed_chirho("x = y where\n#pragma once\n  y = 1\n").read_chirho,
        ReadChirho::ErrorChirho
    );
    assert_eq!(
        lexed_chirho("x = y where\n  y = 1\n#pragma once\n").read_chirho,
        ReadChirho::CleanChirho
    );
    let spaced_chirho = "x = y where\n#   10 \"g.hs\"\n  y = 1\n";
    assert_eq!(
        texts_chirho(spaced_chirho, RawTokenKindChirho::LineMarkerChirho),
        ["#   10 \"g.hs\""]
    );
    // With no block opening, two spaces make it an operator and a number.
    assert!(
        texts_chirho(
            "x = y\n#   10 \"g.hs\"\n",
            RawTokenKindChirho::LineMarkerChirho
        )
        .is_empty()
    );
}

/// What a marker says is kept apart from the bytes: the table gives the file and line GHC
/// reports for the place of each case's error.
#[test]
fn the_line_table_places_a_byte_where_ghc_does_chirho() {
    let mut placed_chirho = 0;
    for case_chirho in cases_chirho(LINE_MARKER_CASES_CHIRHO) {
        if !case_chirho.name_chirho.starts_with("place-") {
            continue;
        }
        let (file_chirho, line_chirho) = case_chirho.place_chirho.clone().expect("a place");
        // Each of these cases has the one `True` where an `Int` is wanted.
        let error_chirho = case_chirho.source_chirho.rfind("True").expect("the error");
        let lexed_chirho = lexed_chirho(&case_chirho.source_chirho);
        assert_eq!(
            lexed_chirho.lines_chirho.place_chirho(error_chirho),
            (file_chirho.as_deref(), line_chirho),
            "{}",
            case_chirho.name_chirho
        );
        placed_chirho += 1;
    }
    assert!(placed_chirho >= 19, "{placed_chirho} cases with a place");
}

/// A reading that ended before its text was lexed has a table of no text, which still
/// answers.
#[test]
fn a_table_of_no_text_answers_chirho() {
    assert_eq!(LineTableChirho::default().place_chirho(0), (None, 1));
    assert_eq!(LineTableChirho::default().place_chirho(4096), (None, 1));
    assert_eq!(
        LineTableChirho::new_chirho("", &[]).place_chirho(0),
        (None, 1)
    );
}
