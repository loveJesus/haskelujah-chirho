// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Machine mechanics taken out of `eval_chirho.rs`, one responsibility per
//! module: what the collector may treat as reachable (`roots_chirho`),
//! resuming the loop at a closure or value outside the static code
//! (`resume_chirho`), evaluation nested inside a primitive (`nested_chirho`),
//! and the primitives that nest (`control_chirho`).
//! workflow: next-pipeline-chirho/interpreter-space-chirho

mod control_chirho;
mod nested_chirho;
mod resume_chirho;
mod roots_chirho;
#[cfg(test)]
mod tests_chirho;

pub(super) use nested_chirho::SuspendedChirho;
pub(super) use resume_chirho::ResumeChirho;
pub(super) use roots_chirho::CodeRootsChirho;
