// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What GHC's `compiler/GHC/Parser/PostProcess.hs` does: turning what the grammar has read
//! into the tree, and refusing what the grammar let through.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho

pub mod bindings_chirho;
pub mod declarations_chirho;
pub mod expressions_chirho;
pub mod modules_chirho;
pub mod patterns_chirho;
pub mod types_chirho;
