// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Zonking: replacing the variables that are solved by what they stand for, while the
//! checker runs. `compiler/GHC/Tc/Zonk` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod constraint_chirho;
mod type_chirho;

pub use constraint_chirho::*;
pub use type_chirho::*;
