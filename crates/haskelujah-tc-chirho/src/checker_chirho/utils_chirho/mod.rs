// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What both the solver and the generation of constraints use, ported from
//! `compiler/GHC/Tc/Utils` of GHC 9.14.1: new variables and constraints, instantiation,
//! skolemisation, unification and subsumption. All of it is methods of
//! [`TcM`](super::monad::TcM).
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod concrete_chirho;
mod exp_type_chirho;
mod fun_types_chirho;
mod instantiate_chirho;
mod meta_vars_chirho;
mod quantify_chirho;
mod rewritable_chirho;
mod skolemise_chirho;
mod subsumption_chirho;
mod unify_check_chirho;
mod unify_chirho;
mod wanted_chirho;

pub use concrete_chirho::*;
pub use exp_type_chirho::*;
pub use instantiate_chirho::*;
pub use quantify_chirho::*;
pub use rewritable_chirho::*;
pub use skolemise_chirho::*;
pub use subsumption_chirho::*;
pub use unify_check_chirho::*;
pub use unify_chirho::*;
