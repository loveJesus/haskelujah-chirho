// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the boot libraries are built for: a target, and this compiler's own choices.
//!
//! A target's values are not written here by hand. The headers GHC's build generated for
//! it are embedded unchanged and read by the preprocessor itself, so a macro cannot drift
//! from the header it came from. This file names where they are, and the few things no
//! header says.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use haskelujah_cpp_chirho::GhcPlatformChirho;

/// `ProjectVersionForLib` of GHC 9.14.1: what its `configure` writes for
/// `@ProjectVersionForLib@` in the libraries' cabal files. It is the major version, a dot,
/// and the minor version and the patch level as two digits each.
pub const PROJECT_VERSION_FOR_LIB_CHIRHO: &str = "9.1401";

/// This compiler's flags for ghc-internal on every target: the bignum backend written in
/// Haskell, which needs no C library.
pub const GHC_INTERNAL_FLAGS_CHIRHO: &[(&str, bool)] = &[("bignum-native", true)];

/// The name the text of package version macros has in line markers. GHC writes that text
/// to a temporary file and passes its path; here it is never a file.
pub const PACKAGE_MACROS_NAME_CHIRHO: &str = "<package macros>";

/// The headers of GHC's runtime that are the same on every target, as a directory for
/// the preprocessor.
pub(crate) const RTS_INCLUDE_CHIRHO: &str = "/ghc-9.14.1/rts/include";

/// A target the boot libraries can be built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BootProfileChirho {
    /// GHC's name of the target.
    pub name_chirho: &'static str,
    /// The operating system and the architecture as cabal conditions name them.
    pub cabal_os_chirho: &'static str,
    pub cabal_arch_chirho: &'static str,
    /// What GHC's driver defines for the target when it preprocesses.
    pub platform_chirho: GhcPlatformChirho,
    /// The version of GHC's `rts` package, which `VERSION_rts` shows.
    pub rts_version_chirho: &'static [u32],
    /// The directory under `vendor-chirho/` with the headers GHC's build generated for the
    /// target: `rts/include` and `ghc-internal/include` below it.
    pub generated_root_chirho: &'static str,
}

impl BootProfileChirho {
    /// 64-bit ARM macOS, with the generated headers of the GHC 9.14.1 this crate is
    /// measured against.
    pub const AARCH64_APPLE_DARWIN_CHIRHO: Self = Self {
        name_chirho: "aarch64-apple-darwin",
        cabal_os_chirho: "osx",
        cabal_arch_chirho: "aarch64",
        platform_chirho: GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
        rts_version_chirho: &[1, 0, 3],
        generated_root_chirho: "ghc-9.14.1-aarch64-apple-darwin",
    };
}
