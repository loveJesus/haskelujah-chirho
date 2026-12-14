// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The header reader against GHC 9.14.1's own answers for the cases under
//! `reference-chirho/header-cases-chirho/`, which `reference-chirho/header_cases_chirho.py`
//! asks GHC for, and the flag table against what GHC 9.14.1 did with the same words on
//! its command line.
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use crate::{
    FlagErrorChirho, FlagErrorKindChirho, SessionChirho, byte_order_mark_length_chirho,
    header_options_chirho, is_supported_extension_chirho, supported_extensions_chirho,
};

const CASES_CHIRHO: &str = "reference-chirho/header-cases-chirho";
const ANSWERS_CHIRHO: &str = "reference-chirho/ghc-header-cases-9.14.1-chirho.txt";

fn crate_path_chirho(relative_chirho: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_chirho)
}

/// What a source's header makes of GHC's defaults.
fn header_session_chirho(text_chirho: &str) -> Result<SessionChirho, FlagErrorChirho> {
    let mut session_chirho = SessionChirho::default();
    session_chirho.apply_header_chirho(&header_options_chirho(text_chirho)?)?;
    Ok(session_chirho)
}

/// What a command line makes of GHC's defaults.
fn command_line_chirho(words_chirho: &[&str]) -> Result<SessionChirho, FlagErrorChirho> {
    let mut session_chirho = SessionChirho::default();
    session_chirho.apply_command_line_chirho(words_chirho)?;
    Ok(session_chirho)
}

/// The names of the files in a directory of this crate, sorted.
fn names_in_chirho(relative_chirho: &str) -> Vec<String> {
    let mut names_chirho: Vec<String> = fs::read_dir(crate_path_chirho(relative_chirho))
        .unwrap_or_else(|error_chirho| panic!("{relative_chirho}: {error_chirho}"))
        .map(|entry_chirho| {
            entry_chirho
                .expect("a directory entry")
                .file_name()
                .into_string()
                .expect("a name in UTF-8")
        })
        .collect();
    names_chirho.sort();
    names_chirho
}

/// Every case is read as GHC read it: GHC ran the preprocessor, or did not, or stopped
/// with an error of its own.
#[test]
fn headers_are_read_as_ghc_read_them_chirho() {
    let answers_chirho =
        fs::read_to_string(crate_path_chirho(ANSWERS_CHIRHO)).expect("GHC's answers");
    let mut answered_chirho = BTreeSet::new();
    for line_chirho in answers_chirho.lines() {
        let (answer_chirho, name_chirho) =
            line_chirho.split_once(' ').expect("an answer and a case");
        let text_chirho = fs::read_to_string(crate_path_chirho(CASES_CHIRHO).join(name_chirho))
            .unwrap_or_else(|error_chirho| panic!("{name_chirho}: {error_chirho}"));
        let read_chirho = header_session_chirho(&text_chirho);
        match answer_chirho {
            "cpp" | "plain" => {
                let session_chirho = read_chirho
                    .unwrap_or_else(|error_chirho| panic!("{name_chirho}: {error_chirho}"));
                assert_eq!(
                    session_chirho.cpp_chirho,
                    answer_chirho == "cpp",
                    "{name_chirho}"
                );
            }
            "error" => {
                let error_chirho = read_chirho.expect_err(name_chirho);
                assert_eq!(
                    error_chirho.kind_chirho,
                    FlagErrorKindChirho::SourceChirho,
                    "{name_chirho}: {error_chirho}"
                );
            }
            other_chirho => panic!("{name_chirho}: the answer {other_chirho} is not known"),
        }
        answered_chirho.insert(name_chirho.to_owned());
    }
    // No case on disk is without an answer.
    let on_disk_chirho: BTreeSet<String> = names_in_chirho(CASES_CHIRHO)
        .into_iter()
        .filter(|directory_chirho| !directory_chirho.starts_with('.'))
        .flat_map(|directory_chirho| {
            names_in_chirho(&format!("{CASES_CHIRHO}/{directory_chirho}"))
                .into_iter()
                .map(move |case_chirho| format!("{directory_chirho}/{case_chirho}"))
        })
        .collect();
    assert_eq!(answered_chirho, on_disk_chirho);
    assert!(
        answered_chirho.len() >= 50,
        "{} cases",
        answered_chirho.len()
    );
}

/// GHC drops one byte order mark at the very start of a file and no other: the header
/// behind it is read from the first character on, every place stays a place in the file
/// as it is stored, and the same character anywhere else is text that ends the header.
/// GHC's own answers for such files are the cases under `marks-chirho/`.
#[test]
fn one_leading_byte_order_mark_is_dropped_chirho() {
    const MARK_CHIRHO: &str = "\u{feff}";
    for (text_chirho, length_chirho) in [
        ("", 0),
        ("module M where\n", 0),
        ("\n\u{feff}", 0),
        (" \u{feff}", 0),
        (MARK_CHIRHO, 3),
        ("\u{feff}\u{feff}module M where\n", 3),
    ] {
        assert_eq!(
            byte_order_mark_length_chirho(text_chirho),
            length_chirho,
            "{text_chirho:?}"
        );
    }

    // No editor or checkout has taken the marks out of the measured cases.
    let marked_chirho = names_in_chirho(&format!("{CASES_CHIRHO}/marks-chirho"));
    assert!(marked_chirho.len() >= 10, "{} cases", marked_chirho.len());
    for case_chirho in marked_chirho {
        let text_chirho = fs::read_to_string(
            crate_path_chirho(CASES_CHIRHO)
                .join("marks-chirho")
                .join(&case_chirho),
        )
        .unwrap_or_else(|error_chirho| panic!("{case_chirho}: {error_chirho}"));
        assert!(
            text_chirho.contains(MARK_CHIRHO),
            "{case_chirho} has no mark"
        );
    }

    let places_chirho = |text_chirho: &str| -> Vec<String> {
        header_options_chirho(text_chirho)
            .expect("a header")
            .iter()
            .map(|option_chirho| {
                text_chirho[option_chirho.start_chirho..option_chirho.end_chirho].to_owned()
            })
            .collect()
    };
    // A line marker and a script's first line are read at the start of a line, and the
    // place behind the mark is one.
    assert_eq!(
        places_chirho("\u{feff}{-# LANGUAGE CPP #-}\n{-# OPTIONS_GHC -optP-DX #-}\n"),
        ["CPP", "-optP-DX"]
    );
    assert_eq!(
        places_chirho("\u{feff}# 1 \"elsewhere.hs\"\n{-# LANGUAGE CPP #-}\n"),
        ["CPP"]
    );
    assert_eq!(
        places_chirho("\u{feff}#!/usr/bin/env runghc\n{-# LANGUAGE CPP #-}\n"),
        ["CPP"]
    );
    // A second mark, and a mark anywhere later, end the header where they stand.
    assert!(places_chirho("\u{feff}\u{feff}{-# LANGUAGE CPP #-}\n").is_empty());
    assert_eq!(
        places_chirho("{-# LANGUAGE MagicHash #-}\u{feff}\n{-# LANGUAGE CPP #-}\n"),
        ["MagicHash"]
    );

    // A fault behind the mark is placed in the file as it is stored.
    let faulty_chirho = "\u{feff}{-# LANGUAGE NoSuchLanguageAtAll #-}\n";
    let error_chirho = header_session_chirho(faulty_chirho).expect_err("an unknown extension");
    assert_eq!(error_chirho.kind_chirho, FlagErrorKindChirho::SourceChirho);
    let (start_chirho, end_chirho) = error_chirho.span_chirho.expect("a place in the source");
    assert_eq!(
        &faulty_chirho[start_chirho..end_chirho],
        "NoSuchLanguageAtAll"
    );
}

/// The words come out in GHC's order, each with the text it was read from.
#[test]
fn option_words_keep_their_places_chirho() {
    let text_chirho = "-- c\n{-# LANGUAGE CPP, MagicHash #-}\n{-# OPTIONS_GHC  -O2\t-optP-DX #-}\n\
                       {-# OPTIONS_HADDOCK  hide, prune  #-}\n{-# INCLUDE \"x.h\" #-}\nmodule M where\n\
                       {-# LANGUAGE UnboxedTuples #-}\n";
    let options_chirho = header_options_chirho(text_chirho).expect("a header");
    let words_chirho: Vec<&str> = options_chirho
        .iter()
        .map(|option_chirho| option_chirho.text_chirho.as_str())
        .collect();
    assert_eq!(
        words_chirho,
        [
            "-XCPP",
            "-XMagicHash",
            "-O2",
            "-optP-DX",
            "-haddock-opts",
            "hide, prune",
            "-#include",
            "\"x.h\""
        ]
    );
    let read_from_chirho: Vec<&str> = options_chirho
        .iter()
        .map(|option_chirho| &text_chirho[option_chirho.start_chirho..option_chirho.end_chirho])
        .collect();
    assert_eq!(
        read_from_chirho,
        [
            "CPP",
            "MagicHash",
            "-O2",
            "-optP-DX",
            "  hide, prune  ",
            "  hide, prune  ",
            " \"x.h\" ",
            " \"x.h\" "
        ]
    );

    let session_chirho = header_session_chirho(text_chirho).expect("known flags");
    assert!(session_chirho.cpp_chirho && session_chirho.ignore_asserts_chirho);
    assert_eq!(session_chirho.preprocessor_words_chirho, ["-DX"]);
    assert_eq!(session_chirho.extension_words_chirho, ["CPP", "MagicHash"]);
}

/// A later flag undoes an earlier one. GHC 9.14.1 defined, or did not define, its macro
/// for ignored assertions for each of these command lines, and passed the preprocessor
/// words and directories in this order.
#[test]
fn flags_are_applied_in_order_chirho() {
    let ignores_chirho = |words_chirho: &[&str]| {
        command_line_chirho(words_chirho)
            .unwrap_or_else(|error_chirho| panic!("{words_chirho:?}: {error_chirho}"))
            .ignore_asserts_chirho
    };
    for words_chirho in [
        &["-O"][..],
        &["-O1"],
        &["-O2"],
        &["-O9"],
        &["-O=2"],
        &["-O0", "-fignore-asserts"],
    ] {
        assert!(ignores_chirho(words_chirho), "{words_chirho:?}");
    }
    let no_words_chirho: &[&str] = &[];
    for words_chirho in [
        no_words_chirho,
        &["-O0"],
        &["-O2", "-O0"],
        &["-fignore-asserts", "-O0"],
        &["-O", "-Onot"],
        &["-O2", "-fno-ignore-asserts"],
    ] {
        assert!(!ignores_chirho(words_chirho), "{words_chirho:?}");
    }

    let preprocesses_chirho = |words_chirho: &[&str]| {
        command_line_chirho(words_chirho)
            .unwrap_or_else(|error_chirho| panic!("{words_chirho:?}: {error_chirho}"))
            .cpp_chirho
    };
    assert!(preprocesses_chirho(&["-cpp"]));
    assert!(preprocesses_chirho(&["-XNoCPP", "-XHaskell2010", "-XCPP"]));
    assert!(!preprocesses_chirho(&["-cpp", "-XNoCPP"]));
    assert!(!preprocesses_chirho(&["-XHaskell2010"]));
    // A word for the C or C++ compiler changes nothing here. Without an attached
    // argument it takes the next word, whatever that word is.
    for words_chirho in [
        &["-optc-DA", "-cpp"][..],
        &["-optc=-DA", "-cpp"],
        &["-optcxx=-std=c++17", "-cpp"],
    ] {
        assert!(preprocesses_chirho(words_chirho), "{words_chirho:?}");
    }
    for words_chirho in [&["-optc", "-cpp"][..], &["-optcxx", "-cpp"]] {
        assert!(!preprocesses_chirho(words_chirho), "{words_chirho:?}");
    }
    assert_eq!(
        command_line_chirho(&["-optc", "-DA", "-optcxx", "-DB", "-optc-DC"])
            .expect("known flags"),
        SessionChirho::default()
    );

    let session_chirho = command_line_chirho(&[
        "-optP-DA",
        "-DB=1",
        "-UC",
        "-optP",
        "-DD",
        "-optP=-DE",
        "-Iinclude",
        "-I=other",
        "-XHaskell2010",
        "-XNoImplicitPrelude",
        "-XSafe",
        "-XSafe",
        "-this-unit-id",
        "sample",
        "-Wall",
        "-Wno-such-warning",
        "-fno-warn-such-warning",
        "-w",
        "-funbox-strict-fields",
        "-fno-strictness",
        "-fdo-eta-reduction",
        "-fno-do-eta-reduction",
        "-haddock-opts",
        "hide",
    ])
    .expect("known flags");
    assert_eq!(
        session_chirho.preprocessor_words_chirho,
        ["-DA", "-DB=1", "-UC", "-DD", "-DE"]
    );
    assert_eq!(
        session_chirho.include_directories_chirho,
        ["include", "other"]
    );
    assert_eq!(
        session_chirho.extension_words_chirho,
        ["Haskell2010", "NoImplicitPrelude", "Safe", "Safe"]
    );
    assert_eq!(session_chirho.safe_haskell_chirho.as_deref(), Some("Safe"));
    assert_eq!(
        session_chirho.this_unit_id_chirho.as_deref(),
        Some("sample")
    );
    assert!(!session_chirho.cpp_chirho && !session_chirho.ignore_asserts_chirho);
}

/// GHC 9.14.1 stopped with an error for each of these command lines.
#[test]
fn faults_ghc_reports_are_faults_here_chirho() {
    for words_chirho in [
        &["-XNoSuchThing"][..],
        &["-I"],
        &["-optP"],
        &["-optc"],
        &["-optcxx"],
        &["-Wno-"],
        &["-fwarn-"],
        &["-Werror="],
        &["-XSafe", "-XUnsafe"],
        &["-this-unit-id"],
    ] {
        let error_chirho = command_line_chirho(words_chirho).expect_err("GHC reports an error");
        assert_eq!(
            error_chirho.kind_chirho,
            FlagErrorKindChirho::SourceChirho,
            "{words_chirho:?}: {error_chirho}"
        );
        assert_eq!(error_chirho.span_chirho, None, "{words_chirho:?}");
    }
    // A fault in a header says where it is.
    let text_chirho = "{-# LANGUAGE CPP, NoSuchThing #-}\n";
    let error_chirho = header_session_chirho(text_chirho).expect_err("an unknown name");
    let (start_chirho, end_chirho) = error_chirho.span_chirho.expect("a place in the source");
    assert_eq!(&text_chirho[start_chirho..end_chirho], "NoSuchThing");
}

/// What this crate does not read yet ends the reading. Nothing is passed over, and
/// nothing is guessed about a flag outside the table, whether GHC knows it or not.
#[test]
fn what_is_not_read_yet_is_refused_chirho() {
    for text_chirho in [
        "{-# OPTIONS_GHC -DNAME=\"a b\" #-}\n",
        "{-# OPTIONS_GHC [\"-cpp\"] #-}\n",
        "--\u{e9}\n{-# LANGUAGE CPP #-}\n",
        "{-# LANGUAGE CPP\u{e9} #-}\n",
        "{-# LANGUAGE\u{e9} CPP #-}\n",
        "# 1 \"\u{e9}.hs\"\n",
        "{-# LINE {- c -} 1 \"x.hs\" #-}\n",
        "{-# OPTIONS_GHC -fllvm #-}\n",
        "{-# OPTIONS_GHC -Werror #-}\n",
        "{-# OPTIONS_GHC -Werror=orphans #-}\n",
        "{-# OPTIONS_GHC -prof #-}\n",
        "{-# OPTIONS_GHC -O=x #-}\n",
        "{-# OPTIONS_GHC -O99999999999999999999 #-}\n",
        "{-# OPTIONS_GHC @words.txt #-}\n",
        "{-# OPTIONS_GHC -fno-such-flag #-}\n",
    ] {
        let error_chirho = header_session_chirho(text_chirho).expect_err(text_chirho);
        assert_eq!(
            error_chirho.kind_chirho,
            FlagErrorKindChirho::UnsupportedChirho,
            "{text_chirho}: {error_chirho}"
        );
        assert!(error_chirho.span_chirho.is_some(), "{text_chirho}");
    }
    for words_chirho in [&["Main.hs"][..], &["-package", "base"], &["-dynamic"]] {
        let error_chirho = command_line_chirho(words_chirho).expect_err("not read yet");
        assert_eq!(
            error_chirho.kind_chirho,
            FlagErrorKindChirho::UnsupportedChirho,
            "{words_chirho:?}"
        );
    }
    // A space outside ASCII is a space, and anything else outside ASCII that stands
    // where a token would start only ends the header.
    assert!(
        header_session_chirho("\u{a0}{-# LANGUAGE CPP #-}\n")
            .expect("a space")
            .cpp_chirho
    );
    assert!(
        !header_session_chirho("\u{e9}\n{-# LANGUAGE CPP #-}\n")
            .expect("the end of the header")
            .cpp_chirho
    );
}

/// The list of extension names is GHC's own output, with nothing lost on the way.
#[test]
fn extension_names_are_ghcs_chirho() {
    let names_chirho: Vec<&str> = supported_extensions_chirho().collect();
    let unique_chirho: BTreeSet<&str> = names_chirho.iter().copied().collect();
    assert_eq!(unique_chirho.len(), names_chirho.len());
    assert!(names_chirho.iter().all(|name_chirho| {
        !name_chirho.is_empty()
            && name_chirho
                .bytes()
                .all(|byte_chirho| byte_chirho.is_ascii_alphanumeric())
    }));
    for name_chirho in [
        "Haskell2010",
        "GHC2024",
        "Safe",
        "CPP",
        "NoCPP",
        "MagicHash",
    ] {
        assert!(is_supported_extension_chirho(name_chirho), "{name_chirho}");
    }
    assert!(!is_supported_extension_chirho("NoSuchThing"));
    assert!(!is_supported_extension_chirho(""));
}
