// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What is in scope: things of the top level with the way each came there, names bound
//! inside declarations, what modules export, and sets of names. From GHC's
//! `compiler/GHC/Types/Name/Reader.hs`, `GREInfo.hs`, `Avail.hs` and `Name/Set.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

mod avail_chirho;
mod global_env_chirho;
mod gre_chirho;
mod info_chirho;
mod local_env_chirho;
mod name_set_chirho;

pub use avail_chirho::*;
pub use global_env_chirho::*;
pub use gre_chirho::*;
pub use info_chirho::*;
pub use local_env_chirho::*;
pub use name_set_chirho::*;
