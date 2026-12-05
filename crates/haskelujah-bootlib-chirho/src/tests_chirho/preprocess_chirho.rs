// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What an embedded package makes of its sources against what GHC 9.14.1 did with the
//! same ones: every library source, and the controls.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::collections::BTreeSet;
use std::fs;

use haskelujah_cpp_chirho::{
    CppErrorChirho, CppErrorKindChirho, FileReaderChirho, LimitsChirho, ReadFileChirho,
};
use haskelujah_flags_chirho::{FlagErrorKindChirho, SessionChirho};

use super::{
    CONTROLS_CHIRHO, EXPECTED_CHIRHO, GhcOutcomeChirho, crate_path_chirho, measured_chirho,
    names_in_chirho, plan_chirho, read_chirho, sha256_chirho,
};
use crate::{
    BootLibraryChirho, BootPackageChirho, SourceErrorChirho, SourceOptionsChirho,
    embedded_below_chirho, embedded_file_chirho,
};

/// What a source adds when it adds nothing.
const NO_OPTIONS_CHIRHO: SourceOptionsChirho<'static> = SourceOptionsChirho {
    cpp_options_chirho: &[],
    ignore_asserts_chirho: false,
};

/// A line marker with the absolute path in it cut down to the file's name, exactly as
/// `compare_ghc_chirho.py` cuts GHC's output: the directories of an installation, or of
/// the embedded tree, are in neither side then.
fn portable_line_chirho(line_chirho: &str) -> String {
    let cut_chirho = || {
        let rest_chirho = line_chirho.strip_prefix("# ")?;
        let (number_chirho, rest_chirho) = rest_chirho.split_once(" \"")?;
        let (name_chirho, flags_chirho) = rest_chirho.rsplit_once('"')?;
        let digits_chirho = |text_chirho: &str| {
            !text_chirho.is_empty()
                && text_chirho
                    .bytes()
                    .all(|byte_chirho| byte_chirho.is_ascii_digit())
        };
        let flags_fit_chirho = match flags_chirho.strip_prefix(' ') {
            Some(numbers_chirho) => numbers_chirho.split(' ').all(digits_chirho),
            None => flags_chirho.is_empty(),
        };
        if !digits_chirho(number_chirho) || !flags_fit_chirho || !name_chirho.starts_with('/') {
            return None;
        }
        let (_, file_chirho) = name_chirho.rsplit_once('/')?;
        Some(format!("# {number_chirho} \"{file_chirho}\"{flags_chirho}"))
    };
    cut_chirho().unwrap_or_else(|| line_chirho.to_owned())
}

fn portable_chirho(output_chirho: &str) -> String {
    let lines_chirho: Vec<String> = output_chirho
        .split('\n')
        .map(portable_line_chirho)
        .collect();
    lines_chirho.join("\n")
}

#[test]
fn only_absolute_marker_paths_are_cut_chirho() {
    let output_chirho = "# 1 \"/a/b/ghcversion.h\" 1\n# 12 \"/opt/x y/MachDeps.h\"\n# 3 \"src/A.hs\" 2\n\
                         # 2 \"<built-in>\" 2\nx = \"# 1 \\\"/a/b\\\"\"\n#  4 \"/a/b\"\n# 5 \"/a/b\" x\n";
    let cut_chirho = "# 1 \"ghcversion.h\" 1\n# 12 \"MachDeps.h\"\n# 3 \"src/A.hs\" 2\n\
                      # 2 \"<built-in>\" 2\nx = \"# 1 \\\"/a/b\\\"\"\n#  4 \"/a/b\"\n# 5 \"/a/b\" x\n";
    assert_eq!(portable_chirho(output_chirho), cut_chirho);
}

fn libraries_chirho() -> Vec<BootLibraryChirho> {
    BootPackageChirho::ALL_CHIRHO
        .into_iter()
        .map(plan_chirho)
        .collect()
}

/// Every library source is made ready as GHC made it ready. One GHC ran its preprocessor
/// on comes out as the same bytes, and the one its clang refused is refused in the same
/// file at the same line. One GHC ran no preprocessor on is left as it is written, and
/// one GHC rejected is a fault of the source here. Nothing but the embedded files is
/// read, and nothing is fed by hand: the source's own header says whether the
/// preprocessor runs, with which words, and whether assertions are ignored.
#[test]
fn embedded_sources_preprocess_as_ghc_did_chirho() {
    let libraries_chirho = libraries_chirho();
    let mut equal_chirho = 0;
    let mut refused_chirho = 0;
    let mut plain_chirho = 0;
    let mut rejected_chirho = 0;
    let mut wrong_chirho = Vec::new();
    for measured_chirho in measured_chirho() {
        let label_chirho = &measured_chirho.label_chirho;
        let Some(in_libraries_chirho) = label_chirho.strip_prefix("libraries/") else {
            continue;
        };
        let (package_chirho, path_chirho) = in_libraries_chirho
            .split_once('/')
            .expect("a package and a path");
        let library_chirho = libraries_chirho
            .iter()
            .find(|library_chirho| library_chirho.package_chirho.name_chirho() == package_chirho)
            .unwrap_or_else(|| {
                panic!("{label_chirho}: {package_chirho} is not an embedded package")
            });
        let whole_chirho = format!(
            "{}/{path_chirho}",
            library_chirho.package_chirho.root_chirho()
        );
        let text_chirho = embedded_file_chirho(&whole_chirho)
            .unwrap_or_else(|| panic!("{whole_chirho} is not embedded"));
        let session_chirho = library_chirho
            .session_chirho(&[])
            .expect("the package's own flags");
        let result_chirho = library_chirho.ready_chirho(path_chirho, text_chirho, &session_chirho);
        match (&measured_chirho.outcome_chirho, result_chirho) {
            (GhcOutcomeChirho::EqualChirho(hash_chirho), Ok(ready_chirho))
                if ready_chirho.preprocessed_chirho
                    && sha256_chirho(portable_chirho(&ready_chirho.text_chirho).as_bytes())
                        == *hash_chirho =>
            {
                equal_chirho += 1;
            }
            (
                GhcOutcomeChirho::RefusedChirho(file_chirho, line_chirho),
                Err(SourceErrorChirho::PreprocessorChirho(error_chirho)),
            ) if error_chirho.kind_chirho == CppErrorKindChirho::SourceChirho
                && error_chirho.file_chirho == *file_chirho
                && error_chirho.line_chirho == *line_chirho =>
            {
                refused_chirho += 1;
            }
            (GhcOutcomeChirho::PlainChirho, Ok(ready_chirho))
                if !ready_chirho.preprocessed_chirho && ready_chirho.text_chirho == text_chirho =>
            {
                plain_chirho += 1;
            }
            (
                GhcOutcomeChirho::SkippedChirho,
                Err(SourceErrorChirho::FlagsChirho(error_chirho)),
            ) if error_chirho.kind_chirho == FlagErrorKindChirho::SourceChirho => {
                rejected_chirho += 1;
            }
            (wanted_chirho, Ok(_)) => {
                wrong_chirho.push(format!(
                    "{label_chirho}: an output that is not GHC's ({wanted_chirho:?})"
                ));
            }
            (wanted_chirho, Err(error_chirho)) => {
                wrong_chirho.push(format!(
                    "{label_chirho}: {error_chirho} ({wanted_chirho:?})"
                ));
            }
        }
    }
    assert!(wrong_chirho.is_empty(), "{wrong_chirho:#?}");
    assert!(equal_chirho > 0, "no source was compared");
    assert!(refused_chirho > 0, "no refusal was compared");
    assert!(
        plain_chirho > 0,
        "no source without the extension was compared"
    );
    assert!(rejected_chirho > 0, "no source GHC rejects was compared");
}

/// Every embedded Haskell source was given to GHC, whatever its file is called and
/// wherever it lies, so the comparison leaves no source out.
#[test]
fn every_source_was_measured_chirho() {
    let mut sources_chirho = BTreeSet::new();
    for library_chirho in libraries_chirho() {
        let root_chirho = library_chirho.package_chirho.root_chirho();
        for directory_chirho in &library_chirho.library_chirho.hs_source_dirs_chirho {
            let below_chirho = if directory_chirho == "." {
                root_chirho.to_owned()
            } else {
                format!("{root_chirho}/{directory_chirho}")
            };
            for (path_chirho, _) in embedded_below_chirho(&below_chirho) {
                if path_chirho.ends_with(".hs") || path_chirho.ends_with(".hs-boot") {
                    let (_, in_tree_chirho) =
                        path_chirho.split_once('/').expect("a path in GHC's tree");
                    sources_chirho.insert(in_tree_chirho.to_owned());
                }
            }
        }
    }
    let measured_chirho: BTreeSet<String> = measured_chirho()
        .into_iter()
        .map(|measured_chirho| measured_chirho.label_chirho)
        .filter(|label_chirho| label_chirho.starts_with("libraries/"))
        .collect();
    assert!(!measured_chirho.is_empty());
    assert_eq!(sources_chirho, measured_chirho);
}

/// A control as GHC was given it: its package's plan, its text, the preprocessor words of
/// its `.args` file, and a reader that finds a file of the controls' directory before any
/// embedded one, because GHC was started in that directory.
fn with_control_chirho<T>(
    stem_chirho: &str,
    package_chirho: BootPackageChirho,
    run_chirho: impl FnOnce(&BootLibraryChirho, &str, &[&str], &dyn FileReaderChirho) -> T,
) -> T {
    let library_chirho = plan_chirho(package_chirho);
    let source_chirho = read_chirho(&format!("{CONTROLS_CHIRHO}/{stem_chirho}.hs"));
    // One preprocessor word a line, as the comparison passes them to GHC.
    let arguments_file_chirho = crate_path_chirho(&format!("{CONTROLS_CHIRHO}/{stem_chirho}.args"));
    let arguments_chirho = if arguments_file_chirho.is_file() {
        fs::read_to_string(&arguments_file_chirho).expect("the options of a control")
    } else {
        String::new()
    };
    let words_chirho: Vec<&str> = arguments_chirho
        .lines()
        .filter(|line_chirho| !line_chirho.is_empty())
        .collect();
    let embedded_chirho = library_chirho.reader_chirho();
    let reader_chirho = |path_chirho: &str| -> Option<ReadFileChirho> {
        let name_chirho = path_chirho.strip_prefix("./").unwrap_or(path_chirho);
        let beside_chirho = crate_path_chirho(&format!("{CONTROLS_CHIRHO}/{name_chirho}"));
        if !name_chirho.is_empty() && !name_chirho.contains('/') && beside_chirho.is_file() {
            return Some(ReadFileChirho {
                identity_chirho: format!("{CONTROLS_CHIRHO}/{name_chirho}"),
                text_chirho: fs::read_to_string(&beside_chirho).expect("a file beside the control"),
            });
        }
        embedded_chirho.read_chirho(path_chirho)
    };
    run_chirho(
        &library_chirho,
        &source_chirho,
        &words_chirho,
        &reader_chirho,
    )
}

/// Runs a control through the preprocessor entry, with the assertion setting said by
/// hand.
fn control_chirho(
    stem_chirho: &str,
    package_chirho: BootPackageChirho,
    ignore_asserts_chirho: bool,
) -> Result<String, CppErrorChirho> {
    with_control_chirho(
        stem_chirho,
        package_chirho,
        |library_chirho, source_chirho, words_chirho, reader_chirho| {
            library_chirho.preprocess_with_chirho(
                &format!("{stem_chirho}.hs"),
                source_chirho,
                &SourceOptionsChirho {
                    cpp_options_chirho: words_chirho,
                    ignore_asserts_chirho,
                },
                reader_chirho,
            )
        },
    )
}

/// Makes a control ready as a module of the package is made ready: its preprocessor
/// words go in front of the package's flags as `-optP` words, which is how GHC was given
/// them. Gives whether the preprocessor ran, and the text for the parser.
fn ready_control_chirho(
    stem_chirho: &str,
    package_chirho: BootPackageChirho,
) -> Result<(bool, String), SourceErrorChirho> {
    with_control_chirho(
        stem_chirho,
        package_chirho,
        |library_chirho, source_chirho, words_chirho, reader_chirho| {
            let given_chirho: Vec<String> = words_chirho
                .iter()
                .map(|word_chirho| format!("-optP{word_chirho}"))
                .collect();
            let given_chirho: Vec<&str> = given_chirho.iter().map(String::as_str).collect();
            let session_chirho: SessionChirho = library_chirho
                .session_chirho(&given_chirho)
                .expect("the words of a control and the package's flags");
            library_chirho
                .ready_with_chirho(
                    &format!("{stem_chirho}.hs"),
                    source_chirho,
                    &session_chirho,
                    reader_chirho,
                )
                .map(|ready_chirho| {
                    (
                        ready_chirho.preprocessed_chirho,
                        ready_chirho.text_chirho.into_owned(),
                    )
                })
        },
    )
}

/// The controls come out as GHC's own outputs, which are kept as text. Each control was
/// run as a source of ghc-internal and as a source of base, and nothing else is kept.
/// A control is made ready as a module is: its own header says that the preprocessor
/// runs and whether assertions are ignored.
#[test]
fn controls_preprocess_as_ghc_did_chirho() {
    let mut compared_chirho = BTreeSet::new();
    for measured_chirho in measured_chirho() {
        let Some(name_chirho) = measured_chirho
            .label_chirho
            .strip_prefix("controls-chirho/")
        else {
            continue;
        };
        let (stem_chirho, package_chirho) = name_chirho
            .rsplit_once('.')
            .expect("a control and a package");
        let package_chirho = BootPackageChirho::named_chirho(package_chirho).unwrap_or_else(|| {
            panic!("{name_chirho}: {package_chirho} is not an embedded package")
        });
        let expected_chirho = read_chirho(&format!("{EXPECTED_CHIRHO}/{name_chirho}.expected"));
        assert_eq!(
            measured_chirho.outcome_chirho,
            GhcOutcomeChirho::EqualChirho(sha256_chirho(expected_chirho.as_bytes())),
            "{name_chirho}"
        );
        let (preprocessed_chirho, output_chirho) =
            ready_control_chirho(stem_chirho, package_chirho)
                .unwrap_or_else(|error_chirho| panic!("{name_chirho}: {error_chirho}"));
        assert!(preprocessed_chirho, "{name_chirho}");
        assert_eq!(
            portable_chirho(&output_chirho),
            expected_chirho,
            "{name_chirho}"
        );
        compared_chirho.insert(format!("{name_chirho}.expected"));
    }
    let controls_chirho = names_in_chirho(CONTROLS_CHIRHO);
    let wanted_chirho: BTreeSet<String> = controls_chirho
        .iter()
        .filter_map(|file_chirho| file_chirho.strip_suffix(".hs"))
        .flat_map(|stem_chirho| {
            ["ghc-internal", "base"]
                .map(|package_chirho| format!("{stem_chirho}.{package_chirho}.expected"))
        })
        .collect();
    assert!(!wanted_chirho.is_empty());
    assert_eq!(compared_chirho, wanted_chirho);
    let kept_chirho: BTreeSet<String> = names_in_chirho(EXPECTED_CHIRHO).into_iter().collect();
    assert_eq!(kept_chirho, wanted_chirho);
}

/// What GHC's outputs for the controls say: a source sees the version macros of the
/// packages its own package depends on and of no other, the target's platform macros and
/// configured headers, its package's own preprocessor options, and the text of a header
/// forced in front of it.
#[test]
fn controls_show_what_a_source_sees_chirho() {
    let shown_chirho = |name_chirho: &str, lines_chirho: &[&str], absent_chirho: &[&str]| {
        let expected_chirho = read_chirho(&format!("{EXPECTED_CHIRHO}/{name_chirho}.expected"));
        let present_chirho: BTreeSet<&str> = expected_chirho.lines().collect();
        for line_chirho in lines_chirho {
            assert!(
                present_chirho.contains(line_chirho),
                "{name_chirho} lacks the line {line_chirho:?}"
            );
        }
        for text_chirho in absent_chirho {
            assert!(
                !expected_chirho.contains(text_chirho),
                "{name_chirho} has {text_chirho:?}"
            );
        }
    };
    shown_chirho(
        "PackageVersionsChirho.ghc-internal",
        &[
            "rtsChirho = \"1.0.3\"",
            "ghcInternalChirho = \"not seen\"",
            "ghcPrimChirho = \"not seen\"",
            "baseChirho = \"not seen\"",
        ],
        &[],
    );
    shown_chirho(
        "PackageVersionsChirho.base",
        &[
            "rtsChirho = \"not seen\"",
            "ghcInternalChirho = \"9.1401.0\"",
            "ghcPrimChirho = \"0.13.1\"",
            "baseChirho = \"not seen\"",
        ],
        &[],
    );
    let platform_chirho = [
        "assemblerChirho = 1",
        "hostChirho = \"aarch64-darwin\"",
        "buildChirho = \"aarch64-darwin\"",
        "codeChirho = (1, 1, 1)",
        "mioChirho = 1",
        "glasgowChirho = (914, 1, \"9.14.1\")",
        "wordChirho = (64, 8, 8)",
        "typesChirho = (Int32, Word64, Int8, Double)",
        "valuesChirho = (35, 2, 0)",
        "eventsChirho = \"kqueue and poll\"",
    ];
    let never_chirho = ["otherHostChirho", "winioChirho", "assertsIgnoredChirho"];
    shown_chirho(
        "PlatformChirho.ghc-internal",
        &platform_chirho,
        &never_chirho,
    );
    shown_chirho(
        "PlatformChirho.ghc-internal",
        &["bignumChirho = \"native\""],
        &[],
    );
    shown_chirho("PlatformChirho.base", &platform_chirho, &never_chirho);
    shown_chirho("PlatformChirho.base", &["bignumChirho = \"not said\""], &[]);
    for name_chirho in [
        "ForcedIncludeChirho.ghc-internal",
        "ForcedIncludeChirho.base",
    ] {
        shown_chirho(
            name_chirho,
            &[
                "module ForcedChirho where",
                "helperChirho = 7",
                "valueChirho = helperChirho + 7",
            ],
            &["SEVEN"],
        );
    }
    for name_chirho in [
        "AssertsIgnoredChirho.ghc-internal",
        "AssertsIgnoredChirho.base",
    ] {
        shown_chirho(name_chirho, &["assertsChirho = \"ignored\""], &[]);
    }
    // The control starts with a byte order mark, and GHC's output has none.
    assert!(
        read_chirho(&format!("{CONTROLS_CHIRHO}/ByteOrderMarkChirho.hs")).starts_with('\u{feff}')
    );
    for name_chirho in [
        "ByteOrderMarkChirho.ghc-internal",
        "ByteOrderMarkChirho.base",
    ] {
        shown_chirho(
            name_chirho,
            &["module ByteOrderMarkChirho where", "markedChirho = 3"],
            &["\u{feff}", "MARKED"],
        );
    }
}

/// What the caller gives the entry decides the run: nothing stands in for an input that
/// is left out, and what the entry cannot do is told apart from a fault of the source.
#[test]
fn the_entry_takes_its_inputs_from_the_caller_chirho() {
    // The same control, with and without the setting GHC took from its own pragma.
    let asserts_chirho = |ignore_asserts_chirho: bool| {
        control_chirho(
            "AssertsIgnoredChirho",
            BootPackageChirho::BaseChirho,
            ignore_asserts_chirho,
        )
        .expect("the control")
    };
    assert!(asserts_chirho(true).contains("\nassertsChirho = \"ignored\"\n"));
    assert!(asserts_chirho(false).contains("\nassertsChirho = \"checked\"\n"));

    let library_chirho = plan_chirho(BootPackageChirho::GhcInternalChirho);
    let outcome_chirho = |text_chirho: &str, options_chirho: &SourceOptionsChirho<'_>| {
        library_chirho
            .preprocess_chirho("src/SampleChirho.hs", text_chirho, options_chirho)
            .map(|_| ())
            .map_err(|error_chirho| {
                (
                    error_chirho.file_chirho,
                    error_chirho.line_chirho,
                    error_chirho.kind_chirho,
                )
            })
    };
    assert_eq!(
        outcome_chirho("sampleChirho = 1\n", &NO_OPTIONS_CHIRHO),
        Ok(())
    );
    // A header that is nowhere is the source's fault, at the line that names it.
    assert_eq!(
        outcome_chirho("\n#include \"NoSuchHeaderChirho.h\"\n", &NO_OPTIONS_CHIRHO),
        Err((
            "src/SampleChirho.hs".to_owned(),
            2,
            CppErrorKindChirho::SourceChirho
        ))
    );
    // A preprocessor word this one does not reproduce is not passed over.
    let unknown_word_chirho = SourceOptionsChirho {
        cpp_options_chirho: &["-imacros", "x.h"],
        ignore_asserts_chirho: false,
    };
    let refused_chirho = outcome_chirho("sampleChirho = 1\n", &unknown_word_chirho);
    assert!(
        matches!(
            refused_chirho,
            Err((_, _, CppErrorKindChirho::UnsupportedChirho))
        ),
        "{refused_chirho:?}"
    );
}

/// A run ends at the plan's bounds, and running into one is a result about resources,
/// not a fault of the source.
#[test]
fn a_run_ends_at_the_plans_bounds_chirho() {
    let mut library_chirho = plan_chirho(BootPackageChirho::GhcInternalChirho);
    let source_chirho = library_chirho
        .module_source_chirho("GHC.Internal.Float.ConversionUtils")
        .expect("an embedded module");
    let run_chirho = |library_chirho: &BootLibraryChirho| {
        library_chirho.preprocess_chirho(
            &source_chirho.path_chirho,
            source_chirho.text_chirho,
            &NO_OPTIONS_CHIRHO,
        )
    };
    assert!(run_chirho(&library_chirho).is_ok());
    for bounds_chirho in [
        LimitsChirho {
            max_work_chirho: 100,
            ..LimitsChirho::DEFAULT_CHIRHO
        },
        LimitsChirho {
            max_file_bytes_chirho: 1_000,
            ..LimitsChirho::DEFAULT_CHIRHO
        },
        LimitsChirho {
            max_output_bytes_chirho: 1_000,
            ..LimitsChirho::DEFAULT_CHIRHO
        },
    ] {
        library_chirho.limits_chirho = bounds_chirho;
        let error_chirho = run_chirho(&library_chirho).expect_err("a run past its bounds");
        assert_eq!(
            error_chirho.kind_chirho,
            CppErrorKindChirho::LimitChirho,
            "{bounds_chirho:?}"
        );
    }
}
