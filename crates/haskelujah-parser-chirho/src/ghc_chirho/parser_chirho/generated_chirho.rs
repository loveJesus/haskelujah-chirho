// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The parser that the build script makes of `grammar_chirho/`: a function for each
//! production, and the tables. Here is only what those functions name.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (making the parser)

use std::collections::VecDeque;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::*;

use super::super::ambiguous_chirho::*;
use super::super::builders_chirho::*;
use super::super::message_chirho::{PResultChirho, ParseFailedChirho, PsErrorChirho};
use super::super::post_process_chirho::bindings_chirho::*;
use super::super::post_process_chirho::declarations_chirho::*;
use super::super::post_process_chirho::expressions_chirho::*;
use super::super::post_process_chirho::modules_chirho::*;
use super::super::post_process_chirho::patterns_chirho::*;
use super::super::post_process_chirho::types_chirho::*;
use super::super::state_chirho::PStateChirho;
use super::super::token_chirho::TokenChirho;
use super::{EntryChirho, StackChirho};

pub static TABLE_CHIRHO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/grammar_chirho.bin"));

include!(concat!(env!("OUT_DIR"), "/grammar_chirho.rs"));
