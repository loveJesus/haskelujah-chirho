// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC 9.14.1's own front end in Rust: its lexer with the layout algorithm
//! (`compiler/GHC/Parser/Lexer.x`), its grammar (`compiler/GHC/Parser.y`) and what turns
//! what the grammar reads into the tree (`compiler/GHC/Parser/PostProcess.hs`). Functions
//! carry the names GHC gives them in their comments, so the two can be read side by side.
//! The tree is `haskelujah_syntax::hs_chirho`.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho

#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]
#![allow(
    clippy::boxed_local,
    reason = "trees nest by the thousand, so a node is passed on in the box it lives in and not copied to the stack at every level"
)]

mod ambiguous_chirho;
mod builders_chirho;
mod character_chirho;
mod lexer_chirho;
pub mod message_chirho;
pub mod parser_chirho;
mod post_process_chirho;
pub mod source_chirho;
pub mod state_chirho;
pub mod token_chirho;
