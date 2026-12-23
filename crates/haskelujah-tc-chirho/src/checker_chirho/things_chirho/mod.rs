// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What declarations make: type constructors, data constructors, classes, pattern synonyms,
//! axioms and ids, ported from `compiler/GHC/Core` and `compiler/GHC/Types` of GHC 9.14.1.
//!
//! Each is a `Copy` handle to data that lives as long as the process, equal by the unique of
//! its name. The fields that close a knot (a class, its type constructor and the
//! constructor of its dictionaries mention each other) are lazy, as they are in GHC.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

mod axiom_chirho;
mod build_chirho;
pub mod builtin_chirho;
mod class_chirho;
mod con_like_chirho;
mod data_con_chirho;
mod id_chirho;
mod names_chirho;
mod pat_syn_chirho;
mod paterson_chirho;
mod predicate_chirho;
mod ty_con_chirho;
mod ty_con_facts_chirho;

pub use axiom_chirho::*;
pub use build_chirho::*;
pub use builtin_chirho::{LevityChirho, TyConKeyChirho};
pub use class_chirho::*;
pub use con_like_chirho::*;
pub use data_con_chirho::*;
pub use id_chirho::*;
pub use names_chirho::*;
pub use pat_syn_chirho::*;
pub use paterson_chirho::*;
pub use predicate_chirho::*;
pub use ty_con_chirho::*;
