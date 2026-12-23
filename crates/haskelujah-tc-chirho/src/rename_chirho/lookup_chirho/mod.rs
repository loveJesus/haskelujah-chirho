// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Looking names up: `compiler/GHC/Rename/Env.hs` and `compiler/GHC/Rename/Unbound.hs`.
//! Suggestions of similar names are left out, and so are GHCi's names that need no import.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

mod binder_chirho;
mod child_chirho;
mod field_chirho;
mod occurrence_chirho;
mod signature_chirho;
mod syntax_chirho;
#[cfg(test)]
mod tests_chirho;
mod unbound_chirho;
mod used_chirho;

pub use child_chirho::*;
pub use signature_chirho::*;
pub use syntax_chirho::*;
pub use unbound_chirho::*;
pub use used_chirho::*;
