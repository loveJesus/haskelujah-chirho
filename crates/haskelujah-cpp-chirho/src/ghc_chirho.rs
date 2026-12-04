// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What GHC's driver puts around the preprocessor for a Haskell source: `doCpp`,
//! `generatePackageVersionMacros` and `getGhcVersionIncludeFlags` of
//! `compiler/GHC/SysTools/Cpp.hs` in GHC 9.14.1, as data and one function.
//!
//! Every input GHC takes from its flags and package database is a field here, so a caller
//! cannot leave the platform, `ghcversion.h` or the package versions out by accident: a
//! macro that is missing reads as undefined, and `#ifdef` then takes the other branch
//! without a word. The words are put together in `doCpp`'s order, which matters wherever
//! one word undoes another.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::borrow::Cow;

use crate::{
    ConfigChirho, CppErrorChirho, FileReaderChirho, IncludeResolverChirho, IncludedFileChirho,
    LimitsChirho, MacroOptionChirho, PREDEFINES_NAME_CHIRHO, SearchPathChirho,
    command_line_error_chirho, preprocess_chirho,
};

/// What `doCpp` derives from a platform when no flag changes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhcPlatformChirho {
    /// `stringEncodeOS`: the name in `darwin_HOST_OS`.
    pub os_chirho: &'static str,
    /// `stringEncodeArch`: the name in `aarch64_HOST_ARCH`.
    pub arch_chirho: &'static str,
    /// `picPOpts`: code is position independent, which gives `-U__PIC__ -D__PIC__`.
    pub pic_chirho: bool,
    /// `sse_defs`, `fma_def` and `avx_defs`: the instruction-set macros, in that order.
    pub instruction_macros_chirho: &'static [&'static str],
    /// `io_manager_defs`: the Windows I/O manager macro comes before the MIO one.
    pub winio_chirho: bool,
}

impl GhcPlatformChirho {
    /// 64-bit ARM macOS, as GHC 9.14.1 printed its own preprocessor command there
    /// (`ghc -E -v3`).
    pub const AARCH64_DARWIN_CHIRHO: Self = Self {
        os_chirho: "darwin",
        arch_chirho: "aarch64",
        pic_chirho: true,
        instruction_macros_chirho: &["__FMA__"],
        winio_chirho: false,
    };
}

/// An exposed package: what GHC writes `VERSION_` and `MIN_VERSION_` macros for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackageVersionChirho<'a> {
    pub name_chirho: &'a str,
    /// The numbers of the version, most significant first.
    pub version_chirho: &'a [u32],
}

/// One Haskell source's preprocessor run as GHC sets it up.
#[derive(Clone, Copy)]
pub struct GhcCppChirho<'a> {
    /// The platform the code is compiled for: `_HOST_OS`, `_HOST_ARCH` and the macros that
    /// follow from it.
    pub target_chirho: GhcPlatformChirho,
    /// The platform the compiler itself runs on: `_BUILD_OS` and `_BUILD_ARCH`.
    pub build_chirho: GhcPlatformChirho,
    /// The `-optP` words in command-line order, cabal's `cpp-options` among them. `-D`,
    /// `-U`, `-I` and `-include` are understood, with the argument joined to the word or
    /// as the next word. They come before everything GHC adds.
    pub user_options_chirho: &'a [&'a str],
    /// The `-I` directories GHC passes: its own `-I` flags, then the include directories of
    /// the packages in scope.
    pub include_directories_chirho: &'a [&'a str],
    /// The name `ghcversion.h` is forced in under. `getGhcVersionIncludeFlags` finds it in
    /// the include directories of the `rts` package.
    pub ghc_version_header_chirho: &'a str,
    /// Every exposed package. With none, GHC writes no file of package macros, and so
    /// does this.
    pub packages_chirho: &'a [PackageVersionChirho<'a>],
    /// The name the file of package macros has in line markers. GHC writes a temporary
    /// file and passes its path.
    pub package_macros_name_chirho: &'a str,
    /// `-fignore-asserts`.
    pub ignore_asserts_chirho: bool,
    pub reader_chirho: &'a dyn FileReaderChirho,
    pub limits_chirho: LimitsChirho,
}

/// `generatePackageVersionMacros`: the text of the file GHC forces in after `ghcversion.h`.
///
/// A version shorter than three numbers is filled up with zeros in the comparison macro,
/// and a dash in a package name becomes an underscore.
pub fn package_version_macros_chirho(packages_chirho: &[PackageVersionChirho<'_>]) -> String {
    let mut text_chirho = String::new();
    for package_chirho in packages_chirho {
        let name_chirho = package_chirho.name_chirho.replace('-', "_");
        let version_chirho = package_chirho
            .version_chirho
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".");
        let part_chirho = |index_chirho: usize| {
            package_chirho
                .version_chirho
                .get(index_chirho)
                .copied()
                .unwrap_or(0)
        };
        let (major1_chirho, major2_chirho, minor_chirho) =
            (part_chirho(0), part_chirho(1), part_chirho(2));
        text_chirho.push_str(&format!(
            "#define VERSION_{name_chirho} \"{version_chirho}\"\n\
             #define MIN_VERSION_{name_chirho}(major1,major2,minor) (\\\n  \
             (major1) <  {major1_chirho} || \\\n  \
             (major1) == {major1_chirho} && (major2) <  {major2_chirho} || \\\n  \
             (major1) == {major1_chirho} && (major2) == {major2_chirho} && (minor) <= {minor_chirho})\n\n"
        ));
    }
    text_chirho
}

/// The preprocessor's command line as `doCpp` builds it, by kind of word. clang reads the
/// `-D` and `-U` words in order, then the `-include` words in order.
pub(crate) struct CommandChirho<'a> {
    /// Whether the word defines (`-D`) or undefines (`-U`), and its text.
    pub(crate) macro_words_chirho: Vec<(bool, Cow<'a, str>)>,
    pub(crate) include_directories_chirho: Vec<&'a str>,
    pub(crate) forced_includes_chirho: Vec<&'a str>,
}

/// The argument of a user option: the rest of the word, or the next word.
fn argument_chirho<'a>(
    word_chirho: &'a str,
    flag_chirho: &str,
    words_chirho: &mut impl Iterator<Item = &'a str>,
) -> Result<&'a str, CppErrorChirho> {
    let joined_chirho = &word_chirho[flag_chirho.len()..];
    if !joined_chirho.is_empty() {
        return Ok(joined_chirho);
    }
    words_chirho.next().ok_or_else(|| {
        command_line_error_chirho(format!(
            "the preprocessor option {flag_chirho} has no argument"
        ))
    })
}

// workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho (GHC's command line)
pub(crate) fn command_chirho<'a>(
    ghc_chirho: &GhcCppChirho<'a>,
) -> Result<CommandChirho<'a>, CppErrorChirho> {
    let mut command_chirho = CommandChirho {
        macro_words_chirho: Vec::new(),
        include_directories_chirho: Vec::new(),
        forced_includes_chirho: Vec::new(),
    };
    // `runSourceCodePreprocessor` puts the user's words first.
    let mut words_chirho = ghc_chirho.user_options_chirho.iter().copied();
    while let Some(word_chirho) = words_chirho.next() {
        if word_chirho.starts_with("-include") {
            let file_chirho = argument_chirho(word_chirho, "-include", &mut words_chirho)?;
            command_chirho.forced_includes_chirho.push(file_chirho);
        } else if word_chirho.starts_with("-D") {
            let define_chirho = argument_chirho(word_chirho, "-D", &mut words_chirho)?;
            command_chirho
                .macro_words_chirho
                .push((true, Cow::Borrowed(define_chirho)));
        } else if word_chirho.starts_with("-U") {
            let name_chirho = argument_chirho(word_chirho, "-U", &mut words_chirho)?;
            command_chirho
                .macro_words_chirho
                .push((false, Cow::Borrowed(name_chirho)));
        } else if word_chirho.starts_with("-I") {
            let directory_chirho = argument_chirho(word_chirho, "-I", &mut words_chirho)?;
            command_chirho
                .include_directories_chirho
                .push(directory_chirho);
        } else {
            return Err(command_line_error_chirho(format!(
                "the preprocessor option {word_chirho} is not supported"
            )));
        }
    }
    command_chirho
        .include_directories_chirho
        .extend(ghc_chirho.include_directories_chirho);

    let target_chirho = ghc_chirho.target_chirho;
    let build_chirho = ghc_chirho.build_chirho;
    let define_chirho = |text_chirho: &'static str| (true, Cow::Borrowed(text_chirho));
    // target_defs. Code that is compiled calls the compiler's platform BUILD and its own
    // platform HOST.
    let mut words_chirho: Vec<(bool, Cow<'a, str>)> = vec![
        (
            true,
            Cow::Owned(format!("{}_BUILD_OS", build_chirho.os_chirho)),
        ),
        (
            true,
            Cow::Owned(format!("{}_BUILD_ARCH", build_chirho.arch_chirho)),
        ),
        (
            true,
            Cow::Owned(format!("{}_HOST_OS", target_chirho.os_chirho)),
        ),
        (
            true,
            Cow::Owned(format!("{}_HOST_ARCH", target_chirho.arch_chirho)),
        ),
        // backend_defs: none, as with GHC's native code generator. Then th_defs.
        define_chirho("__GLASGOW_HASKELL_TH__"),
    ];
    // asserts_def.
    if ghc_chirho.ignore_asserts_chirho {
        words_chirho.push(define_chirho("__GLASGOW_HASKELL_ASSERTS_IGNORED__"));
    }
    // hscpp_opts.
    if target_chirho.pic_chirho {
        words_chirho.push((false, Cow::Borrowed("__PIC__")));
        words_chirho.push(define_chirho("__PIC__"));
    }
    // sse_defs, fma_def, avx_defs.
    words_chirho.extend(
        target_chirho
            .instruction_macros_chirho
            .iter()
            .copied()
            .map(define_chirho),
    );
    // io_manager_defs.
    if target_chirho.winio_chirho {
        words_chirho.push(define_chirho("__IO_MANAGER_WINIO__=1"));
    }
    words_chirho.push(define_chirho("__IO_MANAGER_MIO__=1"));
    command_chirho.macro_words_chirho.extend(words_chirho);

    command_chirho
        .forced_includes_chirho
        .push(ghc_chirho.ghc_version_header_chirho);
    // mb_macro_include.
    if !ghc_chirho.packages_chirho.is_empty() {
        command_chirho
            .forced_includes_chirho
            .push(ghc_chirho.package_macros_name_chirho);
    }
    Ok(command_chirho)
}

/// Header search with the generated file of package macros put in front of it. GHC passes
/// that file by an absolute path, which clang opens as written.
struct WithPackageMacrosChirho<'a> {
    search_chirho: SearchPathChirho<'a>,
    name_chirho: &'a str,
    text_chirho: &'a str,
}

impl IncludeResolverChirho for WithPackageMacrosChirho<'_> {
    fn resolve_chirho(
        &self,
        name_chirho: &str,
        angled_chirho: bool,
        includer_chirho: &str,
    ) -> Option<IncludedFileChirho> {
        if !angled_chirho
            && includer_chirho == PREDEFINES_NAME_CHIRHO
            && name_chirho == self.name_chirho
        {
            return Some(IncludedFileChirho {
                name_chirho: name_chirho.to_owned(),
                identity_chirho: name_chirho.to_owned(),
                text_chirho: self.text_chirho.to_owned(),
            });
        }
        self.search_chirho
            .resolve_chirho(name_chirho, angled_chirho, includer_chirho)
    }
}

/// Preprocesses one Haskell source as GHC 9.14.1 does when the CPP extension is on. The
/// result is what GHC's own preprocessor run writes, which its lexer then reads.
// workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho (GHC's run)
pub fn ghc_preprocess_chirho(
    main_name_chirho: &str,
    main_text_chirho: &str,
    ghc_chirho: &GhcCppChirho<'_>,
) -> Result<String, CppErrorChirho> {
    let command_chirho = command_chirho(ghc_chirho)?;
    let macro_options_chirho: Vec<MacroOptionChirho<'_>> = command_chirho
        .macro_words_chirho
        .iter()
        .map(|(define_chirho, text_chirho)| {
            if *define_chirho {
                MacroOptionChirho::DefineChirho(text_chirho)
            } else {
                MacroOptionChirho::UndefineChirho(text_chirho)
            }
        })
        .collect();
    let package_macros_chirho = package_version_macros_chirho(ghc_chirho.packages_chirho);
    let resolver_chirho = WithPackageMacrosChirho {
        search_chirho: SearchPathChirho {
            include_directories_chirho: &command_chirho.include_directories_chirho,
            reader_chirho: ghc_chirho.reader_chirho,
        },
        name_chirho: ghc_chirho.package_macros_name_chirho,
        text_chirho: &package_macros_chirho,
    };
    preprocess_chirho(
        main_name_chirho,
        main_text_chirho,
        &ConfigChirho {
            macro_options_chirho: &macro_options_chirho,
            forced_includes_chirho: &command_chirho.forced_includes_chirho,
            resolver_chirho: &resolver_chirho,
            limits_chirho: ghc_chirho.limits_chirho,
        },
    )
}
