// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC 9.14.1's `ghc-internal`, `ghc-prim` and `base` libraries inside the compiler,
//! unmodified, with what building them for a target needs.
//!
//! `vendor-chirho/` holds the three libraries as the published source tarball has them,
//! the two runtime headers their modules include, the licences, and the five headers
//! GHC's build generates for a target. The files the compiler reads are embedded in the
//! binary ([`embedded_file_chirho`]), so compiling Haskell needs no GHC installation and
//! no file of GHC's on disk.
//!
//! [`BootLibraryChirho::plan_chirho`] reads a package's own cabal file for the target:
//! its modules, default extensions, options and dependencies. Nothing of that is written
//! a second time by hand here. [`BootLibraryChirho::preprocess_chirho`] is the
//! preprocessor run GHC makes for one of its sources, and
//! `reference-chirho/compare_ghc_chirho.py` measures it against `ghc -E`.
//! [`BootLibraryChirho::ready_chirho`] takes a source from its text to what the parser is
//! given: the source's own header says whether that run happens and with what. A `.hsc`
//! source is first read by hsc2hs in typing mode ([`BootLibraryChirho::hsc_typing_chirho`]),
//! which writes its Haskell with placeholders for the values hsc2hs computes in C.
//!
//! [`interfaces_chirho`] is the libraries' typed interfaces as GHC wrote them, for
//! programs that import a library before it is compiled here.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

#![forbid(unsafe_code)]
#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

mod cabal_chirho;
mod embedded_chirho;
mod files_chirho;
mod hsc_chirho;
pub mod interfaces_chirho;
mod package_chirho;
mod profile_chirho;
mod source_chirho;
#[cfg(test)]
mod tests_chirho;

pub use crate::cabal_chirho::{
    CabalEnvironmentChirho, CabalErrorChirho, DependencyChirho, LibraryChirho, ReexportChirho,
    VersionRangeChirho, evaluate_chirho,
};
pub use crate::files_chirho::{
    EmbeddedReaderChirho, embedded_below_chirho, embedded_file_chirho, embedded_files_chirho,
};
pub use crate::hsc_chirho::{
    HscErrorChirho, HscErrorKindChirho, HscModeChirho, HscOutputChirho, HscReadingChirho,
    PlaceholderChirho, PlaceholderKindChirho,
};
pub use crate::package_chirho::{
    BootErrorChirho, BootLibraryChirho, BootPackageChirho, ModuleSourceChirho, SourceKindChirho,
    SourceOptionsChirho,
};
pub use crate::profile_chirho::{
    BootProfileChirho, GHC_INTERNAL_FLAGS_CHIRHO, PACKAGE_MACROS_NAME_CHIRHO,
    PROJECT_VERSION_FOR_LIB_CHIRHO,
};
pub use crate::source_chirho::{ReadySourceChirho, SourceErrorChirho};
