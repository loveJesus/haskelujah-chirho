// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! hsc2hs typing mode against the hsc2hs of GHC 9.14.1. `hsc2hs_chirho.py` kept what that
//! hsc2hs did with every `.hsc` file of the embedded libraries and with every control in
//! `reference-chirho/hsc-controls-chirho/`, and what it measured of the headers typing
//! mode stands in for.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

use std::collections::{BTreeMap, BTreeSet};

use super::{TARGET_CHIRHO, names_in_chirho, plan_chirho, read_chirho, sha256_chirho};
use crate::hsc_chirho::GLASGOW_HASKELL_CHIRHO;
use crate::hsc_chirho::c_text_chirho::{identifiers_chirho, without_comments_chirho};
use crate::hsc_chirho::premise_chirho::{
    HscPremisesChirho, RUNTIME_HEADERS_CHIRHO, configured_names_chirho, is_platform_family_chirho,
};
use crate::{
    BootLibraryChirho, BootPackageChirho, HscErrorChirho, HscErrorKindChirho, HscOutputChirho,
    PlaceholderKindChirho, SourceKindChirho, embedded_below_chirho, embedded_file_chirho,
};

const KEPT_CHIRHO: &str = "reference-chirho/hsc2hs-9.14.1-aarch64-darwin-chirho.txt";
const HSC_CONTROLS_CHIRHO: &str = "hsc-controls-chirho";
/// The package whose plan the controls are read with, as the script gave them to hsc2hs.
const CONTROL_PACKAGE_CHIRHO: BootPackageChirho = BootPackageChirho::GhcInternalChirho;

/// What hsc2hs did with a file.
#[derive(Debug)]
enum WroteChirho {
    /// It wrote Haskell. The SHA-256 of what typing mode writes for the file and of what
    /// hsc2hs wrote, and each value hsc2hs computed, in the order of the output.
    WrittenChirho {
        typing_chirho: String,
        ghc_chirho: String,
        values_chirho: Vec<(String, i128)>,
    },
    /// It, or its C compiler, stopped in this file at this line.
    RefusedChirho(String, i64),
}

/// What `hsc2hs_chirho.py` kept.
#[derive(Debug, Default)]
struct KeptChirho {
    options_chirho: BTreeMap<String, Vec<String>>,
    measured_chirho: Vec<String>,
    /// Each header that is not embedded, with its kind: `runtime configured`, `runtime`,
    /// `system` or `absent`.
    headers_chirho: BTreeMap<String, String>,
    /// What each header changes: a name's definition, or `None` for a name it leaves
    /// undefined.
    changes_chirho: BTreeMap<String, BTreeMap<String, Option<String>>>,
    /// Every file, by label, in the kept order.
    files_chirho: Vec<(String, WroteChirho)>,
}

fn kept_chirho() -> KeptChirho {
    let mut kept_chirho = KeptChirho::default();
    let mut counts_chirho = Vec::new();
    for line_chirho in read_chirho(KEPT_CHIRHO).lines() {
        let words_chirho: Vec<&str> = line_chirho.split(' ').collect();
        let owned_chirho = |words_chirho: &[&str]| words_chirho.join(" ");
        match words_chirho.as_slice() {
            ["cc" | "sdk", ..] => {}
            ["options", package_chirho, options_chirho @ ..] => {
                kept_chirho.options_chirho.insert(
                    (*package_chirho).to_owned(),
                    options_chirho
                        .iter()
                        .map(|option_chirho| (*option_chirho).to_owned())
                        .collect(),
                );
            }
            ["measured", name_chirho] => {
                kept_chirho.measured_chirho.push((*name_chirho).to_owned())
            }
            ["header", name_chirho, kind_chirho @ ..] => {
                kept_chirho
                    .headers_chirho
                    .insert((*name_chirho).to_owned(), owned_chirho(kind_chirho));
            }
            ["define", header_chirho, name_chirho, value_chirho @ ..] => {
                kept_chirho
                    .changes_chirho
                    .entry((*header_chirho).to_owned())
                    .or_default()
                    .insert((*name_chirho).to_owned(), Some(owned_chirho(value_chirho)));
            }
            ["undefine", header_chirho, name_chirho] => {
                kept_chirho
                    .changes_chirho
                    .entry((*header_chirho).to_owned())
                    .or_default()
                    .insert((*name_chirho).to_owned(), None);
            }
            [
                "written",
                label_chirho,
                typing_chirho,
                ghc_chirho,
                count_chirho,
            ] => {
                counts_chirho.push(count_chirho.parse::<usize>().expect("a number of values"));
                kept_chirho.files_chirho.push((
                    (*label_chirho).to_owned(),
                    WroteChirho::WrittenChirho {
                        typing_chirho: (*typing_chirho).to_owned(),
                        ghc_chirho: (*ghc_chirho).to_owned(),
                        values_chirho: Vec::new(),
                    },
                ));
            }
            ["value", kind_chirho, number_chirho] => {
                let Some((_, WroteChirho::WrittenChirho { values_chirho, .. })) =
                    kept_chirho.files_chirho.last_mut()
                else {
                    panic!("the line {line_chirho:?} follows no written file");
                };
                values_chirho.push((
                    (*kind_chirho).to_owned(),
                    number_chirho.parse().expect("a value"),
                ));
            }
            ["refused", label_chirho, place_chirho] => {
                let (file_chirho, number_chirho) =
                    place_chirho.rsplit_once(':').expect("a file and a line");
                counts_chirho.push(0);
                kept_chirho.files_chirho.push((
                    (*label_chirho).to_owned(),
                    WroteChirho::RefusedChirho(
                        file_chirho.to_owned(),
                        number_chirho.parse().expect("a line number"),
                    ),
                ));
            }
            _ => panic!("the line {line_chirho:?} of the hsc2hs measurement is not understood"),
        }
    }
    for ((label_chirho, wrote_chirho), count_chirho) in
        kept_chirho.files_chirho.iter().zip(counts_chirho)
    {
        if let WroteChirho::WrittenChirho { values_chirho, .. } = wrote_chirho {
            assert_eq!(values_chirho.len(), count_chirho, "{label_chirho}");
        }
    }
    kept_chirho
}

/// The text GHC's template prints for a value (`template-hsc.h`).
fn ghc_form_chirho(kind_chirho: PlaceholderKindChirho, number_chirho: i128) -> String {
    match kind_chirho {
        PlaceholderKindChirho::SizeChirho | PlaceholderKindChirho::OffsetChirho => {
            format!("({number_chirho})")
        }
        PlaceholderKindChirho::PeekChirho => {
            format!("(\\hsc_ptr -> peekByteOff hsc_ptr {number_chirho})")
        }
        PlaceholderKindChirho::PokeChirho => {
            format!("(\\hsc_ptr -> pokeByteOff hsc_ptr {number_chirho})")
        }
        PlaceholderKindChirho::PtrChirho => {
            format!("(\\hsc_ptr -> hsc_ptr `plusPtr` {number_chirho})")
        }
        PlaceholderKindChirho::EnumChirho if number_chirho < 0 => format!("({number_chirho})"),
        PlaceholderKindChirho::ConstChirho
        | PlaceholderKindChirho::AlignmentChirho
        | PlaceholderKindChirho::EnumChirho => number_chirho.to_string(),
    }
}

/// How typing mode stood to what hsc2hs did with a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgreementChirho {
    /// Both wrote the file: typing mode's output is the one kept, its placeholders stand
    /// where hsc2hs's values stand, and with those values in them it is hsc2hs's output.
    WrittenChirho,
    /// Both refused the file, hsc2hs's C compiler at the line typing mode names.
    RefusedChirho,
    /// hsc2hs's C compiler refused a value only it computes, which typing mode wrote as a
    /// placeholder on that line.
    BeyondTypingChirho,
    /// Typing mode does not read what the file asks for.
    GapChirho,
}

/// Compares typing mode's result for a file with what hsc2hs did, or says what is wrong.
fn agreement_chirho(
    result_chirho: &Result<HscOutputChirho, HscErrorChirho>,
    wrote_chirho: &WroteChirho,
) -> Result<AgreementChirho, String> {
    match (result_chirho, wrote_chirho) {
        (Err(error_chirho), _)
            if error_chirho.kind_chirho == HscErrorKindChirho::UnsupportedChirho =>
        {
            Ok(AgreementChirho::GapChirho)
        }
        (
            Ok(output_chirho),
            WroteChirho::WrittenChirho {
                typing_chirho,
                ghc_chirho,
                values_chirho,
            },
        ) => {
            let text_chirho = &output_chirho.text_chirho;
            if sha256_chirho(text_chirho.as_bytes()) != *typing_chirho {
                return Err(format!("typing mode wrote another text:\n{text_chirho}"));
            }
            let placeholders_chirho = &output_chirho.reading_chirho.placeholders_chirho;
            let kinds_chirho: Vec<&str> = placeholders_chirho
                .iter()
                .map(|placeholder_chirho| placeholder_chirho.kind_chirho.key_chirho())
                .collect();
            let wanted_chirho: Vec<&str> = values_chirho
                .iter()
                .map(|(kind_chirho, _)| kind_chirho.as_str())
                .collect();
            if kinds_chirho != wanted_chirho {
                return Err(format!(
                    "placeholders {kinds_chirho:?}, values {wanted_chirho:?}"
                ));
            }
            let mut real_chirho = String::new();
            let mut end_chirho = 0;
            for (placeholder_chirho, (_, number_chirho)) in
                placeholders_chirho.iter().zip(values_chirho)
            {
                let range_chirho = placeholder_chirho.range_chirho.clone();
                if range_chirho.start < end_chirho
                    || text_chirho.get(range_chirho.clone())
                        != Some(placeholder_chirho.kind_chirho.text_chirho())
                {
                    return Err(format!(
                        "the placeholder at {range_chirho:?} is not where it says"
                    ));
                }
                real_chirho.push_str(&text_chirho[end_chirho..range_chirho.start]);
                real_chirho.push_str(&ghc_form_chirho(
                    placeholder_chirho.kind_chirho,
                    *number_chirho,
                ));
                end_chirho = range_chirho.end;
            }
            real_chirho.push_str(&text_chirho[end_chirho..]);
            if sha256_chirho(real_chirho.as_bytes()) != *ghc_chirho {
                return Err(format!(
                    "with hsc2hs's values in it, the output is not hsc2hs's:\n{real_chirho}"
                ));
            }
            Ok(AgreementChirho::WrittenChirho)
        }
        (Err(error_chirho), WroteChirho::RefusedChirho(file_chirho, line_chirho))
            if error_chirho.kind_chirho == HscErrorKindChirho::SourceChirho
                && error_chirho.file_chirho.rsplit('/').next() == Some(file_chirho.as_str())
                && error_chirho.line_chirho == *line_chirho =>
        {
            Ok(AgreementChirho::RefusedChirho)
        }
        (Ok(output_chirho), WroteChirho::RefusedChirho(_, line_chirho))
            if output_chirho
                .reading_chirho
                .placeholders_chirho
                .iter()
                .any(|placeholder_chirho| placeholder_chirho.line_chirho == *line_chirho) =>
        {
            Ok(AgreementChirho::BeyondTypingChirho)
        }
        (Ok(_), WroteChirho::RefusedChirho(..)) => {
            Err("typing mode wrote a file hsc2hs refused".to_owned())
        }
        (Err(error_chirho), _) => Err(format!("{error_chirho} ({:?})", error_chirho.kind_chirho)),
    }
}

/// Typing mode's result for a kept file: a library source under its path in the package,
/// or a control under its own name.
fn typing_chirho(label_chirho: &str) -> Result<HscOutputChirho, HscErrorChirho> {
    if let Some(name_chirho) = label_chirho
        .strip_prefix(HSC_CONTROLS_CHIRHO)
        .and_then(|rest_chirho| rest_chirho.strip_prefix('/'))
    {
        let text_chirho = read_chirho(&format!(
            "reference-chirho/{HSC_CONTROLS_CHIRHO}/{name_chirho}"
        ));
        return plan_chirho(CONTROL_PACKAGE_CHIRHO).hsc_typing_chirho(name_chirho, &text_chirho);
    }
    let (package_chirho, path_chirho) = label_chirho
        .strip_prefix("libraries/")
        .and_then(|rest_chirho| rest_chirho.split_once('/'))
        .unwrap_or_else(|| panic!("{label_chirho} is neither a library source nor a control"));
    let library_chirho = plan_chirho(
        BootPackageChirho::named_chirho(package_chirho)
            .unwrap_or_else(|| panic!("{package_chirho} is not an embedded package")),
    );
    let whole_chirho = format!(
        "{}/{path_chirho}",
        library_chirho.package_chirho.root_chirho()
    );
    let text_chirho = embedded_file_chirho(&whole_chirho)
        .unwrap_or_else(|| panic!("{whole_chirho} is not embedded"));
    library_chirho.hsc_typing_chirho(path_chirho, text_chirho)
}

/// How each kept file of a kind stands, by label, failing on any that is wrong.
fn agreements_chirho(controls_chirho: bool) -> BTreeMap<String, AgreementChirho> {
    let mut agreements_chirho = BTreeMap::new();
    let mut wrong_chirho = Vec::new();
    for (label_chirho, wrote_chirho) in kept_chirho().files_chirho {
        if label_chirho.starts_with(HSC_CONTROLS_CHIRHO) != controls_chirho {
            continue;
        }
        match agreement_chirho(&typing_chirho(&label_chirho), &wrote_chirho) {
            Ok(agreement_chirho) => {
                agreements_chirho.insert(label_chirho, agreement_chirho);
            }
            Err(message_chirho) => wrong_chirho.push(format!("{label_chirho}: {message_chirho}")),
        }
    }
    assert!(wrong_chirho.is_empty(), "{}", wrong_chirho.join("\n\n"));
    agreements_chirho
}

/// Every `.hsc` file of the embedded libraries is read as hsc2hs read it. One hsc2hs
/// wrote is written the same, with every placeholder where hsc2hs printed a value. Of the
/// ones it refused, the ones its preprocessor stopped at are refused at the same line,
/// and the others stopped at a value only C computes. Typing mode leaves none unread.
#[test]
fn typing_mode_writes_what_hsc2hs_writes_chirho() {
    let agreements_chirho = agreements_chirho(false);
    let count_chirho = |wanted_chirho: AgreementChirho| {
        agreements_chirho
            .values()
            .filter(|agreement_chirho| **agreement_chirho == wanted_chirho)
            .count()
    };
    let written_chirho = kept_chirho()
        .files_chirho
        .iter()
        .filter(|(label_chirho, wrote_chirho)| {
            !label_chirho.starts_with(HSC_CONTROLS_CHIRHO)
                && matches!(wrote_chirho, WroteChirho::WrittenChirho { .. })
        })
        .count();
    assert_eq!(count_chirho(AgreementChirho::WrittenChirho), written_chirho);
    assert_eq!(
        count_chirho(AgreementChirho::GapChirho),
        0,
        "{agreements_chirho:#?}"
    );
    assert!(
        count_chirho(AgreementChirho::RefusedChirho) > 0,
        "{agreements_chirho:#?}"
    );
    assert!(
        count_chirho(AgreementChirho::BeyondTypingChirho) > 0,
        "{agreements_chirho:#?}"
    );
}

/// What each control is for, and how typing mode must stand to hsc2hs on it.
const CONTROLS_CHIRHO: &[(&str, AgreementChirho)] = &[
    ("AbsentHeaderChirho.hsc", AgreementChirho::RefusedChirho),
    ("ConditionsChirho.hsc", AgreementChirho::WrittenChirho),
    ("CrossUnsafeChirho.hsc", AgreementChirho::RefusedChirho),
    ("EnumNewlineChirho.hsc", AgreementChirho::RefusedChirho),
    ("ErrorChirho.hsc", AgreementChirho::RefusedChirho),
    ("OptionsChirho.hsc", AgreementChirho::WrittenChirho),
    ("PeekArityChirho.hsc", AgreementChirho::RefusedChirho),
    ("TextShapesChirho.hsc", AgreementChirho::WrittenChirho),
    // hsc2hs computes the type in C.
    ("TypeChirho.hsc", AgreementChirho::GapChirho),
    // A header that is neither embedded nor measured may be there on a real system.
    ("UnknownHeaderChirho.hsc", AgreementChirho::GapChirho),
    // A name nothing settles may be defined by a header typing mode does not read.
    ("UnsettledChirho.hsc", AgreementChirho::GapChirho),
    ("UnterminatedChirho.hsc", AgreementChirho::RefusedChirho),
    ("ValuesChirho.hsc", AgreementChirho::WrittenChirho),
];

/// Each control stands to hsc2hs as it is meant to, and every control was measured.
#[test]
fn controls_stand_to_hsc2hs_as_meant_chirho() {
    let agreements_chirho = agreements_chirho(true);
    let wanted_chirho: BTreeMap<String, AgreementChirho> = CONTROLS_CHIRHO
        .iter()
        .map(|(name_chirho, agreement_chirho)| {
            (
                format!("{HSC_CONTROLS_CHIRHO}/{name_chirho}"),
                *agreement_chirho,
            )
        })
        .collect();
    assert_eq!(agreements_chirho, wanted_chirho);
    let files_chirho: Vec<String> =
        names_in_chirho(&format!("reference-chirho/{HSC_CONTROLS_CHIRHO}"));
    let named_chirho: Vec<String> = CONTROLS_CHIRHO
        .iter()
        .map(|(name_chirho, _)| (*name_chirho).to_owned())
        .collect();
    assert_eq!(files_chirho, named_chirho);
}

/// Every embedded `.hsc` file was measured. The target builds the ones hsc2hs wrote, and
/// none it refused: those are Windows modules.
#[test]
fn every_hsc_file_was_measured_chirho() {
    let mut embedded_chirho = BTreeSet::new();
    let mut built_chirho = BTreeSet::new();
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho: BootLibraryChirho = plan_chirho(package_chirho);
        let root_chirho = package_chirho.root_chirho();
        for directory_chirho in &library_chirho.library_chirho.hs_source_dirs_chirho {
            for (path_chirho, _) in
                embedded_below_chirho(&format!("{root_chirho}/{directory_chirho}"))
            {
                if path_chirho.ends_with(".hsc") {
                    let (_, in_tree_chirho) =
                        path_chirho.split_once('/').expect("a path in GHC's tree");
                    embedded_chirho.insert(in_tree_chirho.to_owned());
                }
            }
        }
        for module_chirho in library_chirho.modules_chirho() {
            if let Some(source_chirho) = library_chirho.module_source_chirho(module_chirho)
                && source_chirho.kind_chirho == SourceKindChirho::HscChirho
            {
                built_chirho.insert(format!(
                    "libraries/{}/{}",
                    package_chirho.name_chirho(),
                    source_chirho.path_chirho
                ));
            }
        }
    }
    let kept_chirho = kept_chirho();
    let library_files_chirho: Vec<&(String, WroteChirho)> = kept_chirho
        .files_chirho
        .iter()
        .filter(|(label_chirho, _)| label_chirho.starts_with("libraries/"))
        .collect();
    let measured_chirho: BTreeSet<String> = library_files_chirho
        .iter()
        .map(|(label_chirho, _)| label_chirho.clone())
        .collect();
    let written_chirho: BTreeSet<String> = library_files_chirho
        .iter()
        .filter(|(_, wrote_chirho)| matches!(wrote_chirho, WroteChirho::WrittenChirho { .. }))
        .map(|(label_chirho, _)| label_chirho.clone())
        .collect();
    assert_eq!(embedded_chirho, measured_chirho);
    assert_eq!(built_chirho, written_chirho);
    assert_eq!((measured_chirho.len(), written_chirho.len()), (32, 26));
}

/// The text of a stand-in, as the definitions and includes it is made of.
fn stand_in_parts_chirho(text_chirho: &str) -> (BTreeMap<String, Option<String>>, Vec<String>) {
    let mut changes_chirho = BTreeMap::new();
    let mut includes_chirho = Vec::new();
    for line_chirho in text_chirho.lines() {
        if let Some(rest_chirho) = line_chirho.strip_prefix("#define ") {
            let (name_chirho, value_chirho) =
                rest_chirho.split_once(' ').unwrap_or((rest_chirho, ""));
            changes_chirho.insert(name_chirho.to_owned(), Some(value_chirho.trim().to_owned()));
        } else if let Some(name_chirho) = line_chirho.strip_prefix("#undef ") {
            changes_chirho.insert(name_chirho.to_owned(), None);
        } else if let Some(name_chirho) = line_chirho
            .strip_prefix("#include \"")
            .and_then(|rest_chirho| rest_chirho.strip_suffix('"'))
        {
            includes_chirho.push(name_chirho.to_owned());
        } else {
            panic!("the stand-in line {line_chirho:?} is neither a definition nor an include");
        }
    }
    (changes_chirho, includes_chirho)
}

/// The premises are the measurement: the same headers of each kind, each stand-in making
/// exactly the changes its real header makes to the names conditions test, a runtime
/// stand-in bringing in the configuration when its real header does, and the same
/// measured names. The packages' options are the ones the measurement passed.
#[test]
fn stand_ins_make_the_measured_changes_chirho() {
    let premises_chirho = HscPremisesChirho::for_target_chirho(TARGET_CHIRHO.name_chirho)
        .expect("premises for the target");
    let kept_chirho = kept_chirho();
    let of_kind_chirho = |wanted_chirho: &[&str]| -> BTreeSet<String> {
        kept_chirho
            .headers_chirho
            .iter()
            .filter(|(_, kind_chirho)| wanted_chirho.contains(&kind_chirho.as_str()))
            .map(|(name_chirho, _)| name_chirho.clone())
            .collect()
    };
    let names_chirho = |headers_chirho: &[(&str, &str)]| -> BTreeSet<String> {
        headers_chirho
            .iter()
            .map(|(name_chirho, _)| (*name_chirho).to_owned())
            .collect()
    };
    assert_eq!(
        names_chirho(premises_chirho.system_headers_chirho),
        of_kind_chirho(&["system"])
    );
    assert_eq!(
        names_chirho(RUNTIME_HEADERS_CHIRHO),
        of_kind_chirho(&["runtime", "runtime configured"])
    );
    let absent_chirho: BTreeSet<String> = premises_chirho
        .absent_headers_chirho
        .iter()
        .map(|name_chirho| (*name_chirho).to_owned())
        .collect();
    assert_eq!(absent_chirho, of_kind_chirho(&["absent"]));
    let generated_chirho = format!("{}/rts/include", TARGET_CHIRHO.generated_root_chirho);
    for (header_chirho, text_chirho) in premises_chirho
        .system_headers_chirho
        .iter()
        .chain(RUNTIME_HEADERS_CHIRHO)
    {
        let (changes_chirho, includes_chirho) = stand_in_parts_chirho(text_chirho);
        let wanted_chirho = kept_chirho
            .changes_chirho
            .get(*header_chirho)
            .cloned()
            .unwrap_or_default();
        assert_eq!(changes_chirho, wanted_chirho, "{header_chirho}");
        match kept_chirho.headers_chirho[*header_chirho].as_str() {
            _ if *header_chirho == "ghcconfig.h" => {
                assert_eq!(includes_chirho, ["ghcautoconf.h", "ghcplatform.h"]);
                for included_chirho in &includes_chirho {
                    assert!(
                        embedded_file_chirho(&format!("{generated_chirho}/{included_chirho}"))
                            .is_some()
                    );
                }
            }
            "runtime configured" => assert_eq!(includes_chirho, ["ghcconfig.h"], "{header_chirho}"),
            _ => assert!(includes_chirho.is_empty(), "{header_chirho}"),
        }
    }
    assert_eq!(
        premises_chirho.fact_names_chirho,
        kept_chirho.measured_chirho.as_slice()
    );
    for (package_chirho, options_chirho) in &kept_chirho.options_chirho {
        let package_chirho =
            BootPackageChirho::named_chirho(package_chirho).expect("an embedded package");
        assert_eq!(
            &plan_chirho(package_chirho)
                .library_chirho
                .cpp_options_chirho,
            options_chirho
        );
    }
}

/// The configure headers are run as they are written, so every name their own
/// conditionals test is settled too. The only platform macros they define are the
/// target's two, which the command line defines as well.
#[test]
fn configure_headers_settle_what_they_test_chirho() {
    let premises_chirho = HscPremisesChirho::for_target_chirho(TARGET_CHIRHO.name_chirho)
        .expect("premises for the target");
    let configured_chirho = configured_names_chirho(TARGET_CHIRHO.generated_root_chirho);
    let mut tested_chirho = 0;
    let mut platform_chirho = BTreeSet::new();
    for (path_chirho, text_chirho) in embedded_below_chirho(TARGET_CHIRHO.generated_root_chirho) {
        for line_chirho in text_chirho.lines() {
            let Some(directive_chirho) = line_chirho.trim_start().strip_prefix('#') else {
                continue;
            };
            let directive_chirho = directive_chirho.trim_start();
            if let Some(name_chirho) = directive_chirho
                .strip_prefix("define ")
                .and_then(|rest_chirho| rest_chirho.split_whitespace().next())
                .filter(|name_chirho| is_platform_family_chirho(name_chirho))
            {
                platform_chirho.insert(name_chirho.to_owned());
            }
            let Some(condition_chirho) = ["if ", "ifdef ", "ifndef ", "elif "]
                .iter()
                .find_map(|key_chirho| directive_chirho.strip_prefix(key_chirho))
            else {
                continue;
            };
            for name_chirho in identifiers_chirho(&without_comments_chirho(condition_chirho)) {
                tested_chirho += 1;
                assert!(
                    name_chirho == "defined"
                        || configured_chirho.contains(&name_chirho)
                        || premises_chirho
                            .fact_names_chirho
                            .contains(&name_chirho.as_str()),
                    "{path_chirho}: {name_chirho} is tested and not settled"
                );
            }
        }
    }
    assert!(tested_chirho > 0, "no conditional was found");
    let platform_names_chirho = TARGET_CHIRHO.platform_chirho;
    let wanted_chirho = BTreeSet::from([
        format!("{}_HOST_ARCH", platform_names_chirho.arch_chirho),
        format!("{}_HOST_OS", platform_names_chirho.os_chirho),
    ]);
    assert_eq!(platform_chirho, wanted_chirho);
}

/// Run as typing mode runs it, the preprocessor defines no settled name by itself: each
/// is undefined before anything is included, but the command line's own.
#[test]
fn nothing_defines_a_settled_name_by_itself_chirho() {
    let library_chirho = plan_chirho(CONTROL_PACKAGE_CHIRHO);
    let premises_chirho = HscPremisesChirho::for_target_chirho(TARGET_CHIRHO.name_chirho)
        .expect("premises for the target");
    let platform_chirho = TARGET_CHIRHO.platform_chirho;
    let mut command_line_chirho: BTreeSet<String> = library_chirho
        .library_chirho
        .cpp_options_chirho
        .iter()
        .filter_map(|option_chirho| option_chirho.strip_prefix("-D"))
        .map(|definition_chirho| {
            definition_chirho
                .split('=')
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    command_line_chirho.extend([
        format!("{}_HOST_ARCH", platform_chirho.arch_chirho),
        format!("{}_HOST_OS", platform_chirho.os_chirho),
        "__GLASGOW_HASKELL__".to_owned(),
    ]);
    let mut probed_chirho = configured_names_chirho(TARGET_CHIRHO.generated_root_chirho);
    probed_chirho.extend(
        premises_chirho
            .fact_names_chirho
            .iter()
            .map(|name_chirho| (*name_chirho).to_owned()),
    );
    probed_chirho.extend(command_line_chirho.iter().cloned());
    let probe_chirho: String = probed_chirho
        .iter()
        .map(|name_chirho| format!("#ifdef {name_chirho}\ndefined {name_chirho}\n#endif\n"))
        .collect();
    let output_chirho = library_chirho
        .hsc_typing_chirho("ProbeChirho.hsc", &probe_chirho)
        .unwrap_or_else(|error_chirho| panic!("{error_chirho}"));
    let defined_chirho: BTreeSet<String> = output_chirho
        .text_chirho
        .lines()
        .filter_map(|line_chirho| line_chirho.strip_prefix("defined "))
        .map(str::to_owned)
        .collect();
    assert_eq!(defined_chirho, command_line_chirho);
}

/// The `__GLASGOW_HASKELL__` typing mode defines is the embedded `ghcversion.h`'s.
#[test]
fn glasgow_haskell_is_the_embedded_version_chirho() {
    let path_chirho = format!(
        "{}/rts/include/ghcversion.h",
        TARGET_CHIRHO.generated_root_chirho
    );
    let text_chirho = embedded_file_chirho(&path_chirho).expect("ghcversion.h is embedded");
    let defined_chirho: Vec<&str> = text_chirho
        .lines()
        .filter_map(|line_chirho| line_chirho.strip_prefix("#define __GLASGOW_HASKELL__"))
        .map(str::trim)
        .collect();
    assert_eq!(defined_chirho, [GLASGOW_HASKELL_CHIRHO]);
}
