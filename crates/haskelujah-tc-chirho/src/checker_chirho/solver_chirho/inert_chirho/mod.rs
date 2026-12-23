// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the solver has done, by what it is looked up by, and what it still has to do:
//! `compiler/GHC/Tc/Solver/InertSet.hs` and `compiler/GHC/Tc/Solver/Types.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod app_map_chirho;
mod inert_set_chirho;
mod kick_out_chirho;
mod work_list_chirho;

pub use app_map_chirho::*;
pub use inert_set_chirho::*;
pub use kick_out_chirho::*;
pub use work_list_chirho::*;
