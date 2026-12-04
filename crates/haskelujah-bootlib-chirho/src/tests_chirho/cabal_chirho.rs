// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The cabal reader: the order of what it gathers, what it refuses, and the three real
//! files against the packages GHC has installed.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use super::{InstalledChirho, TARGET_CHIRHO, environment_chirho, installed_chirho};
use crate::{
    BootPackageChirho, CabalEnvironmentChirho, CabalErrorChirho, DependencyChirho, LibraryChirho,
    ReexportChirho, VersionRangeChirho, embedded_file_chirho, evaluate_chirho,
};

/// The first three lines of every sample file.
const HEAD_CHIRHO: &str = "cabal-version: 3.0\nname: sample\nversion: 1.2.3\n";

fn sample_chirho(
    rest_chirho: &str,
    os_chirho: &str,
    arch_chirho: &str,
    flags_chirho: &[(&str, bool)],
) -> Result<LibraryChirho, CabalErrorChirho> {
    evaluate_chirho(
        &format!("{HEAD_CHIRHO}{rest_chirho}"),
        &CabalEnvironmentChirho {
            os_chirho,
            arch_chirho,
            flags_chirho,
            substitutions_chirho: &[("Wanted", "9.1401")],
        },
    )
}

fn on_mac_chirho(rest_chirho: &str) -> Result<LibraryChirho, CabalErrorChirho> {
    sample_chirho(rest_chirho, "osx", "aarch64", &[])
}

const BRANCHES_CHIRHO: &str = "\
library
    exposed-modules: A
    if os(osx)
        exposed-modules: Mac
        other-modules: Hidden.Mac
        if arch(aarch64)
            exposed-modules: Mac.Arm
        exposed-modules: Mac.Late
    elif os(linux)
        exposed-modules: Linux
    else
        exposed-modules: Other
    exposed-modules:
        B
        , C
    other-modules: Hidden
";

/// Cabal gathers a section's own fields before anything a branch adds, wherever the
/// fields are written, and then the chosen branches in their order.
#[test]
fn own_fields_come_before_chosen_branches_chirho() {
    let modules_chirho = |os_chirho: &str, arch_chirho: &str| {
        let library_chirho =
            sample_chirho(BRANCHES_CHIRHO, os_chirho, arch_chirho, &[]).expect("the sample");
        (
            library_chirho.exposed_modules_chirho,
            library_chirho.other_modules_chirho,
        )
    };
    let on_arm_mac_chirho = (
        vec!["A", "B", "C", "Mac", "Mac.Late", "Mac.Arm"],
        vec!["Hidden", "Hidden.Mac"],
    );
    assert_eq!(
        modules_chirho("osx", "aarch64"),
        owned_chirho(&on_arm_mac_chirho)
    );
    // The other names Cabal knows a system and an architecture by.
    assert_eq!(
        modules_chirho("darwin", "arm64"),
        owned_chirho(&on_arm_mac_chirho)
    );
    assert_eq!(
        modules_chirho("osx", "x86_64"),
        owned_chirho(&(
            vec!["A", "B", "C", "Mac", "Mac.Late"],
            vec!["Hidden", "Hidden.Mac"]
        ))
    );
    assert_eq!(
        modules_chirho("linux", "aarch64"),
        owned_chirho(&(vec!["A", "B", "C", "Linux"], vec!["Hidden"]))
    );
    assert_eq!(
        modules_chirho("windows", "x86_64"),
        owned_chirho(&(vec!["A", "B", "C", "Other"], vec!["Hidden"]))
    );
}

fn owned_chirho(lists_chirho: &(Vec<&str>, Vec<&str>)) -> (Vec<String>, Vec<String>) {
    let strings_chirho = |names_chirho: &[&str]| -> Vec<String> {
        names_chirho
            .iter()
            .map(|name_chirho| (*name_chirho).to_owned())
            .collect()
    };
    (
        strings_chirho(&lists_chirho.0),
        strings_chirho(&lists_chirho.1),
    )
}

const FLAGS_CHIRHO: &str = "\
flag fast
    description: A flag.
    default: False
    manual: True
flag Plain
library
    if flag(fast)
        cpp-options: -DFAST
        buildable: False
    if flag(plain) && !flag(FAST)
        cpp-options: -DPLAIN
    if !(os(windows) || arch(javascript))
        cpp-options: -DPOSIX -DUNIX
    if true && (false || os(osx))
        cpp-options: -DMAC
    if true || false && false
        cpp-options: -DAND_BINDS_TIGHTER
";

/// Flags have their declared default unless they are set, names do not tell case apart,
/// and conditions follow Cabal's grammar.
#[test]
fn conditions_choose_the_branches_chirho() {
    let options_chirho = |os_chirho: &str, arch_chirho: &str, flags_chirho: &[(&str, bool)]| {
        let library_chirho =
            sample_chirho(FLAGS_CHIRHO, os_chirho, arch_chirho, flags_chirho).expect("the sample");
        (
            library_chirho.cpp_options_chirho.join(" "),
            library_chirho.buildable_chirho,
        )
    };
    assert_eq!(
        options_chirho("osx", "aarch64", &[]),
        (
            "-DPLAIN -DPOSIX -DUNIX -DMAC -DAND_BINDS_TIGHTER".to_owned(),
            true
        )
    );
    assert_eq!(
        options_chirho("osx", "aarch64", &[("fast", true)]),
        (
            "-DFAST -DPOSIX -DUNIX -DMAC -DAND_BINDS_TIGHTER".to_owned(),
            false
        )
    );
    assert_eq!(
        options_chirho("osx", "aarch64", &[("PLAIN", false)]),
        ("-DPOSIX -DUNIX -DMAC -DAND_BINDS_TIGHTER".to_owned(), true)
    );
    assert_eq!(
        options_chirho("windows", "x86_64", &[]),
        ("-DPLAIN -DAND_BINDS_TIGHTER".to_owned(), true)
    );
    assert_eq!(
        options_chirho("ghcjs", "javascript", &[]),
        ("-DPLAIN -DAND_BINDS_TIGHTER".to_owned(), true)
    );
}

const FIELDS_CHIRHO: &str = "\
library
    build-depends: rts == 1.0.*, exact == @Wanted@.0
        , any-version,
    reexported-modules: Inner.Module as Outer.Module
        , Kept.Name
    default-language: Haskell2010
    default-extensions: NoImplicitPrelude, MagicHash
    Autogen-Modules: Written.By.Build
    other-modules: Written.By.Build
    include-dirs: include other/include
    c-sources: cbits/a.c
        cbits/b.c
";

#[test]
fn fields_are_taken_apart_chirho() {
    let library_chirho = on_mac_chirho(FIELDS_CHIRHO).expect("the sample");
    assert_eq!(library_chirho.name_chirho, "sample");
    assert_eq!(library_chirho.version_chirho, [1, 2, 3]);
    let dependency_chirho = |name_chirho: &str, range_chirho| DependencyChirho {
        name_chirho: name_chirho.to_owned(),
        range_chirho,
    };
    assert_eq!(
        library_chirho.build_depends_chirho,
        [
            dependency_chirho("rts", VersionRangeChirho::WithinChirho(vec![1, 0])),
            dependency_chirho("exact", VersionRangeChirho::ExactlyChirho(vec![9, 1401, 0])),
            dependency_chirho("any-version", VersionRangeChirho::AnyChirho),
        ]
    );
    let reexport_chirho = |original_chirho: &str, name_chirho: &str| ReexportChirho {
        original_chirho: original_chirho.to_owned(),
        name_chirho: name_chirho.to_owned(),
    };
    assert_eq!(
        library_chirho.reexported_modules_chirho,
        [
            reexport_chirho("Inner.Module", "Outer.Module"),
            reexport_chirho("Kept.Name", "Kept.Name"),
        ]
    );
    assert_eq!(
        library_chirho.default_language_chirho.as_deref(),
        Some("Haskell2010")
    );
    assert_eq!(
        library_chirho.default_extensions_chirho,
        ["NoImplicitPrelude", "MagicHash"]
    );
    assert_eq!(library_chirho.autogen_modules_chirho, ["Written.By.Build"]);
    assert_eq!(library_chirho.other_modules_chirho, ["Written.By.Build"]);
    assert_eq!(
        library_chirho.include_dirs_chirho,
        ["include", "other/include"]
    );
    assert_eq!(library_chirho.c_sources_chirho, ["cbits/a.c", "cbits/b.c"]);
    // Cabal's source directory for a library that names none.
    assert_eq!(library_chirho.hs_source_dirs_chirho, ["."]);
    assert!(library_chirho.buildable_chirho);
}

#[test]
fn version_ranges_admit_what_cabal_admits_chirho() {
    let within_chirho = VersionRangeChirho::WithinChirho(vec![1, 0]);
    assert!(within_chirho.admits_chirho(&[1, 0]));
    assert!(within_chirho.admits_chirho(&[1, 0, 3]));
    assert!(!within_chirho.admits_chirho(&[1, 1]));
    assert!(!within_chirho.admits_chirho(&[1]));
    let exactly_chirho = VersionRangeChirho::ExactlyChirho(vec![9, 1401, 0]);
    assert!(exactly_chirho.admits_chirho(&[9, 1401, 0]));
    assert!(!exactly_chirho.admits_chirho(&[9, 1401]));
    assert!(!exactly_chirho.admits_chirho(&[9, 1401, 0, 1]));
    assert!(VersionRangeChirho::AnyChirho.admits_chirho(&[0]));
}

/// What the reader does not know stops it, with the line. Each sample is wrong in one
/// thing only, three lines of head before it, and is read for 64-bit ARM macOS.
const REFUSED_CHIRHO: &[(&str, u32)] = &[
    // A library field, a package field and a section this reader does not know.
    ("library\n    exposed-modules: A\n    mixins: base\n", 6),
    ("data-files: x\nlibrary\n", 4),
    ("executable tool\n    main-is: Main.hs\nlibrary\n", 4),
    ("library\n    flag inner\n        default: True\n", 5),
    ("flag f\n    lib-version: 1\nlibrary\n", 5),
    // A fault in a branch that this target does not choose.
    ("library\n    if os(windows)\n        mixins: x\n", 6),
    // Tests and names outside the ones Cabal's own libraries use.
    (
        "library\n    if impl(ghc >= 9.0)\n        exposed-modules: A\n",
        5,
    ),
    ("library\n    if os(beos)\n        buildable: False\n", 5),
    ("library\n    if arch(pdp11)\n        buildable: False\n", 5),
    ("library\n    if flag(nope)\n        buildable: False\n", 5),
    // Conditions that are not whole.
    ("library\n    if\n        buildable: True\n", 5),
    ("library\n    if os(osx\n        buildable: True\n", 5),
    ("library\n    if (os(osx)\n        buildable: True\n", 5),
    ("library\n    if os(osx) &&\n        buildable: True\n", 5),
    (
        "library\n    if os(osx) os(linux)\n        buildable: True\n",
        5,
    ),
    (
        "library\n    if os(osx) & os(linux)\n        buildable: True\n",
        5,
    ),
    // Branches out of place.
    ("library\n    else\n        exposed-modules: A\n", 5),
    (
        "library\n    if os(osx)\n        buildable: True\n    else\n        buildable: True\n    elif os(linux)\n        buildable: True\n",
        9,
    ),
    (
        "library\n    if os(osx)\n        buildable: True\n    exposed-modules: A\n    else\n        buildable: True\n",
        8,
    ),
    (
        "library\n    if os(osx)\n        buildable: True\n    else os(linux)\n        buildable: True\n",
        7,
    ),
    // Layout this reader does not follow.
    ("library\n\texposed-modules: A\n", 5),
    ("library {\n    exposed-modules: A\n}\n", 4),
    ("library\n    exposed-modules: A\n  other-modules: B\n", 6),
    // Values it cannot take apart.
    ("library\n    ghc-options: \"-Wall\"\n", 5),
    ("library\n    build-depends: rts == @Missing@.*\n", 5),
    ("library\n    build-depends: base >= 4 && < 5\n", 5),
    ("library\n    exposed-modules: lower.Case\n", 5),
    ("library\n    reexported-modules: A as B as C\n", 5),
    ("library\n    buildable: maybe\n", 5),
    // Things given twice.
    (
        "library\n    default-language: Haskell2010\n    default-language: GHC2021\n",
        6,
    ),
    ("name: again\nlibrary\n", 4),
    ("flag f\nflag F\nlibrary\n", 5),
    ("library\nlibrary\n", 5),
    ("library internal\n", 4),
];

#[test]
fn what_the_reader_does_not_know_stops_it_chirho() {
    for (rest_chirho, line_chirho) in REFUSED_CHIRHO {
        match on_mac_chirho(rest_chirho) {
            Ok(_) => panic!("accepted: {rest_chirho:?}"),
            Err(error_chirho) => assert_eq!(
                error_chirho.line_chirho, *line_chirho,
                "{rest_chirho:?}: {error_chirho}"
            ),
        }
    }
    // Faults that are about no single line.
    let whole_file_chirho = |text_chirho: &str, os_chirho: &str, flags_chirho: &[(&str, bool)]| {
        evaluate_chirho(
            text_chirho,
            &CabalEnvironmentChirho {
                os_chirho,
                arch_chirho: "aarch64",
                flags_chirho,
                substitutions_chirho: &[],
            },
        )
        .map(|_| ())
        .map_err(|error_chirho| error_chirho.line_chirho)
    };
    let whole_chirho = format!("{HEAD_CHIRHO}library\n");
    assert_eq!(whole_file_chirho(&whole_chirho, "osx", &[]), Ok(()));
    assert_eq!(
        whole_file_chirho(HEAD_CHIRHO, "osx", &[]),
        Err(0),
        "no library"
    );
    assert_eq!(
        whole_file_chirho("name: sample\nversion: 1\nlibrary\n", "osx", &[]),
        Err(0),
        "no cabal-version"
    );
    assert_eq!(
        whole_file_chirho("cabal-version: 3.0\nversion: 1\nlibrary\n", "osx", &[]),
        Err(0),
        "no name"
    );
    assert_eq!(
        whole_file_chirho("cabal-version: 3.0\nname: sample\nlibrary\n", "osx", &[]),
        Err(0),
        "no version"
    );
    assert_eq!(
        whole_file_chirho(&whole_chirho, "osx", &[("fast", true)]),
        Err(0),
        "a flag the file does not declare"
    );
    assert_eq!(
        whole_file_chirho(&whole_chirho, "plan9", &[]),
        Err(0),
        "an unknown system"
    );
    // A way of writing cabal files whose rules this reader does not follow.
    assert_eq!(
        whole_file_chirho(
            "cabal-version: 1.10\nname: sample\nversion: 1\nlibrary\n",
            "osx",
            &[]
        ),
        Err(1)
    );
    assert_eq!(
        whole_file_chirho(
            "cabal-version: 3.0\nname: sample\nversion: 1.x\nlibrary\n",
            "osx",
            &[]
        ),
        Err(3)
    );
}

fn cabal_text_chirho(package_chirho: BootPackageChirho) -> &'static str {
    let file_chirho = format!(
        "{}/{}",
        package_chirho.root_chirho(),
        package_chirho.cabal_file_chirho()
    );
    embedded_file_chirho(&file_chirho).unwrap_or_else(|| panic!("{file_chirho} is not embedded"))
}

fn on_target_chirho(
    package_chirho: BootPackageChirho,
    flags_chirho: &[(&str, bool)],
) -> LibraryChirho {
    evaluate_chirho(
        cabal_text_chirho(package_chirho),
        &environment_chirho(
            TARGET_CHIRHO.cabal_os_chirho,
            TARGET_CHIRHO.cabal_arch_chirho,
            flags_chirho,
        ),
    )
    .unwrap_or_else(|error_chirho| panic!("{}: {error_chirho}", package_chirho.name_chirho()))
}

fn sorted_chirho<T: Ord + Clone>(items_chirho: &[T]) -> Vec<T> {
    let mut sorted_chirho = items_chirho.to_vec();
    sorted_chirho.sort();
    sorted_chirho
}

/// `ghc-pkg` lists the exposed modules sorted by name and the hidden ones in the order
/// Cabal gathered them, so the hidden list checks the order of this reader too.
fn assert_installed_chirho(library_chirho: &LibraryChirho, installed_chirho: &InstalledChirho) {
    let name_chirho = &library_chirho.name_chirho;
    assert_eq!(
        library_chirho.version_chirho, installed_chirho.version_chirho,
        "{name_chirho}"
    );
    assert_eq!(
        sorted_chirho(&library_chirho.exposed_modules_chirho),
        sorted_chirho(&installed_chirho.exposed_chirho),
        "{name_chirho}"
    );
    assert_eq!(
        library_chirho.other_modules_chirho, installed_chirho.hidden_chirho,
        "{name_chirho}"
    );
    let reexported_chirho: Vec<(String, String)> = library_chirho
        .reexported_modules_chirho
        .iter()
        .map(|reexport_chirho| {
            (
                reexport_chirho.name_chirho.clone(),
                reexport_chirho.original_chirho.clone(),
            )
        })
        .collect();
    assert_eq!(
        sorted_chirho(&reexported_chirho),
        sorted_chirho(&installed_chirho.reexported_chirho),
        "{name_chirho}"
    );
}

/// The three vendored cabal files, read for the target and the bignum backend the
/// installed GHC was built with, describe the packages that GHC has installed.
#[test]
fn real_files_describe_the_installed_packages_chirho() {
    let installed_chirho = installed_chirho();
    let on_gmp_chirho = on_target_chirho(
        BootPackageChirho::GhcInternalChirho,
        &[("bignum-gmp", true)],
    );
    assert!(on_gmp_chirho.buildable_chirho);
    assert_installed_chirho(&on_gmp_chirho, &installed_chirho["ghc-internal"]);
    for package_chirho in [
        BootPackageChirho::GhcPrimChirho,
        BootPackageChirho::BaseChirho,
    ] {
        let library_chirho = on_target_chirho(package_chirho, &[]);
        assert!(library_chirho.buildable_chirho);
        assert_installed_chirho(
            &library_chirho,
            &installed_chirho[package_chirho.name_chirho()],
        );
    }
    assert_eq!(
        installed_chirho["rts"].version_chirho,
        TARGET_CHIRHO.rts_version_chirho
    );
}

/// This compiler builds ghc-internal on the bignum backend written in Haskell: the same
/// modules as the installed one without its GMP backend, and no C source for GMP.
#[test]
fn this_compilers_ghc_internal_is_the_native_one_chirho() {
    const GMP_BACKEND_CHIRHO: &str = "GHC.Internal.Bignum.Backend.GMP";
    let native_chirho = BootPackageChirho::GhcInternalChirho
        .library_chirho(&TARGET_CHIRHO)
        .expect("ghc-internal for the target");
    let on_gmp_chirho = on_target_chirho(
        BootPackageChirho::GhcInternalChirho,
        &[("bignum-gmp", true)],
    );
    assert_eq!(native_chirho.cpp_options_chirho, ["-DBIGNUM_NATIVE"]);
    assert_eq!(on_gmp_chirho.cpp_options_chirho, ["-DBIGNUM_GMP"]);
    assert_eq!(
        native_chirho.exposed_modules_chirho,
        on_gmp_chirho.exposed_modules_chirho
    );
    let without_gmp_chirho: Vec<String> = on_gmp_chirho
        .other_modules_chirho
        .iter()
        .filter(|module_chirho| *module_chirho != GMP_BACKEND_CHIRHO)
        .cloned()
        .collect();
    assert_eq!(native_chirho.other_modules_chirho, without_gmp_chirho);
    assert_ne!(on_gmp_chirho.other_modules_chirho, without_gmp_chirho);
    let for_gmp_chirho = |library_chirho: &LibraryChirho| {
        library_chirho
            .c_sources_chirho
            .iter()
            .filter(|source_chirho| source_chirho.contains("gmp"))
            .count()
    };
    assert_eq!(for_gmp_chirho(&native_chirho), 0);
    assert_eq!(for_gmp_chirho(&on_gmp_chirho), 1);
}

/// The file itself says which choices of backend cannot be built: none, or two.
#[test]
fn ghc_internal_needs_exactly_one_bignum_backend_chirho() {
    let buildable_chirho = |flags_chirho: &[(&str, bool)]| {
        on_target_chirho(BootPackageChirho::GhcInternalChirho, flags_chirho).buildable_chirho
    };
    assert!(buildable_chirho(&[("bignum-native", true)]));
    assert!(buildable_chirho(&[("bignum-gmp", true)]));
    assert!(buildable_chirho(&[("bignum-ffi", true)]));
    assert!(buildable_chirho(&[
        ("bignum-native", true),
        ("bignum-check", true)
    ]));
    assert!(!buildable_chirho(&[]));
    assert!(!buildable_chirho(&[
        ("bignum-native", true),
        ("bignum-gmp", true)
    ]));
    assert!(!buildable_chirho(&[
        ("bignum-native", true),
        ("bignum-ffi", true)
    ]));
    assert!(!buildable_chirho(&[
        ("bignum-gmp", true),
        ("bignum-ffi", true)
    ]));
}

/// No cabal file switches the preprocessor on, sets an optimisation level or passes the
/// preprocessor a word of its own outside `cpp-options`: only a source's own pragmas and
/// the compiler's command line decide those.
#[test]
fn no_cabal_file_turns_the_preprocessor_on_chirho() {
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho = package_chirho
            .library_chirho(&TARGET_CHIRHO)
            .unwrap_or_else(|error_chirho| {
                panic!("{}: {error_chirho}", package_chirho.name_chirho())
            });
        let name_chirho = package_chirho.name_chirho();
        assert_eq!(
            library_chirho.default_language_chirho.as_deref(),
            Some("Haskell2010"),
            "{name_chirho}"
        );
        assert!(
            !library_chirho
                .default_extensions_chirho
                .iter()
                .any(|extension_chirho| extension_chirho == "CPP"),
            "{name_chirho}"
        );
        let decides_chirho = |option_chirho: &String| {
            ["-cpp", "-XCPP", "-fignore-asserts", "-fno-ignore-asserts"]
                .contains(&option_chirho.as_str())
                || option_chirho.starts_with("-O")
                || option_chirho.starts_with("-optP")
                || option_chirho.starts_with("-D")
                || option_chirho.starts_with("-U")
                || option_chirho.starts_with("-I")
        };
        assert!(
            !library_chirho.ghc_options_chirho.iter().any(decides_chirho),
            "{name_chirho}: {:?}",
            library_chirho.ghc_options_chirho
        );
    }
    let extensions_chirho = |package_chirho: BootPackageChirho| {
        package_chirho
            .library_chirho(&TARGET_CHIRHO)
            .expect("a library for the target")
            .default_extensions_chirho
    };
    assert_eq!(
        extensions_chirho(BootPackageChirho::GhcInternalChirho),
        ["NoImplicitPrelude"]
    );
    assert_eq!(
        extensions_chirho(BootPackageChirho::BaseChirho),
        ["NoImplicitPrelude"]
    );
    assert!(extensions_chirho(BootPackageChirho::GhcPrimChirho).is_empty());
}
