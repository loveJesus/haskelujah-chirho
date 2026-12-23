// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The syntax tree of GHC 9.14.1: a port of `compiler/Language/Haskell/Syntax` with the
//! names and small types it stands on.
//!
//! Types, constructors and fields follow GHC's, so that the parser, renamer and checker
//! ported from GHC read the same trees their originals read. What only serves printing a
//! source back exactly, and documentation comments, is left out.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho

pub mod basic_chirho;
pub mod binding_chirho;
pub mod builtin_chirho;
pub mod declaration_chirho;
pub mod expression_chirho;
pub mod literal_chirho;
pub mod module_chirho;
pub mod name_chirho;
pub mod pass_chirho;
pub mod pattern_chirho;
pub mod rdr_name_chirho;
pub mod symbol_chirho;
pub mod type_chirho;

pub use basic_chirho::*;
pub use binding_chirho::*;
pub use builtin_chirho::*;
pub use declaration_chirho::*;
pub use expression_chirho::*;
pub use literal_chirho::*;
pub use module_chirho::*;
pub use name_chirho::*;
pub use pass_chirho::*;
pub use pattern_chirho::*;
pub use rdr_name_chirho::*;
pub use symbol_chirho::*;
pub use type_chirho::*;
