// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Constraints and their evidence, ported from `compiler/GHC/Tc/Types` of GHC 9.14.1. A
//! constraint is a type to find evidence for, with where it comes from; an implication holds
//! the constraints that may use skolems and givens the others may not.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod coercion_chirho;
mod ct_chirho;
mod ct_loc_chirho;
mod evidence_chirho;
mod origin_chirho;
mod reduction_chirho;
mod wanted_chirho;

pub use coercion_chirho::*;
pub use ct_chirho::*;
pub use ct_loc_chirho::*;
pub use evidence_chirho::*;
pub use origin_chirho::*;
pub use reduction_chirho::*;
pub use wanted_chirho::*;
