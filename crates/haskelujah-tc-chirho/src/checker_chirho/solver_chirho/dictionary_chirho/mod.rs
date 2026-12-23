// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Class constraints: `compiler/GHC/Tc/Solver/Dict.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod dict_chirho;
mod local_inst_chirho;
mod super_classes_chirho;

pub(super) use super_classes_chirho::{DO_NOT_EXPAND_CHIRHO, SubclassChirho};
