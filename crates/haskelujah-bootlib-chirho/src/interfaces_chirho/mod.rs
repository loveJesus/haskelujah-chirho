// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The typed interfaces of the libraries that come with GHC 9.14.1, as GHC itself wrote
//! them: exports, fixities, declarations, instances, warnings, under GHC's own names for
//! them. They answer an import of a library module before the library is compiled here,
//! the way a compiler starts from an older one, and are what our own compile of the same
//! sources is compared with.
//!
//! [`LibraryInterfacesChirho::embedded_chirho`] unpacks the file and its tables of
//! strings, modules and names. A module is read when it is asked for, and a declaration
//! when one of its names is looked up. `reference-chirho/interfaces-chirho` makes the file.
//!
//! Three things to know when reading them:
//!
//! - GHC keeps what it has built in (`Int`, `Bool`, lists, tuples, `~`, the primitive
//!   types and operations) out of its interfaces. Those declarations are in
//!   [`ModIfaceChirho::wired_in_chirho`]. A primitive type looks like a data type without
//!   constructors there; its module, `GHC.Internal.Prim`, tells them apart.
//! - GHC's ids that only its unfoldings lead to are left out, and so are unfoldings,
//!   strictness, rules, annotations and documentation.
//! - The interfaces are one target's ([`LibraryInterfacesChirho::platform_chirho`]).
//!
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

mod codec_chirho;
mod syntax_chirho;
mod tables_chirho;
#[cfg(test)]
mod tests_chirho;
mod types_chirho;

pub use codec_chirho::InterfaceErrorChirho;
pub use syntax_chirho::*;
pub use tables_chirho::*;
pub use types_chirho::*;
