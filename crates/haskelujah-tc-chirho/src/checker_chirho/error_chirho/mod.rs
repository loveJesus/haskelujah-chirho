// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which error the constraints left over are reported as, and where:
//! `compiler/GHC/Tc/Errors.hs`. What GHC adds to help the reader is not here: the bindings in
//! scope, hole fits, candidate instances and the like.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod explain_chirho;
mod report_chirho;
mod reporter_chirho;

pub use report_chirho::*;
