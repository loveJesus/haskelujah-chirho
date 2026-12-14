// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What a source's own header decides, against what GHC 9.14.1 did with the same source:
//! whether the preprocessor runs, what its words are, whether assertions are ignored, and
//! which flags the source is compiled with in the end.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::collections::BTreeMap;

use haskelujah_flags_chirho::{FlagErrorKindChirho, SessionChirho};

use super::{CONTROLS_CHIRHO, GhcOutcomeChirho, measured_chirho, plan_chirho, read_chirho};
use crate::source_chirho::with_header_chirho;
use crate::{
    BootPackageChirho, HscErrorKindChirho, HscModeChirho, SourceErrorChirho, SourceKindChirho,
    embedded_below_chirho,
};

/// The name a made-up source of a package is compiled under.
const SAMPLE_CHIRHO: &str = "src/SampleChirho.hs";

/// Every embedded Haskell source and every control is decided by its own header as GHC
/// decided it: GHC ran its preprocessor on exactly the sources whose headers turn the
/// extension on here, ignored assertions in exactly the runs whose headers say so, and
/// rejected exactly the sources whose headers are faulty here.
#[test]
fn headers_decide_as_ghc_did_chirho() {
    // The text of every source GHC was given and its package's flags, by the label the
    // kept file has for it.
    let mut sources_chirho: BTreeMap<String, (SessionChirho, String)> = BTreeMap::new();
    let libraries_chirho = BootPackageChirho::ALL_CHIRHO.map(plan_chirho);
    for library_chirho in &libraries_chirho {
        let session_chirho = library_chirho
            .session_chirho(&[])
            .expect("the package's own flags");
        let root_chirho = library_chirho.package_chirho.root_chirho();
        for directory_chirho in &library_chirho.library_chirho.hs_source_dirs_chirho {
            let below_chirho = if directory_chirho == "." {
                root_chirho.to_owned()
            } else {
                format!("{root_chirho}/{directory_chirho}")
            };
            for (path_chirho, text_chirho) in embedded_below_chirho(&below_chirho) {
                if path_chirho.ends_with(".hs") || path_chirho.ends_with(".hs-boot") {
                    let (_, label_chirho) =
                        path_chirho.split_once('/').expect("a path in GHC's tree");
                    sources_chirho.insert(
                        label_chirho.to_owned(),
                        (session_chirho.clone(), text_chirho.to_owned()),
                    );
                }
            }
        }
    }
    let measured_chirho: BTreeMap<String, (GhcOutcomeChirho, bool)> = measured_chirho()
        .into_iter()
        .map(|measured_chirho| {
            (
                measured_chirho.label_chirho,
                (
                    measured_chirho.outcome_chirho,
                    measured_chirho.ignore_asserts_chirho,
                ),
            )
        })
        .collect();
    for label_chirho in measured_chirho.keys() {
        let Some(name_chirho) = label_chirho.strip_prefix("controls-chirho/") else {
            continue;
        };
        let (stem_chirho, package_chirho) = name_chirho
            .rsplit_once('.')
            .expect("a control and a package");
        let library_chirho = libraries_chirho
            .iter()
            .find(|library_chirho| library_chirho.package_chirho.name_chirho() == package_chirho)
            .unwrap_or_else(|| panic!("{label_chirho}: {package_chirho} is not embedded"));
        sources_chirho.insert(
            label_chirho.clone(),
            (
                library_chirho
                    .session_chirho(&[])
                    .expect("the package's own flags"),
                read_chirho(&format!("{CONTROLS_CHIRHO}/{stem_chirho}.hs")),
            ),
        );
    }
    for label_chirho in measured_chirho.keys() {
        assert!(
            sources_chirho.contains_key(label_chirho),
            "{label_chirho} was measured and is no source here"
        );
    }

    let mut preprocessed_chirho = 0;
    let mut ignoring_chirho = 0;
    let mut plain_chirho = 0;
    let mut rejected_chirho = 0;
    let mut wrong_chirho = Vec::new();
    for (label_chirho, (session_chirho, text_chirho)) in &sources_chirho {
        let decided_chirho = with_header_chirho(session_chirho, text_chirho)
            .map(|session_chirho| {
                (
                    session_chirho.cpp_chirho,
                    session_chirho.ignore_asserts_chirho,
                )
            })
            .map_err(|error_chirho| error_chirho.kind_chirho);
        let wanted_chirho = measured_chirho.get(label_chirho);
        let right_chirho = match (wanted_chirho, &decided_chirho) {
            (
                Some((
                    GhcOutcomeChirho::EqualChirho(_) | GhcOutcomeChirho::RefusedChirho(..),
                    ignored_chirho,
                )),
                Ok((true, ignores_chirho)),
            ) => {
                preprocessed_chirho += 1;
                ignoring_chirho += usize::from(*ignores_chirho);
                ignores_chirho == ignored_chirho
            }
            (Some((GhcOutcomeChirho::PlainChirho, _)), Ok((false, _))) => {
                plain_chirho += 1;
                true
            }
            (
                Some((GhcOutcomeChirho::SkippedChirho, _)),
                Err(FlagErrorKindChirho::SourceChirho),
            ) => {
                rejected_chirho += 1;
                true
            }
            _ => false,
        };
        if !right_chirho {
            wrong_chirho.push(format!(
                "{label_chirho}: {decided_chirho:?}, and GHC: {wanted_chirho:?}"
            ));
        }
    }
    assert!(wrong_chirho.is_empty(), "{wrong_chirho:#?}");
    assert!(
        preprocessed_chirho > 0,
        "no preprocessed source was decided"
    );
    assert!(
        ignoring_chirho > 0,
        "no run that ignores assertions was decided"
    );
    assert!(
        plain_chirho > 0,
        "no source without the extension was decided"
    );
    assert!(rejected_chirho > 0, "no source GHC rejects was decided");
}

/// A pragma can stand where only the preprocessor shows it. GHC 9.14.1 compiled the first
/// source below, which needs the extension its live branch names, and stopped at the
/// unknown name when the branches were swapped: the flags a source is compiled with are
/// the ones in the preprocessor's output.
#[test]
fn flags_are_read_again_from_the_output_chirho() {
    let library_chirho = plan_chirho(BootPackageChirho::BaseChirho);
    let session_chirho = SessionChirho::default();
    let source_chirho = |condition_chirho: &str| {
        format!(
            "{{-# LANGUAGE CPP #-}}\n#if {condition_chirho}\n{{-# LANGUAGE NoSuchLanguageAtAll #-}}\n\
             #else\n{{-# LANGUAGE UnboxedTuples #-}}\n#endif\nmodule SampleChirho where\n"
        )
    };
    let shown_chirho = source_chirho("defined(NEVER)");
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, &shown_chirho, &session_chirho)
        .expect("a source GHC compiles");
    assert!(ready_chirho.preprocessed_chirho);
    // Each flag once: the output's are set on the flags the source started from.
    assert_eq!(
        ready_chirho.session_chirho.extension_words_chirho,
        ["CPP", "UnboxedTuples"]
    );
    assert!(
        ready_chirho
            .text_chirho
            .contains("\nmodule SampleChirho where\n")
    );
    assert!(!ready_chirho.text_chirho.contains("NoSuchLanguageAtAll"));

    let hidden_chirho = source_chirho("!defined(NEVER)");
    let error_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, &hidden_chirho, &session_chirho)
        .expect_err("an unknown extension");
    assert!(
        matches!(
            &error_chirho,
            SourceErrorChirho::OutputFlagsChirho(flag_chirho)
                if flag_chirho.kind_chirho == FlagErrorKindChirho::SourceChirho
        ),
        "{error_chirho}"
    );

    // GHC reads the output's header a first time on top of the written header's flags.
    // Given `-optP-DSafe=Trustworthy`, GHC 9.14.1 stopped at the source below with its
    // error for two Safe Haskell modes, though the output names only one.
    let rewritten_chirho = "{-# LANGUAGE CPP, Safe #-}\nmodule SampleChirho where\n";
    let mut renaming_chirho = SessionChirho::default();
    renaming_chirho
        .apply_command_line_chirho(&["-optP-DSafe=Trustworthy"])
        .expect("a word for the preprocessor");
    let error_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, rewritten_chirho, &renaming_chirho)
        .expect_err("two Safe Haskell modes");
    assert!(
        matches!(
            &error_chirho,
            SourceErrorChirho::OutputFlagsChirho(flag_chirho)
                if flag_chirho.kind_chirho == FlagErrorKindChirho::SourceChirho
        ),
        "{error_chirho}"
    );
    // Without the macro the same source is compiled, in its one mode.
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, rewritten_chirho, &session_chirho)
        .expect("one Safe Haskell mode");
    assert_eq!(
        ready_chirho.session_chirho.safe_haskell_chirho.as_deref(),
        Some("Safe")
    );
}

/// The header of the source as written decides the run. GHC 9.14.1 left a source without
/// the extension alone, wrote `seenChirho = 7` for the second source below, and left
/// `SEEN` standing in the third, whose pragma only the preprocessor shows.
#[test]
fn the_written_header_decides_the_run_chirho() {
    let library_chirho = plan_chirho(BootPackageChirho::BaseChirho);
    let session_chirho = SessionChirho::default();

    let plain_chirho = "module SampleChirho where\n#if 0\n";
    let left_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, plain_chirho, &session_chirho)
        .expect("a source without the extension");
    assert!(!left_chirho.preprocessed_chirho);
    assert_eq!(left_chirho.text_chirho, plain_chirho);

    let given_chirho = "{-# LANGUAGE CPP #-}\n{-# OPTIONS_GHC -DSEEN=7 #-}\n\
                        module SampleChirho where\nseenChirho = SEEN\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, given_chirho, &session_chirho)
        .expect("a word for the preprocessor");
    assert!(ready_chirho.text_chirho.contains("\nseenChirho = 7\n"));

    let behind_chirho = "{-# LANGUAGE CPP #-}\n#if 1\n{-# OPTIONS_GHC -DSEEN=7 #-}\n#endif\n\
                         module SampleChirho where\nseenChirho = SEEN\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, behind_chirho, &session_chirho)
        .expect("a word the run comes too late for");
    assert!(ready_chirho.text_chirho.contains("\nseenChirho = SEEN\n"));
    assert_eq!(
        ready_chirho.session_chirho.preprocessor_words_chirho,
        ["-DSEEN=7"]
    );

    let optimised_chirho = "{-# LANGUAGE CPP #-}\n{-# OPTIONS_GHC -O #-}\n\
                            #if defined(__GLASGOW_HASKELL_ASSERTS_IGNORED__)\nassertsChirho = \"ignored\"\n#endif\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, optimised_chirho, &session_chirho)
        .expect("an optimised source");
    assert!(
        ready_chirho
            .text_chirho
            .contains("\nassertsChirho = \"ignored\"\n")
    );

    // A directory of the source's own has no place in the plan's list yet.
    let placed_chirho = "{-# LANGUAGE CPP #-}\n{-# OPTIONS_GHC -Iinclude #-}\n";
    let error_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, placed_chirho, &session_chirho)
        .expect_err("a directory with no place");
    assert!(
        matches!(
            &error_chirho,
            SourceErrorChirho::FlagsChirho(flag_chirho)
                if flag_chirho.kind_chirho == FlagErrorKindChirho::UnsupportedChirho
        ),
        "{error_chirho}"
    );
}

/// GHC drops one byte order mark at the very start of a file before its header reader,
/// its preprocessor and its parser see the text. GHC 9.14.1 ran the preprocessor on a
/// source whose `LANGUAGE CPP` stands behind a mark, and stopped at an unknown extension
/// there. The control `ByteOrderMarkChirho` holds its whole output for such a source.
#[test]
fn a_byte_order_mark_is_dropped_first_chirho() {
    let library_chirho = plan_chirho(BootPackageChirho::BaseChirho);
    let session_chirho = SessionChirho::default();

    // With the preprocessor, which drops the mark as clang does.
    let marked_chirho = "\u{feff}{-# LANGUAGE CPP #-}\nmodule SampleChirho where\n\
                         #define MARKED 3\nmarkedChirho = MARKED\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, marked_chirho, &session_chirho)
        .expect("a header behind a mark");
    assert!(ready_chirho.preprocessed_chirho);
    assert!(ready_chirho.text_chirho.contains("\nmarkedChirho = 3\n"));
    assert!(!ready_chirho.text_chirho.contains('\u{feff}'));
    assert_eq!(ready_chirho.dropped_prefix_chirho, 0);

    // Without it, the parser is given the text behind the mark, and is told how far in
    // the file that text starts.
    let plain_chirho = "\u{feff}{-# LANGUAGE MagicHash #-}\nmodule SampleChirho where\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, plain_chirho, &session_chirho)
        .expect("a source behind a mark");
    assert!(!ready_chirho.preprocessed_chirho);
    assert_eq!(
        ready_chirho.session_chirho.extension_words_chirho,
        ["MagicHash"]
    );
    assert_eq!(ready_chirho.dropped_prefix_chirho, '\u{feff}'.len_utf8());
    assert_eq!(
        ready_chirho.text_chirho,
        &plain_chirho[ready_chirho.dropped_prefix_chirho..]
    );
    assert!(
        ready_chirho
            .text_chirho
            .starts_with("{-# LANGUAGE MagicHash")
    );

    // A fault behind the mark is found, at its place in the file as it is stored.
    let faulty_chirho = "\u{feff}{-# LANGUAGE NoSuchLanguageAtAll #-}\n";
    let error_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, faulty_chirho, &session_chirho)
        .expect_err("an unknown extension behind a mark");
    let SourceErrorChirho::FlagsChirho(flag_chirho) = &error_chirho else {
        panic!("{error_chirho}");
    };
    assert_eq!(flag_chirho.kind_chirho, FlagErrorKindChirho::SourceChirho);
    let (start_chirho, end_chirho) = flag_chirho.span_chirho.expect("a place in the source");
    assert_eq!(
        &faulty_chirho[start_chirho..end_chirho],
        "NoSuchLanguageAtAll"
    );

    // A source without a mark is given as it is.
    let unmarked_chirho = "module SampleChirho where\n";
    let ready_chirho = library_chirho
        .ready_chirho(SAMPLE_CHIRHO, unmarked_chirho, &session_chirho)
        .expect("a source without a mark");
    assert_eq!(
        (
            ready_chirho.dropped_prefix_chirho,
            &*ready_chirho.text_chirho
        ),
        (0, unmarked_chirho)
    );
}

/// A `.hsc` file is not Haskell yet: hsc2hs reads it in typing mode before a line of it
/// is taken for Haskell, and the module is marked so that nothing of it is credited
/// beyond typed. Every `.hsc` module the target builds is read that way. A name that ends
/// as no source does is still refused by its name before anything of the file is read.
#[test]
fn hsc_sources_are_read_in_typing_mode_chirho() {
    let mut read_chirho = Vec::new();
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho = plan_chirho(package_chirho);
        let session_chirho = library_chirho
            .session_chirho(&[])
            .expect("the package's own flags");
        for module_chirho in library_chirho.modules_chirho() {
            let Some(source_chirho) = library_chirho.module_source_chirho(module_chirho) else {
                continue;
            };
            assert_eq!(
                SourceKindChirho::of_path_chirho(&source_chirho.path_chirho),
                Some(source_chirho.kind_chirho),
                "{module_chirho}"
            );
            if source_chirho.kind_chirho != SourceKindChirho::HscChirho {
                continue;
            }
            let ready_chirho = library_chirho
                .ready_chirho(
                    &source_chirho.path_chirho,
                    source_chirho.text_chirho,
                    &session_chirho,
                )
                .unwrap_or_else(|error_chirho| panic!("{module_chirho}: {error_chirho}"));
            assert_eq!(
                ready_chirho
                    .hsc_chirho
                    .map(|reading_chirho| reading_chirho.mode_chirho),
                Some(HscModeChirho::TypingChirho),
                "{module_chirho}"
            );
            read_chirho.push(module_chirho.to_owned());
        }
    }
    // Two whose headers turn the CPP extension on, so that the preprocessor runs on what
    // hsc2hs wrote.
    for module_chirho in ["GHC.Internal.Clock", "System.CPUTime.Posix.ClockGetTime"] {
        assert!(
            read_chirho
                .iter()
                .any(|read_chirho| read_chirho == module_chirho),
            "{module_chirho} is not among {read_chirho:?}"
        );
    }
    assert_eq!(read_chirho.len(), 26, "{read_chirho:?}");

    // The name decides, whatever the text is: nothing of a refused file is read.
    let library_chirho = plan_chirho(BootPackageChirho::BaseChirho);
    let session_chirho = SessionChirho::default();
    let unread_chirho = "{-# LANGUAGE NoSuchLanguageAtAll #-}\n#error not read\n";
    let refused_chirho = |name_chirho: &str| {
        library_chirho
            .ready_chirho(name_chirho, unread_chirho, &session_chirho)
            .expect_err("a source that is not read")
    };
    for name_chirho in [
        "src/SampleChirho.lhs",
        "src/SampleChirho.hsig",
        "src/SampleChirho",
        "SampleChirho.h",
    ] {
        assert_eq!(
            refused_chirho(name_chirho),
            SourceErrorChirho::UnsupportedKindChirho,
            "{name_chirho}"
        );
    }
    // The same text under a `.hsc` name stops at its `#error` in hsc2hs, before its
    // header is read as Haskell; under a Haskell name its header faults it.
    match refused_chirho("src/SampleChirho.hsc") {
        SourceErrorChirho::HscChirho(error_chirho) => {
            assert_eq!(error_chirho.kind_chirho, HscErrorKindChirho::SourceChirho);
            assert_eq!(error_chirho.line_chirho, 2, "{error_chirho}");
        }
        other_chirho => panic!("{other_chirho:?}"),
    }
    for name_chirho in [SAMPLE_CHIRHO, "src/SampleChirho.hs-boot"] {
        assert!(
            matches!(
                refused_chirho(name_chirho),
                SourceErrorChirho::FlagsChirho(_)
            ),
            "{name_chirho}"
        );
    }
    // Without the `#error`, the header hsc2hs passes on is read as any header is.
    let header_chirho = library_chirho
        .ready_chirho(
            "src/SampleChirho.hsc",
            "{-# LANGUAGE NoSuchLanguageAtAll #-}\nmodule SampleChirho where\n",
            &session_chirho,
        )
        .expect_err("a faulty header");
    assert!(
        matches!(header_chirho, SourceErrorChirho::FlagsChirho(_)),
        "{header_chirho:?}"
    );
}

/// A package's flags are its cabal file's, after the ones the caller passes first.
#[test]
fn a_package_has_its_cabal_files_flags_chirho() {
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let name_chirho = package_chirho.name_chirho();
        let session_chirho = plan_chirho(package_chirho)
            .session_chirho(&[])
            .unwrap_or_else(|error_chirho| panic!("{name_chirho}: {error_chirho}"));
        assert!(
            !session_chirho.cpp_chirho && !session_chirho.ignore_asserts_chirho,
            "{name_chirho}"
        );
        let names_chirho = &session_chirho.extension_words_chirho;
        assert!(
            names_chirho
                .iter()
                .any(|word_chirho| word_chirho == "Haskell2010"),
            "{name_chirho}: {names_chirho:?}"
        );
        assert_eq!(
            names_chirho
                .iter()
                .any(|word_chirho| word_chirho == "NoImplicitPrelude"),
            package_chirho != BootPackageChirho::GhcPrimChirho,
            "{name_chirho}: {names_chirho:?}"
        );
        assert_eq!(
            session_chirho.this_unit_id_chirho.as_deref(),
            (package_chirho == BootPackageChirho::GhcInternalChirho).then_some("ghc-internal"),
            "{name_chirho}"
        );
    }
    let library_chirho = plan_chirho(BootPackageChirho::BaseChirho);
    assert!(
        library_chirho
            .session_chirho(&["-O"])
            .expect("an optimised build")
            .ignore_asserts_chirho
    );
    // A word of the caller's that is not read yet is refused, not passed over.
    let error_chirho = library_chirho
        .session_chirho(&["-prof"])
        .expect_err("a way of building that is not read yet");
    assert_eq!(
        error_chirho.kind_chirho,
        FlagErrorKindChirho::UnsupportedChirho
    );
}
