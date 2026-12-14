// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Next's checked source and interpreter API.
//! workflow: next-pipeline-chirho/crate-extraction-chirho

#![forbid(unsafe_code)]
#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

pub mod next_chirho;
pub use next_chirho::*;
