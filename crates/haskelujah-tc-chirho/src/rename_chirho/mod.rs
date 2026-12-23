// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The renamer: what every name in a module refers to. A port of GHC 9.14.1's
//! `compiler/GHC/Rename` with its modules, functions and data types, so that a question
//! about its behaviour is answered by reading GHC. It takes the parser's tree and gives the
//! same tree with names, declarations in dependency order, and the free variables of each.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

mod environment_chirho;
mod import_chirho;
mod lookup_chirho;
mod message_chirho;
mod pass_chirho;
mod reader_chirho;
mod scope_chirho;
mod type_chirho;

pub use environment_chirho::*;
pub use import_chirho::*;
pub use lookup_chirho::*;
pub use message_chirho::*;
pub use pass_chirho::*;
pub use reader_chirho::*;
pub use scope_chirho::*;
pub use type_chirho::*;
