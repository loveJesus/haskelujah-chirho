// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The C preprocessor GHC runs over Haskell sources that use the CPP extension, in Rust,
//! so that building Haskell needs no C compiler.
//!
//! GHC 9.14.1 on macOS calls `clang -E -undef -traditional -x assembler-with-cpp`.
//! [`preprocess_chirho`] follows clang 21's own preprocessor for that dialect module by
//! module, and its tests compare the whole output byte for byte with clang's.
//! [`ghc_preprocess_chirho`] puts in front of it what GHC's driver adds for a Haskell
//! source: the platform macros, `ghcversion.h` and the package version macros. Anything
//! clang reports as an error, and the few clang features left out here, end the run with
//! an error instead of producing text that could differ.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

#![forbid(unsafe_code)]
#![allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]

mod ghc_chirho;
mod lexer_chirho;
mod macro_chirho;
mod preprocessor_chirho;
mod printer_chirho;
mod search_chirho;
#[cfg(test)]
mod tests_chirho;
mod token_chirho;

use std::fmt;

pub use crate::ghc_chirho::{
    GhcCppChirho, GhcPlatformChirho, PackageVersionChirho, ghc_preprocess_chirho,
    package_version_macros_chirho,
};
pub use crate::preprocessor_chirho::{COMMAND_LINE_NAME_CHIRHO, PREDEFINES_NAME_CHIRHO};
use crate::preprocessor_chirho::{EventChirho, PredefinesChirho, PreprocessorChirho};
use crate::printer_chirho::PrinterChirho;
pub use crate::search_chirho::{
    DiskReaderChirho, FileReaderChirho, ReadFileChirho, SearchPathChirho,
};
use crate::token_chirho::{KindChirho, PlaceChirho, is_horizontal_chirho};

/// The macros clang 21 defines by itself under `-undef -x assembler-with-cpp` for arm64
/// macOS, in the order it defines them (measured with `clang -E -undef -dD` on Apple clang
/// 21.0.0). clang reads them from its file `<built-in>` before the command line, so `-U`
/// can remove one and `-D` can redefine one.
const CLANG_PREDEFINES_CHIRHO: &[(&str, &str)] = &[
    ("__GCC_HAVE_DWARF2_CFI_ASM", "1"),
    ("__STDC_HOSTED__", "1"),
    ("__STDC_VERSION__", "201710L"),
    ("__STDC_UTF_16__", "1"),
    ("__STDC_UTF_32__", "1"),
    ("__STDC_EMBED_NOT_FOUND__", "0"),
    ("__STDC_EMBED_FOUND__", "1"),
    ("__STDC_EMBED_EMPTY__", "2"),
    ("__ASSEMBLER__", "1"),
];

// clang reaches the line after its definitions with a line marker only when that line is
// more than eight lines down, which is what the printer's fixed markers assume.
const _: () = assert!(CLANG_PREDEFINES_CHIRHO.len() >= 9);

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

/// One `-D` or `-U` word of the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroOptionChirho<'a> {
    /// `-D` and this text: `NAME` (the value 1), `NAME=VALUE`, or a function-like
    /// `NAME(a,b)=VALUE`. The text is cut at its first `=`, as clang cuts it.
    DefineChirho(&'a str),
    /// `-U` and this name.
    UndefineChirho(&'a str),
}

/// Bounds on one run, so that a small input cannot make the run, its memory or its output
/// grow without end. Reaching one ends the run with [`CppErrorKindChirho::LimitChirho`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitsChirho {
    /// Steps of work: one per token read or produced, one per token put into a macro
    /// expansion, and one per byte a builtin macro such as `__LINE__` writes.
    pub max_work_chirho: u64,
    /// Bytes of source text entered: the main file, the command line, and every included
    /// file each time it is read.
    ///
    /// A file is counted when the run enters it, and by then its reader holds the whole
    /// text. So this bounds what a run accepts, not what a reader takes from a disk: a
    /// reader of files that are not in memory already has to bound its own reading.
    pub max_file_bytes_chirho: u64,
    /// Bytes of output, every marker and the final line end included. A run whose whole
    /// output is longer ends with the limit error.
    pub max_output_bytes_chirho: u64,
}

impl LimitsChirho {
    /// Far above what a Haskell module needs (the largest of GHC's own library modules
    /// takes under a hundred thousand steps), and low enough to end a runaway expansion
    /// within seconds and a few gigabytes.
    pub const DEFAULT_CHIRHO: Self = Self {
        max_work_chirho: 1 << 26,
        max_file_bytes_chirho: 1 << 26,
        max_output_bytes_chirho: 1 << 26,
    };
}

impl Default for LimitsChirho {
    fn default() -> Self {
        Self::DEFAULT_CHIRHO
    }
}

/// What the command line of a preprocessor run supplies. clang's own definitions for this
/// dialect are always there and are not part of it.
#[derive(Clone, Copy)]
pub struct ConfigChirho<'a> {
    /// The `-D` and `-U` words in command-line order.
    pub macro_options_chirho: &'a [MacroOptionChirho<'a>],
    /// Files included before the first line and after the definitions, in order, as
    /// `-include FILE` does. They are looked up as `#include "FILE"` from the file
    /// [`PREDEFINES_NAME_CHIRHO`], and what they print is part of the output.
    pub forced_includes_chirho: &'a [&'a str],
    pub resolver_chirho: &'a dyn IncludeResolverChirho,
    pub limits_chirho: LimitsChirho,
}

/// What kind of failure an error is, for a caller that must tell a wrong source from a gap
/// of this crate and from a budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppErrorKindChirho {
    /// clang reports an error for this input too.
    SourceChirho,
    /// The input asks for something this crate does not do. clang may accept it.
    UnsupportedChirho,
    /// A limit of [`LimitsChirho`] or one of this crate's nesting bounds was reached.
    LimitChirho,
    /// This crate's own bookkeeping failed.
    InternalChirho,
}

/// Why a source could not be preprocessed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CppErrorChirho {
    pub file_chirho: String,
    /// The line in `file_chirho`, counted from 1 and following `#line`. Zero when the
    /// error is not about a line of a file.
    pub line_chirho: u32,
    pub kind_chirho: CppErrorKindChirho,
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

/// A command-line word this crate cannot write as one line of the text clang would read.
pub(crate) fn command_line_error_chirho(message_chirho: String) -> CppErrorChirho {
    CppErrorChirho {
        file_chirho: COMMAND_LINE_NAME_CHIRHO.to_owned(),
        line_chirho: 0,
        kind_chirho: CppErrorKindChirho::UnsupportedChirho,
        message_chirho,
    }
}

fn has_line_break_chirho(text_chirho: &str) -> bool {
    text_chirho.contains(['\n', '\r'])
}

/// The first text clang reads: one `#define` per macro of its own.
fn builtin_text_chirho() -> String {
    CLANG_PREDEFINES_CHIRHO
        .iter()
        .map(|(name_chirho, value_chirho)| format!("#define {name_chirho} {value_chirho}\n"))
        .collect()
}

/// The second text: one line per `-D` or `-U` word, written as clang's `DefineBuiltinMacro`
/// and `MacroBuilder::undefineMacro` write it. An error in a line is reported at that line
/// of the file [`COMMAND_LINE_NAME_CHIRHO`], as clang reports it.
fn command_line_text_chirho(
    options_chirho: &[MacroOptionChirho<'_>],
) -> Result<String, CppErrorChirho> {
    let mut text_chirho = String::new();
    for option_chirho in options_chirho {
        match option_chirho {
            MacroOptionChirho::DefineChirho(define_chirho) => {
                // clang cuts the value at a line break and warns. Nothing is cut here.
                if has_line_break_chirho(define_chirho) {
                    return Err(command_line_error_chirho(format!(
                        "the definition '{}' contains a line break",
                        define_chirho.escape_debug()
                    )));
                }
                text_chirho.push_str("#define ");
                match define_chirho.split_once('=') {
                    None => {
                        text_chirho.push_str(define_chirho);
                        text_chirho.push_str(" 1");
                    }
                    Some((name_chirho, body_chirho)) => {
                        text_chirho.push_str(name_chirho);
                        text_chirho.push(' ');
                        text_chirho.push_str(body_chirho);
                        // A body that ends in a backslash would splice the next line onto
                        // this one. clang adds a backslash and a line break, which splice
                        // to nothing and leave the body's own backslash a token.
                        let trimmed_chirho = body_chirho.trim_end_matches(|character_chirho| {
                            u8::try_from(character_chirho).is_ok_and(is_horizontal_chirho)
                        });
                        if trimmed_chirho.ends_with('\\') {
                            text_chirho.push_str("\\\n");
                        }
                    }
                }
            }
            MacroOptionChirho::UndefineChirho(name_chirho) => {
                if has_line_break_chirho(name_chirho) {
                    return Err(command_line_error_chirho(format!(
                        "the name '{}' to undefine contains a line break",
                        name_chirho.escape_debug()
                    )));
                }
                text_chirho.push_str("#undef ");
                text_chirho.push_str(name_chirho);
            }
        }
        text_chirho.push('\n');
    }
    Ok(text_chirho)
}

/// The third text: one `#include` per `-include` word, as clang's `AddImplicitInclude`
/// writes it. A name that would end the quoted name or the line early is refused.
fn forced_includes_text_chirho(names_chirho: &[&str]) -> Result<String, CppErrorChirho> {
    let mut text_chirho = String::new();
    for name_chirho in names_chirho {
        if name_chirho.contains(['"', '\\', '\n', '\r']) {
            return Err(command_line_error_chirho(format!(
                "the forced include name '{}' contains a quote, a backslash or a line break",
                name_chirho.escape_debug()
            )));
        }
        text_chirho.push_str("#include \"");
        text_chirho.push_str(name_chirho);
        text_chirho.push_str("\"\n");
    }
    Ok(text_chirho)
}

/// Preprocesses one source file as `clang -E -undef -traditional -x assembler-with-cpp`
/// does, and returns everything clang writes.
///
/// The output starts with the line marker `# 1 "main_name_chirho"` and the markers for
/// clang's own definitions and the command line's. Then comes what the forced includes
/// print, and after the marker `# 1 "main_name_chirho" 2` the text of the main file, with
/// directives obeyed, macros expanded and a line marker wherever the lines stop counting
/// up by themselves.
// workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho (the whole run)
pub fn preprocess_chirho(
    main_name_chirho: &str,
    main_text_chirho: &str,
    config_chirho: &ConfigChirho<'_>,
) -> Result<String, CppErrorChirho> {
    let limits_chirho = config_chirho.limits_chirho;
    let predefines_chirho = PredefinesChirho {
        builtin_chirho: builtin_text_chirho(),
        command_line_chirho: command_line_text_chirho(config_chirho.macro_options_chirho)?,
        forced_includes_chirho: forced_includes_text_chirho(config_chirho.forced_includes_chirho)?,
    };
    let entered_bytes_chirho = main_text_chirho.len()
        + predefines_chirho.builtin_chirho.len()
        + predefines_chirho.command_line_chirho.len()
        + predefines_chirho.forced_includes_chirho.len();
    let mut preprocessor_chirho = PreprocessorChirho::new_chirho(
        main_name_chirho,
        main_text_chirho,
        predefines_chirho,
        config_chirho.resolver_chirho,
        limits_chirho,
    );
    if let Err(fault_chirho) =
        preprocessor_chirho.charge_file_chirho(entered_bytes_chirho, PlaceChirho::default())
    {
        return Err(preprocessor_chirho.error_chirho(fault_chirho));
    }
    let mut printer_chirho =
        PrinterChirho::new_chirho(main_name_chirho, limits_chirho.max_output_bytes_chirho);
    // clang's own definitions and the command line's print nothing.
    let mut muted_chirho = true;
    loop {
        let token_chirho = match preprocessor_chirho.lex_chirho() {
            Ok(token_chirho) => token_chirho,
            Err(fault_chirho) => return Err(preprocessor_chirho.error_chirho(fault_chirho)),
        };
        // File changes that happened while this token was looked for come before it.
        for event_chirho in preprocessor_chirho.events_chirho.drain(..) {
            match event_chirho {
                EventChirho::PredefinesDoneChirho => {
                    printer_chirho.predefines_done_chirho(CLANG_PREDEFINES_CHIRHO.len() as u32);
                    muted_chirho = false;
                }
                EventChirho::FileChirho(change_chirho) => {
                    printer_chirho
                        .file_changed_chirho(change_chirho, &preprocessor_chirho.file_names_chirho);
                }
            }
        }
        // The printer holds its text to the bound whatever it is asked to write: the
        // markers above, the token below and the final line end. A run that asked for
        // more ends here.
        if printer_chirho.is_over_chirho() {
            return Err(preprocessor_chirho.output_limit_chirho());
        }
        if token_chirho.is_chirho(KindChirho::EofChirho) {
            return printer_chirho
                .finish_chirho()
                .ok_or_else(|| preprocessor_chirho.output_limit_chirho());
        }
        if !muted_chirho {
            printer_chirho.token_chirho(&preprocessor_chirho.buffers_chirho, &token_chirho);
        } else if !matches!(
            token_chirho.kind_chirho,
            KindChirho::WhitespaceChirho | KindChirho::CommentChirho | KindChirho::EodChirho
        ) {
            // Every line of those two texts is a directive, so nothing is left to print.
            return Err(preprocessor_chirho.error_chirho(
                PreprocessorChirho::internal_fault_chirho(
                    "text among the definitions read before the main file",
                ),
            ));
        }
        if printer_chirho.is_over_chirho() {
            return Err(preprocessor_chirho.output_limit_chirho());
        }
    }
}
