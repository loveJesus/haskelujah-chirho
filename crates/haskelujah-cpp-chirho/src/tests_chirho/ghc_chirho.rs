// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What GHC's driver adds around the preprocessor, against what GHC 9.14.1 itself did on
//! 64-bit ARM macOS: the command `ghc -E -v3` printed and the file of package macros
//! `-keep-tmp-files` left behind. The boot library crate compares whole outputs with
//! `ghc -E`; these tests hold the two inputs of that run which no output shows.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use crate::ghc_chirho::command_chirho;
use crate::{
    COMMAND_LINE_NAME_CHIRHO, CppErrorKindChirho, GhcCppChirho, GhcPlatformChirho, LimitsChirho,
    PackageVersionChirho, ReadFileChirho, ghc_preprocess_chirho, package_version_macros_chirho,
};

const GHC_INTERNAL_CHIRHO: PackageVersionChirho<'static> = PackageVersionChirho {
    name_chirho: "ghc-internal",
    version_chirho: &[9, 1401, 0],
};
const RTS_CHIRHO: PackageVersionChirho<'static> = PackageVersionChirho {
    name_chirho: "rts",
    version_chirho: &[1, 0, 3],
};

/// Files of a made-up installation, by the path they are read at.
fn read_chirho(path_chirho: &str) -> Option<ReadFileChirho> {
    let text_chirho = match path_chirho {
        "/ghc/rts/include/ghcversion.h" => "#define __GLASGOW_HASKELL__ 914\n",
        "/ghc/rts/include/MachDeps.h" => "#define WORD_SIZE_IN_BITS 64\n",
        "./ForcedChirho.h" => "module ForcedChirho where\n#define SEVEN 7\nhelperChirho = SEVEN\n",
        _ => return None,
    };
    Some(ReadFileChirho {
        identity_chirho: path_chirho.to_owned(),
        text_chirho: text_chirho.to_owned(),
    })
}

fn ghc_chirho<'a>(
    user_options_chirho: &'a [&'a str],
    packages_chirho: &'a [PackageVersionChirho<'a>],
) -> GhcCppChirho<'a> {
    GhcCppChirho {
        target_chirho: GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
        build_chirho: GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
        user_options_chirho,
        include_directories_chirho: &["/ghc/ghc-internal/include", "/ghc/rts/include"],
        ghc_version_header_chirho: "/ghc/rts/include/ghcversion.h",
        packages_chirho,
        package_macros_name_chirho: "/tmp/ghc_tmp_2.h",
        ignore_asserts_chirho: false,
        reader_chirho: &read_chirho,
        limits_chirho: LimitsChirho::DEFAULT_CHIRHO,
    }
}

/// The file GHC 9.14.1 wrote for `-hide-all-packages -package rts -package ghc-internal`,
/// byte for byte. A version of two numbers is filled up with a zero.
#[test]
fn package_macros_are_ghcs_chirho() {
    assert_eq!(
        package_version_macros_chirho(&[GHC_INTERNAL_CHIRHO, RTS_CHIRHO]),
        "#define VERSION_ghc_internal \"9.1401.0\"\n\
         #define MIN_VERSION_ghc_internal(major1,major2,minor) (\\\n\
         \x20 (major1) <  9 || \\\n\
         \x20 (major1) == 9 && (major2) <  1401 || \\\n\
         \x20 (major1) == 9 && (major2) == 1401 && (minor) <= 0)\n\
         \n\
         #define VERSION_rts \"1.0.3\"\n\
         #define MIN_VERSION_rts(major1,major2,minor) (\\\n\
         \x20 (major1) <  1 || \\\n\
         \x20 (major1) == 1 && (major2) <  0 || \\\n\
         \x20 (major1) == 1 && (major2) == 0 && (minor) <= 3)\n\
         \n"
    );
    let short_chirho = package_version_macros_chirho(&[PackageVersionChirho {
        name_chirho: "containers",
        version_chirho: &[0, 8],
    }]);
    assert!(short_chirho.starts_with("#define VERSION_containers \"0.8\"\n"));
    assert!(short_chirho.ends_with("(major1) == 0 && (major2) == 8 && (minor) <= 0)\n\n"));
}

/// The words of the command GHC 9.14.1 printed, by kind and in its order, with cabal's
/// `-DBIGNUM_NATIVE` and `-Iinclude` given as `-optP` words in front.
#[test]
fn command_is_ghcs_chirho() {
    let user_options_chirho = ["-DBIGNUM_NATIVE", "-Iinclude", "-include", "ForcedChirho.h"];
    let packages_chirho = [GHC_INTERNAL_CHIRHO, RTS_CHIRHO];
    let built_chirho = command_chirho(&ghc_chirho(&user_options_chirho, &packages_chirho))
        .expect("the options are understood");
    let macro_words_chirho: Vec<String> = built_chirho
        .macro_words_chirho
        .iter()
        .map(|(define_chirho, text_chirho)| {
            format!("{}{text_chirho}", if *define_chirho { "-D" } else { "-U" })
        })
        .collect();
    assert_eq!(
        macro_words_chirho,
        [
            "-DBIGNUM_NATIVE",
            "-Ddarwin_BUILD_OS",
            "-Daarch64_BUILD_ARCH",
            "-Ddarwin_HOST_OS",
            "-Daarch64_HOST_ARCH",
            "-D__GLASGOW_HASKELL_TH__",
            "-U__PIC__",
            "-D__PIC__",
            "-D__FMA__",
            "-D__IO_MANAGER_MIO__=1",
        ]
    );
    assert_eq!(
        built_chirho.include_directories_chirho,
        ["include", "/ghc/ghc-internal/include", "/ghc/rts/include"]
    );
    assert_eq!(
        built_chirho.forced_includes_chirho,
        [
            "ForcedChirho.h",
            "/ghc/rts/include/ghcversion.h",
            "/tmp/ghc_tmp_2.h"
        ]
    );

    // With no package exposed GHC passes no file of package macros.
    let bare_chirho = command_chirho(&ghc_chirho(&[], &[])).expect("no options at all");
    assert_eq!(
        bare_chirho.forced_includes_chirho,
        ["/ghc/rts/include/ghcversion.h"]
    );

    // `-fignore-asserts`, which `-O` turns on. GHC printed its word between the Template
    // Haskell one and the position-independence ones for a module that sets
    // `OPTIONS_GHC -O2` (`GHC/Internal/Float/ConversionUtils.hs`).
    let ignoring_chirho = command_chirho(&GhcCppChirho {
        ignore_asserts_chirho: true,
        ..ghc_chirho(&[], &[])
    })
    .expect("no options at all");
    let names_chirho: Vec<&str> = ignoring_chirho
        .macro_words_chirho
        .iter()
        .map(|(_, text_chirho)| text_chirho.as_ref())
        .collect();
    assert_eq!(
        names_chirho[4..7],
        [
            "__GLASGOW_HASKELL_TH__",
            "__GLASGOW_HASKELL_ASSERTS_IGNORED__",
            "__PIC__"
        ]
    );
}

/// One run through the entry a compiler calls: the platform, `ghcversion.h`, the package
/// macros and a user's forced include all reach the source, and the forced include's own
/// text is kept in front of the main file with its line markers.
#[test]
fn a_run_sees_ghcs_whole_environment_chirho() {
    let source_chirho = "\
#if defined(__ASSEMBLER__) && defined(darwin_HOST_OS) && defined(__PIC__)
platformChirho = __GLASGOW_HASKELL__
#endif
#if MIN_VERSION_rts(1,0,3) && !MIN_VERSION_rts(1,0,4)
rtsChirho = VERSION_rts
#endif
#include \"MachDeps.h\"
valueChirho = helperChirho + SEVEN + WORD_SIZE_IN_BITS
";
    let user_options_chirho = ["-include", "ForcedChirho.h"];
    let packages_chirho = [GHC_INTERNAL_CHIRHO, RTS_CHIRHO];
    let output_chirho = ghc_preprocess_chirho(
        "MainChirho.hs",
        source_chirho,
        &ghc_chirho(&user_options_chirho, &packages_chirho),
    )
    .expect("the source is preprocessed");
    let lines_chirho: Vec<&str> = output_chirho.lines().collect();
    let position_chirho = |line_chirho: &str| {
        lines_chirho
            .iter()
            .position(|found_chirho| *found_chirho == line_chirho)
            .unwrap_or_else(|| panic!("no line {line_chirho:?} in:\n{output_chirho}"))
    };
    let order_chirho = [
        "# 1 \"MainChirho.hs\"",
        "# 1 \"./ForcedChirho.h\" 1",
        "module ForcedChirho where",
        "helperChirho = 7",
        "# 1 \"/ghc/rts/include/ghcversion.h\" 1",
        "# 1 \"/tmp/ghc_tmp_2.h\" 1",
        "# 1 \"MainChirho.hs\" 2",
        "platformChirho = 914",
        "rtsChirho = \"1.0.3\"",
        "# 1 \"/ghc/rts/include/MachDeps.h\" 1",
        "valueChirho = helperChirho + 7 + 64",
    ]
    .map(position_chirho);
    assert!(
        order_chirho.is_sorted(),
        "{order_chirho:?} in:\n{output_chirho}"
    );
}

/// A preprocessor option this crate does not know is refused, not passed over.
#[test]
fn unknown_user_options_are_refused_chirho() {
    for user_options_chirho in [&["-P"][..], &["-DA", "-imacros", "x.h"], &["-D"]] {
        let error_chirho =
            ghc_preprocess_chirho("M.hs", "x\n", &ghc_chirho(user_options_chirho, &[]))
                .expect_err("the option is refused");
        assert_eq!(
            (error_chirho.file_chirho.as_str(), error_chirho.kind_chirho),
            (
                COMMAND_LINE_NAME_CHIRHO,
                CppErrorKindChirho::UnsupportedChirho
            ),
            "{user_options_chirho:?}"
        );
    }
}
