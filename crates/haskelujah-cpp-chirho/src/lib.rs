// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The C preprocessor GHC runs over Haskell sources that use the CPP extension, in Rust,
//! so that building Haskell needs no C compiler.
//!
//! GHC 9.14.1 on macOS calls `clang -E -undef -traditional -x assembler-with-cpp`. This
//! crate follows clang 21's own preprocessor for that dialect module by module, and its
//! tests compare the output byte for byte with clang's. Anything clang reports as an
//! error, and the few clang features left out here, end the run with an error instead of
//! producing text that could differ.
//! workflow: next-pipeline-chirho/preprocessor-chirho

#![forbid(unsafe_code)]
#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

mod conditional_chirho;
mod directive_chirho;
mod expand_chirho;
mod expression_chirho;
mod lexer_chirho;
mod macro_chirho;
mod preprocessor_chirho;
mod printer_chirho;
mod search_chirho;
#[cfg(test)]
mod tests_chirho;
mod token_chirho;

use std::fmt;

pub use crate::preprocessor_chirho::PREDEFINES_NAME_CHIRHO;
use crate::preprocessor_chirho::{EventChirho, PreprocessorChirho};
use crate::printer_chirho::PrinterChirho;
pub use crate::search_chirho::{
    DiskReaderChirho, FileReaderChirho, ReadFileChirho, SearchPathChirho,
};
use crate::token_chirho::{
    FaultChirho, KindChirho, is_identifier_continue_chirho, is_identifier_start_chirho,
};

/// The macros clang 21 defines by itself under `-undef -x assembler-with-cpp`, in its
/// order (measured with `clang -E -undef -dM -x assembler-with-cpp` on Apple clang
/// 21.0.0, arm64). They come before any `-D` definition.
pub const CLANG_PREDEFINES_CHIRHO: &[(&str, &str)] = &[
    ("__ASSEMBLER__", "1"),
    ("__GCC_HAVE_DWARF2_CFI_ASM", "1"),
    ("__STDC_EMBED_EMPTY__", "2"),
    ("__STDC_EMBED_FOUND__", "1"),
    ("__STDC_EMBED_NOT_FOUND__", "0"),
    ("__STDC_HOSTED__", "1"),
    ("__STDC_UTF_16__", "1"),
    ("__STDC_UTF_32__", "1"),
    ("__STDC_VERSION__", "201710L"),
];

/// A file found for an `#include`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncludedFileChirho {
    /// The name written in line markers and by `__FILE__`, and passed back as the
    /// including file of the `#include`s inside it. clang forms it from the directory
    /// the file was found through, so one file can have several names.
    pub name_chirho: String,
    /// The same for every name of one file. `#pragma once` and header guards keep a
    /// file with a known identity from being read again.
    pub identity_chirho: String,
    pub text_chirho: String,
}

/// Finds the files that `#include` names. The preprocessor itself never touches a file
/// system; [`SearchPathChirho`] is the resolver that searches `-I` directories as clang does.
pub trait IncludeResolverChirho {
    /// `name_chirho` is the text between the quotes or angle brackets, `angled_chirho`
    /// says which of the two it was, and `includer_chirho` is the name of the file that
    /// holds the directive.
    fn resolve_chirho(
        &self,
        name_chirho: &str,
        angled_chirho: bool,
        includer_chirho: &str,
    ) -> Option<IncludedFileChirho>;
}

impl<F> IncludeResolverChirho for F
where
    F: Fn(&str, bool, &str) -> Option<IncludedFileChirho>,
{
    fn resolve_chirho(
        &self,
        name_chirho: &str,
        angled_chirho: bool,
        includer_chirho: &str,
    ) -> Option<IncludedFileChirho> {
        self(name_chirho, angled_chirho, includer_chirho)
    }
}

/// What the command line of a preprocessor run supplies.
#[derive(Clone, Copy)]
pub struct ConfigChirho<'a> {
    /// Macros defined before the first line, in order, as `-DNAME=VALUE` does. A bare
    /// `-DNAME` is the value `1`.
    pub defines_chirho: &'a [(&'a str, &'a str)],
    /// Files included before the first line and after the definitions, in order, as
    /// `-include FILE` does. They are looked up as `#include "FILE"` from the file
    /// [`PREDEFINES_NAME_CHIRHO`].
    pub forced_includes_chirho: &'a [&'a str],
    pub resolver_chirho: &'a dyn IncludeResolverChirho,
}

/// Why a source could not be preprocessed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CppErrorChirho {
    pub file_chirho: String,
    /// The line in `file_chirho`, counted from 1 and following `#line`. Zero when the
    /// error is not about a line of a file.
    pub line_chirho: u32,
    pub message_chirho: String,
}

impl fmt::Display for CppErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter_chirho,
            "{}:{}: {}",
            self.file_chirho, self.line_chirho, self.message_chirho
        )
    }
}

impl std::error::Error for CppErrorChirho {}

/// The name errors carry when the command line itself is wrong.
const COMMAND_LINE_NAME_CHIRHO: &str = "<command line>";

fn command_line_error_chirho(message_chirho: String) -> CppErrorChirho {
    CppErrorChirho {
        file_chirho: COMMAND_LINE_NAME_CHIRHO.to_owned(),
        line_chirho: 0,
        message_chirho,
    }
}

/// The text clang lexes before the main file: one `#define` per definition, then one
/// `#include` per forced include. Each must stay on its own line of that text, so
/// anything that could end a line or a file name early is refused.
fn predefines_chirho(config_chirho: &ConfigChirho<'_>) -> Result<Option<String>, CppErrorChirho> {
    if config_chirho.defines_chirho.is_empty() && config_chirho.forced_includes_chirho.is_empty() {
        return Ok(None);
    }
    let mut text_chirho = String::new();
    for (name_chirho, value_chirho) in config_chirho.defines_chirho {
        let mut bytes_chirho = name_chirho.bytes();
        let plain_chirho = bytes_chirho.next().is_some_and(is_identifier_start_chirho)
            && bytes_chirho.all(is_identifier_continue_chirho);
        if !plain_chirho {
            return Err(command_line_error_chirho(format!(
                "the macro name '{name_chirho}' is not a plain identifier"
            )));
        }
        if value_chirho.contains(['\n', '\r']) {
            return Err(command_line_error_chirho(format!(
                "the value of the macro '{name_chirho}' contains a line break"
            )));
        }
        text_chirho.push_str("#define ");
        text_chirho.push_str(name_chirho);
        text_chirho.push(' ');
        text_chirho.push_str(value_chirho);
        text_chirho.push('\n');
    }
    for name_chirho in config_chirho.forced_includes_chirho {
        if name_chirho.is_empty() || name_chirho.contains(['"', '\\', '\n', '\r']) {
            return Err(command_line_error_chirho(format!(
                "the forced include name '{}' is empty or contains a quote, a backslash or a line break",
                name_chirho.escape_debug()
            )));
        }
        text_chirho.push_str("#include \"");
        text_chirho.push_str(name_chirho);
        text_chirho.push_str("\"\n");
    }
    Ok(Some(text_chirho))
}

/// Preprocesses one source file as GHC's `clang -E` call does.
///
/// The result starts with the line marker `# 1 "main_name_chirho"` and continues with
/// what clang writes after it has read its own definitions, the command line's
/// definitions and the forced includes: the text of the main file with directives
/// obeyed, macros expanded and a line marker wherever the lines stop counting up by
/// themselves. Text and markers that clang writes for the forced includes are left out.
// workflow: next-pipeline-chirho/preprocessor-chirho (the whole run)
pub fn preprocess_chirho(
    main_name_chirho: &str,
    main_text_chirho: &str,
    config_chirho: &ConfigChirho<'_>,
) -> Result<String, CppErrorChirho> {
    let predefines_chirho = predefines_chirho(config_chirho)?;
    // Nothing is written until the main file begins.
    let mut muted_chirho = predefines_chirho.is_some();
    let mut preprocessor_chirho = PreprocessorChirho::new_chirho(
        main_name_chirho,
        main_text_chirho,
        predefines_chirho,
        config_chirho.resolver_chirho,
    );
    let mut printer_chirho = PrinterChirho::new_chirho(main_name_chirho);
    loop {
        let token_chirho = match preprocessor_chirho.lex_chirho() {
            Ok(token_chirho) => token_chirho,
            Err(FaultChirho {
                file_chirho,
                line_chirho,
                message_chirho,
            }) => {
                return Err(CppErrorChirho {
                    file_chirho: preprocessor_chirho.file_names_chirho[file_chirho as usize]
                        .clone(),
                    line_chirho,
                    message_chirho,
                });
            }
        };
        // File changes that happened while this token was looked for come before it.
        for event_chirho in preprocessor_chirho.events_chirho.drain(..) {
            match event_chirho {
                EventChirho::MainFileChirho => muted_chirho = false,
                EventChirho::FileChirho(change_chirho) if !muted_chirho => {
                    printer_chirho
                        .file_changed_chirho(change_chirho, &preprocessor_chirho.file_names_chirho);
                }
                EventChirho::FileChirho(_) => {}
            }
        }
        if token_chirho.is_chirho(KindChirho::EofChirho) {
            return Ok(printer_chirho.finish_chirho());
        }
        if !muted_chirho {
            printer_chirho.token_chirho(&preprocessor_chirho.buffers_chirho, &token_chirho);
        }
    }
}
