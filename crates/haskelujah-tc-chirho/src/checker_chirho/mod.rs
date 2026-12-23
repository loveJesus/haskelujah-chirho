// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The type checker. This module is a port of GHC 9.14.1's, under GHC's licence
//! (`LICENSE-ghc-chirho.txt` beside this crate's manifest). Its static world is here: types,
//! what declarations make, and the environment that brings in the libraries' interfaces.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

pub mod environment_chirho;
pub mod lazy_chirho;
pub mod things_chirho;
pub mod types_chirho;
