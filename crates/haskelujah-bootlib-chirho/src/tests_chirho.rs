// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Tests of the embedded libraries. None of them needs GHC: what GHC 9.14.1 did is kept in
//! `reference-chirho/`, written by `compare_ghc_chirho.py` and `hsc2hs_chirho.py` from real
//! runs.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

mod cabal_chirho;
mod hsc_chirho;
mod packages_chirho;
mod preprocess_chirho;
mod source_chirho;
mod vendored_chirho;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use haskelujah_cpp_chirho::GhcPlatformChirho;
use sha2::{Digest, Sha256};

use crate::{
    BootLibraryChirho, BootPackageChirho, BootProfileChirho, CabalEnvironmentChirho,
    PROJECT_VERSION_FOR_LIB_CHIRHO,
};

const TARGET_CHIRHO: BootProfileChirho = BootProfileChirho::AARCH64_APPLE_DARWIN_CHIRHO;

/// The control sources, and GHC's output for each of them, from the crate's directory.
const CONTROLS_CHIRHO: &str = "reference-chirho/controls-chirho";
const EXPECTED_CHIRHO: &str = "reference-chirho/controls-chirho/expected-chirho";

fn crate_path_chirho(relative_chirho: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_chirho)
}

fn read_chirho(relative_chirho: &str) -> String {
    fs::read_to_string(crate_path_chirho(relative_chirho))
        .unwrap_or_else(|error_chirho| panic!("{relative_chirho}: {error_chirho}"))
}

/// The names of the files in a directory of the crate, sorted.
fn names_in_chirho(relative_chirho: &str) -> Vec<String> {
    let mut names_chirho: Vec<String> = fs::read_dir(crate_path_chirho(relative_chirho))
        .unwrap_or_else(|error_chirho| panic!("{relative_chirho}: {error_chirho}"))
        .map(|entry_chirho| entry_chirho.expect("a directory entry"))
        .filter(|entry_chirho| entry_chirho.path().is_file())
        .map(|entry_chirho| entry_chirho.file_name().to_string_lossy().into_owned())
        .collect();
    names_chirho.sort();
    names_chirho
}

fn sha256_chirho(bytes_chirho: &[u8]) -> String {
    Sha256::digest(bytes_chirho)
        .iter()
        .map(|byte_chirho| format!("{byte_chirho:02x}"))
        .collect()
}

fn plan_chirho(package_chirho: BootPackageChirho) -> BootLibraryChirho {
    BootLibraryChirho::plan_chirho(
        package_chirho,
        &TARGET_CHIRHO,
        GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
    )
    .unwrap_or_else(|error_chirho| panic!("{}: {error_chirho}", package_chirho.name_chirho()))
}

/// The environment of a cabal file of GHC's own tree.
fn environment_chirho<'a>(
    os_chirho: &'a str,
    arch_chirho: &'a str,
    flags_chirho: &'a [(&'a str, bool)],
) -> CabalEnvironmentChirho<'a> {
    CabalEnvironmentChirho {
        os_chirho,
        arch_chirho,
        flags_chirho,
        substitutions_chirho: &[("ProjectVersionForLib", PROJECT_VERSION_FOR_LIB_CHIRHO)],
    }
}

/// A package as the GHC 9.14.1 this crate is measured against has it installed.
#[derive(Debug, Default)]
struct InstalledChirho {
    version_chirho: Vec<u32>,
    exposed_chirho: Vec<String>,
    hidden_chirho: Vec<String>,
    /// The name a module is offered under, and the module it is.
    reexported_chirho: Vec<(String, String)>,
}

/// What `ghc-pkg` said about the installed packages, by package name.
fn installed_chirho() -> BTreeMap<String, InstalledChirho> {
    let mut packages_chirho: BTreeMap<String, InstalledChirho> = BTreeMap::new();
    let mut current_chirho = String::new();
    for line_chirho in
        read_chirho("reference-chirho/ghc-pkg-9.14.1-aarch64-darwin-chirho.txt").lines()
    {
        let words_chirho: Vec<&str> = line_chirho.split(' ').collect();
        if let ["package", name_chirho, version_chirho] = words_chirho.as_slice() {
            current_chirho = (*name_chirho).to_owned();
            packages_chirho
                .entry(current_chirho.clone())
                .or_default()
                .version_chirho = version_chirho
                .split('.')
                .map(|number_chirho| number_chirho.parse().expect("a version number"))
                .collect();
            continue;
        }
        let package_chirho = packages_chirho
            .get_mut(&current_chirho)
            .unwrap_or_else(|| panic!("the line {line_chirho:?} comes before any package"));
        match words_chirho.as_slice() {
            ["exposed", module_chirho] => package_chirho
                .exposed_chirho
                .push((*module_chirho).to_owned()),
            ["hidden", module_chirho] => package_chirho
                .hidden_chirho
                .push((*module_chirho).to_owned()),
            ["reexported", name_chirho, original_chirho] => package_chirho
                .reexported_chirho
                .push(((*name_chirho).to_owned(), (*original_chirho).to_owned())),
            _ => panic!("the line {line_chirho:?} of the installed packages is not understood"),
        }
    }
    assert!(
        !packages_chirho.is_empty(),
        "no installed package is recorded"
    );
    packages_chirho
}

/// What GHC 9.14.1 did with a source.
#[derive(Debug, PartialEq, Eq)]
enum GhcOutcomeChirho {
    /// It ran the preprocessor. The SHA-256 of the whole output, paths cut down.
    EqualChirho(String),
    /// Its clang stopped in this file at this line.
    RefusedChirho(String, u32),
    /// It ran no preprocessor: the source's header does not turn the extension on.
    PlainChirho,
    /// It rejected the file before preprocessing.
    SkippedChirho,
}

struct MeasuredChirho {
    /// `libraries/PACKAGE/PATH` for a library source, `controls-chirho/NAME.PACKAGE` for a
    /// control preprocessed as a source of a package.
    label_chirho: String,
    outcome_chirho: GhcOutcomeChirho,
    /// GHC defined `__GLASGOW_HASKELL_ASSERTS_IGNORED__` for the source.
    ignore_asserts_chirho: bool,
}

/// Every source GHC was given, in the order of the kept file.
fn measured_chirho() -> Vec<MeasuredChirho> {
    read_chirho("reference-chirho/ghc-cpp-9.14.1-aarch64-darwin-chirho.txt")
        .lines()
        .map(|line_chirho| {
            let words_chirho: Vec<&str> = line_chirho.split(' ').collect();
            let (label_chirho, outcome_chirho, rest_chirho): (&str, GhcOutcomeChirho, &[&str]) =
                match words_chirho.as_slice() {
                    ["equal", label_chirho, hash_chirho, rest_chirho @ ..] => (
                        label_chirho,
                        GhcOutcomeChirho::EqualChirho((*hash_chirho).to_owned()),
                        rest_chirho,
                    ),
                    ["refused", label_chirho, place_chirho, rest_chirho @ ..] => {
                        let (file_chirho, number_chirho) =
                            place_chirho.rsplit_once(':').expect("a file and a line");
                        let number_chirho = number_chirho.parse().expect("a line number");
                        (
                            label_chirho,
                            GhcOutcomeChirho::RefusedChirho(file_chirho.to_owned(), number_chirho),
                            rest_chirho,
                        )
                    }
                    ["plain", label_chirho] => (label_chirho, GhcOutcomeChirho::PlainChirho, &[]),
                    ["skipped", label_chirho, ..] => {
                        (label_chirho, GhcOutcomeChirho::SkippedChirho, &[])
                    }
                    _ => panic!("the line {line_chirho:?} of GHC's outcomes is not understood"),
                };
            let ignore_asserts_chirho = match rest_chirho {
                [] => false,
                ["ignore-asserts"] => true,
                _ => panic!("the line {line_chirho:?} of GHC's outcomes ends in something unknown"),
            };
            MeasuredChirho {
                label_chirho: label_chirho.to_owned(),
                outcome_chirho,
                ignore_asserts_chirho,
            }
        })
        .collect()
}
