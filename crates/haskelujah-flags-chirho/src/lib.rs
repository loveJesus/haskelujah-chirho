// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The top of a Haskell source as GHC 9.14.1 reads it before it parses: the `LANGUAGE`,
//! `OPTIONS_GHC`, `OPTIONS_HADDOCK` and `INCLUDE` pragmas in front of the first token
//! ([`header_options_chirho`]), and what the flags found there do ([`SessionChirho`]).
//! GHC reads a header twice: before the preprocessor, to learn whether the source asks
//! for it and with which words, and after it, for the flags the module is compiled with.
//!
//! Only the flags GHC's own libraries use are known so far. A flag outside that list
//! ends the reading with an error instead of being passed over: GHC may know it, and it
//! may change what the source means.
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

#![forbid(unsafe_code)]
#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

pub mod extension_chirho;
pub mod warning_chirho;
mod header_chirho;
pub mod line_marker_chirho;
pub mod pragma_word_chirho;
mod session_chirho;
#[cfg(test)]
mod tests_chirho;

use std::fmt;

pub use crate::header_chirho::{
    HeaderOptionChirho, byte_order_mark_length_chirho, header_options_chirho,
};
pub use crate::session_chirho::SessionChirho;

/// What `ghc --supported-extensions` prints for GHC 9.14.1 on 64-bit ARM macOS: every
/// name GHC takes in a `LANGUAGE` pragma and after `-X`, one a line. GHC's
/// `supportedExtensions` makes the list for the target: the JavaScript and WebAssembly
/// targets have `JavaScriptFFI` in addition, and AIX lacks `TemplateHaskell` and
/// `QuasiQuotes`. Every other target has this list.
const SUPPORTED_EXTENSIONS_CHIRHO: &str =
    include_str!("../reference-chirho/supported-extensions-9.14.1-chirho.txt");

/// The names GHC takes in a `LANGUAGE` pragma and after `-X`, in GHC's order.
pub fn supported_extensions_chirho() -> impl Iterator<Item = &'static str> {
    SUPPORTED_EXTENSIONS_CHIRHO.lines()
}

/// Whether GHC takes `name_chirho` in a `LANGUAGE` pragma.
pub fn is_supported_extension_chirho(name_chirho: &str) -> bool {
    supported_extensions_chirho().any(|supported_chirho| supported_chirho == name_chirho)
}

/// What kind of failure an error is, for a caller that must tell a wrong source from a gap
/// of this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagErrorKindChirho {
    /// GHC reports an error for this header or flag too.
    SourceChirho,
    /// This crate does not read it yet. GHC may accept it.
    UnsupportedChirho,
}

/// Why a header or a list of flags could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagErrorChirho {
    /// Where the fault is in the source text, as byte offsets. `None` for a word that
    /// did not come from a source.
    pub span_chirho: Option<(usize, usize)>,
    pub kind_chirho: FlagErrorKindChirho,
    pub message_chirho: String,
}

impl fmt::Display for FlagErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter_chirho.write_str(&self.message_chirho)
    }
}

impl std::error::Error for FlagErrorChirho {}
