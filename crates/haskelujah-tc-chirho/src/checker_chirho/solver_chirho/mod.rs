// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The constraint solver: `compiler/GHC/Tc/Solver.hs` and `compiler/GHC/Tc/Solver/` of GHC
//! 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod default_chirho;
mod dictionary_chirho;
mod equality_chirho;
mod evidence_chirho;
mod implication_chirho;
mod inert_chirho;
mod infer_chirho;
mod monad_chirho;
mod quantified_chirho;
mod rewrite_chirho;
mod solve_chirho;
mod top_chirho;

pub use evidence_chirho::*;
pub use inert_chirho::*;
pub use infer_chirho::*;
pub use monad_chirho::*;

#[cfg(test)]
mod tests_chirho;
