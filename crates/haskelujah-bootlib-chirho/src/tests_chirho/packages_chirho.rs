// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The plan of each embedded package for the target: its modules and their sources, the
//! packages it sees and the directories its preprocessor run searches.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::collections::BTreeSet;

use super::{TARGET_CHIRHO, environment_chirho, installed_chirho, plan_chirho};
use crate::{
    BootPackageChirho, PROJECT_VERSION_FOR_LIB_CHIRHO, SourceKindChirho, embedded_below_chirho,
    embedded_file_chirho, embedded_files_chirho, evaluate_chirho,
};

/// Every module a package compiles has an embedded source, except the ones its cabal
/// file says the build writes itself, and no name is listed twice.
#[test]
fn every_module_has_its_source_chirho() {
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho = plan_chirho(package_chirho);
        let written_by_build_chirho: BTreeSet<&str> = library_chirho
            .library_chirho
            .autogen_modules_chirho
            .iter()
            .map(String::as_str)
            .collect();
        let mut seen_chirho = BTreeSet::new();
        for module_chirho in library_chirho.modules_chirho() {
            assert!(
                seen_chirho.insert(module_chirho),
                "{module_chirho} is listed twice"
            );
            let source_chirho = library_chirho.module_source_chirho(module_chirho);
            assert_eq!(
                source_chirho.is_none(),
                written_by_build_chirho.contains(module_chirho),
                "{module_chirho}"
            );
            if let Some(source_chirho) = source_chirho {
                let whole_chirho = format!(
                    "{}/{}",
                    package_chirho.root_chirho(),
                    source_chirho.path_chirho
                );
                assert_eq!(
                    embedded_file_chirho(&whole_chirho),
                    Some(source_chirho.text_chirho)
                );
                assert_ne!(source_chirho.kind_chirho, SourceKindChirho::BootChirho);
            }
        }
        assert!(
            !seen_chirho.is_empty(),
            "{} has no module",
            package_chirho.name_chirho()
        );
        assert!(
            written_by_build_chirho.is_subset(&seen_chirho),
            "{}: a module the build writes is not a module of the package",
            package_chirho.name_chirho()
        );
    }
}

/// A `.hs-boot` file is found for the module it belongs to, and only for such a module.
#[test]
fn boot_files_belong_to_modules_chirho() {
    let library_chirho = plan_chirho(BootPackageChirho::GhcInternalChirho);
    let with_boot_chirho: Vec<&str> = library_chirho
        .modules_chirho()
        .filter(|module_chirho| library_chirho.boot_source_chirho(module_chirho).is_some())
        .collect();
    assert!(!with_boot_chirho.is_empty());
    for module_chirho in &with_boot_chirho {
        let boot_chirho = library_chirho
            .boot_source_chirho(module_chirho)
            .expect("a boot file");
        assert_eq!(boot_chirho.kind_chirho, SourceKindChirho::BootChirho);
        assert!(
            boot_chirho.path_chirho.ends_with(".hs-boot"),
            "{}",
            boot_chirho.path_chirho
        );
        assert!(
            library_chirho.module_source_chirho(module_chirho).is_some(),
            "{module_chirho}"
        );
    }
    // Every embedded boot file of the target's modules was found that way.
    let source_directory_chirho =
        format!("{}/src", BootPackageChirho::GhcInternalChirho.root_chirho());
    let of_modules_chirho: BTreeSet<&str> = library_chirho.modules_chirho().collect();
    let embedded_chirho = embedded_below_chirho(&source_directory_chirho)
        .filter_map(|(path_chirho, _)| path_chirho.strip_suffix(".hs-boot"))
        .map(|path_chirho| path_chirho[source_directory_chirho.len() + 1..].replace('/', "."))
        .filter(|module_chirho| of_modules_chirho.contains(module_chirho.as_str()))
        .count();
    assert_eq!(embedded_chirho, with_boot_chirho.len());
}

/// Each package sees the packages its cabal file depends on, in the versions they have
/// here, which are the versions of the packages GHC has installed.
#[test]
fn packages_see_what_their_cabal_files_depend_on_chirho() {
    let exposed_chirho =
        |package_chirho: BootPackageChirho| plan_chirho(package_chirho).exposed_packages_chirho;
    let package_chirho = |name_chirho: &str, version_chirho: &[u32]| {
        (name_chirho.to_owned(), version_chirho.to_vec())
    };
    assert_eq!(
        exposed_chirho(BootPackageChirho::GhcInternalChirho),
        [package_chirho("rts", &[1, 0, 3])]
    );
    assert_eq!(
        exposed_chirho(BootPackageChirho::GhcPrimChirho),
        [package_chirho("ghc-internal", &[9, 1401, 0])]
    );
    assert_eq!(
        exposed_chirho(BootPackageChirho::BaseChirho),
        [
            package_chirho("ghc-internal", &[9, 1401, 0]),
            package_chirho("ghc-prim", &[0, 13, 1]),
        ]
    );
    let installed_chirho = installed_chirho();
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho = plan_chirho(package_chirho);
        assert_eq!(
            library_chirho.library_chirho.version_chirho,
            installed_chirho[package_chirho.name_chirho()].version_chirho
        );
        for (name_chirho, version_chirho) in &library_chirho.exposed_packages_chirho {
            assert_eq!(
                *version_chirho, installed_chirho[name_chirho].version_chirho,
                "{name_chirho}"
            );
        }
    }
}

/// The directories a preprocessor run searches: the package's own, then those of each
/// package it depends on before those of what that one depends on.
#[test]
fn include_directories_follow_the_dependencies_chirho() {
    let directories_chirho =
        |package_chirho: BootPackageChirho| plan_chirho(package_chirho).include_directories_chirho;
    assert_eq!(
        directories_chirho(BootPackageChirho::GhcInternalChirho),
        [
            "include",
            "/ghc-9.14.1-aarch64-apple-darwin/ghc-internal/include",
            "/ghc-9.14.1/rts/include",
            "/ghc-9.14.1-aarch64-apple-darwin/rts/include",
        ]
    );
    let through_ghc_internal_chirho = [
        "/ghc-9.14.1/libraries/ghc-internal/include",
        "/ghc-9.14.1-aarch64-apple-darwin/ghc-internal/include",
        "/ghc-9.14.1/rts/include",
        "/ghc-9.14.1-aarch64-apple-darwin/rts/include",
    ];
    assert_eq!(
        directories_chirho(BootPackageChirho::GhcPrimChirho),
        through_ghc_internal_chirho
    );
    assert_eq!(
        directories_chirho(BootPackageChirho::BaseChirho),
        through_ghc_internal_chirho
    );
    // Every one of them is a directory of embedded files.
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        for directory_chirho in directories_chirho(package_chirho) {
            let whole_chirho = match directory_chirho.strip_prefix('/') {
                Some(from_vendor_chirho) => from_vendor_chirho.to_owned(),
                None => format!("{}/{directory_chirho}", package_chirho.root_chirho()),
            };
            assert!(
                embedded_below_chirho(&whole_chirho).next().is_some(),
                "{whole_chirho}"
            );
        }
    }
}

/// The version GHC's `configure` gives its libraries is the one the embedded
/// `ghcversion.h` spells out.
#[test]
fn library_version_is_the_headers_chirho() {
    let header_chirho = embedded_file_chirho(&format!(
        "{}/rts/include/ghcversion.h",
        TARGET_CHIRHO.generated_root_chirho
    ))
    .expect("the embedded ghcversion.h");
    let defined_chirho = |name_chirho: &str| -> u32 {
        header_chirho
            .lines()
            .find_map(|line_chirho| line_chirho.strip_prefix(&format!("#define {name_chirho} ")))
            .unwrap_or_else(|| panic!("ghcversion.h does not define {name_chirho}"))
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("{name_chirho} is not a number"))
    };
    let version_chirho = defined_chirho("__GLASGOW_HASKELL__");
    let patch_level_chirho = defined_chirho("__GLASGOW_HASKELL_PATCHLEVEL1__");
    assert_eq!(
        format!(
            "{}.{:02}{patch_level_chirho:02}",
            version_chirho / 100,
            version_chirho % 100
        ),
        PROJECT_VERSION_FOR_LIB_CHIRHO
    );
}

/// Every embedded `.hs` and `.hsc` file under a package's sources is a module of the
/// package for some target and choice of flags, and no module has both kinds of file.
/// A source the cabal files never list would be carried and never compiled.
#[test]
fn every_embedded_source_is_a_module_somewhere_chirho() {
    // Every system, architecture and flag that a condition in the two files tests.
    const SYSTEMS_CHIRHO: [&str; 5] = ["osx", "linux", "windows", "freebsd", "wasi"];
    const ARCHITECTURES_CHIRHO: [&str; 4] = ["aarch64", "x86_64", "javascript", "wasm32"];
    const GHC_INTERNAL_CHOICES_CHIRHO: [&[(&str, bool)]; 4] = [
        &[("bignum-native", true)],
        &[("bignum-gmp", true), ("need-atomic", true)],
        &[("bignum-ffi", true)],
        &[("bignum-native", true), ("bignum-check", true)],
    ];
    for package_chirho in [
        BootPackageChirho::GhcInternalChirho,
        BootPackageChirho::BaseChirho,
    ] {
        let choices_chirho: &[&[(&str, bool)]] = match package_chirho {
            BootPackageChirho::GhcInternalChirho => &GHC_INTERNAL_CHOICES_CHIRHO,
            _ => &[&[]],
        };
        let cabal_file_chirho = format!(
            "{}/{}",
            package_chirho.root_chirho(),
            package_chirho.cabal_file_chirho()
        );
        let text_chirho = embedded_file_chirho(&cabal_file_chirho).expect("an embedded cabal file");
        let mut modules_chirho = BTreeSet::new();
        for system_chirho in SYSTEMS_CHIRHO {
            for architecture_chirho in ARCHITECTURES_CHIRHO {
                for flags_chirho in choices_chirho {
                    let library_chirho = evaluate_chirho(
                        text_chirho,
                        &environment_chirho(system_chirho, architecture_chirho, flags_chirho),
                    )
                    .unwrap_or_else(|error_chirho| panic!("{cabal_file_chirho}: {error_chirho}"));
                    assert_eq!(library_chirho.hs_source_dirs_chirho, ["src"]);
                    modules_chirho.extend(library_chirho.exposed_modules_chirho);
                    modules_chirho.extend(library_chirho.other_modules_chirho);
                }
            }
        }
        let source_directory_chirho = format!("{}/src", package_chirho.root_chirho());
        let mut of_files_chirho = BTreeSet::new();
        for (path_chirho, _) in embedded_below_chirho(&source_directory_chirho) {
            let in_sources_chirho = &path_chirho[source_directory_chirho.len() + 1..];
            let Some(file_chirho) = in_sources_chirho
                .strip_suffix(".hs")
                .or_else(|| in_sources_chirho.strip_suffix(".hsc"))
            else {
                continue;
            };
            let module_chirho = file_chirho.replace('/', ".");
            assert!(
                modules_chirho.contains(&module_chirho),
                "{path_chirho} is a module nowhere"
            );
            assert!(
                of_files_chirho.insert(module_chirho),
                "{path_chirho} has a second source"
            );
        }
        assert!(!of_files_chirho.is_empty());
    }
}

/// Cabal passes a header of macros to every preprocessor run of a package it builds. The
/// version macros in it are the ones GHC defines by itself for the packages a source
/// sees. The others are Cabal's alone, and this compiler defines none of them, so no
/// embedded file may name one.
#[test]
fn no_embedded_file_names_a_macro_of_cabals_own_chirho() {
    const CABALS_OWN_CHIRHO: [&str; 3] = ["CURRENT_PACKAGE", "CURRENT_COMPONENT", "TOOL_VERSION_"];
    let mut read_chirho = 0;
    for (path_chirho, text_chirho) in embedded_files_chirho() {
        read_chirho += 1;
        for name_chirho in CABALS_OWN_CHIRHO {
            assert!(
                !text_chirho.contains(name_chirho),
                "{path_chirho} names {name_chirho}"
            );
        }
    }
    assert!(read_chirho > 0);
}
