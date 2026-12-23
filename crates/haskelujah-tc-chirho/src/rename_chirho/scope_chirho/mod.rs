// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Scopes: binding names in one, what is wrong with a name that is bound twice, hides
//! another or is not used, fixities, and expressions the compiler writes.
//! `compiler/GHC/Rename/Utils.hs` and `compiler/GHC/Rename/Fixity.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

mod bind_chirho;
mod fixity_chirho;
mod generate_chirho;
mod unused_chirho;

pub use bind_chirho::*;
pub use fixity_chirho::*;
pub use generate_chirho::*;
