// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! hsc2hs in typing mode: the Haskell that the hsc2hs of GHC 9.14.1 writes for a `.hsc`
//! file, with every value that hsc2hs computes in C replaced by a placeholder of the
//! form hsc2hs prints it in.
//!
//! hsc2hs reads the file into Haskell text and special forms, writes a C program that
//! prints the text with each special's value, then compiles and runs it. Typing mode
//! does all of that but the C compiler: the file is read as hsc2hs reads it, the
//! program's preprocessor directives are run as its C compiler would run them, with the
//! headers it would include ([`premise_chirho`] says which ones stand in for others), and
//! the pieces they choose are written as the program would print them. The values of
//! `#const`, `#size`, `#alignment`, `#offset`, `#peek`, `#poke`, `#ptr` and `#enum` come
//! out as placeholders: enough to parse, rename and type the module, never anything to
//! run. A module read this way carries an [`HscReadingChirho`], and no declaration of it
//! may be credited beyond typed. A printed `#type` is not read yet.
//!
//! The flags are those Hadrian gives hsc2hs for a native build: `--cross-safe`, the
//! package's `cpp-options`, the include directories, and the target's `_HOST_ARCH`,
//! `_HOST_OS` and `__GLASGOW_HASKELL__`. hsc2hs's template and Cabal's `cabal_macros.h`
//! are not read; no condition may test a name only they define.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

pub(crate) mod c_text_chirho;
pub(crate) mod premise_chirho;
mod select_chirho;
mod token_chirho;
mod write_chirho;

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;

use haskelujah_cpp_chirho::{FileReaderChirho, GhcPlatformChirho, LimitsChirho};

use crate::package_chirho::BootLibraryChirho;
use c_text_chirho::{identifiers_chirho, without_comments_chirho};
use premise_chirho::{HscPremisesChirho, configured_names_chirho, is_platform_family_chirho};
use token_chirho::{PositionChirho, ReadFaultChirho, TokenChirho};

/// `ProjectVersionInt` of GHC 9.14.1, which Hadrian gives hsc2hs as
/// `__GLASGOW_HASKELL__`.
pub(crate) const GLASGOW_HASKELL_CHIRHO: &str = "914";

/// The keys `hsc2hs --cross-safe` accepts. Hadrian passes that flag for every target that
/// is not Windows when it does not cross-compile, and hsc2hs stops at any other key
/// before it writes the C program, wherever the key stands.
const CROSS_SAFE_KEYS_CHIRHO: [&str; 20] = [
    "const",
    "offset",
    "size",
    "alignment",
    "peek",
    "poke",
    "ptr",
    "type",
    "enum",
    "error",
    "warning",
    "include",
    "define",
    "undef",
    "if",
    "ifdef",
    "ifndef",
    "elif",
    "else",
    "endif",
];

/// The highest line a `#line` directive can name.
const MAX_LINE_CHIRHO: i64 = 2_147_483_647;

/// What kind of failure an error is, for a caller that must tell a wrong file from a gap
/// of this reader and from a budget without reading the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HscErrorKindChirho {
    /// hsc2hs rejects the file too.
    SourceChirho,
    /// The file asks for something typing mode does not read yet. hsc2hs may accept it.
    UnsupportedChirho,
    /// A bound of this reader or of the preprocessor run was reached.
    LimitChirho,
    /// This crate's own bookkeeping failed.
    InternalChirho,
}

/// Why a `.hsc` file could not be read in typing mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HscErrorChirho {
    pub kind_chirho: HscErrorKindChirho,
    /// The file the line is in: the `.hsc` file under the name it was given, or under the
    /// last name a `LINE` pragma in it gave, or a header. Empty when the error is not
    /// about a place in a file.
    pub file_chirho: String,
    /// The line, counted from 1 as hsc2hs counts it. A `LINE` pragma in the file can make
    /// it any number. Zero when the error is not about a line.
    pub line_chirho: i64,
    pub message_chirho: String,
}

impl fmt::Display for HscErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter_chirho,
            "{}:{}: {}",
            self.file_chirho, self.line_chirho, self.message_chirho
        )
    }
}

impl std::error::Error for HscErrorChirho {}

/// How a module's Haskell was written from its `.hsc` file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HscModeChirho {
    /// Every value hsc2hs computes in C is a placeholder. The module can be parsed,
    /// renamed and typed, and no declaration of it may be credited beyond typed.
    TypingChirho,
}

/// What hsc2hs would have computed where a placeholder stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceholderKindChirho {
    /// `#const`: an integer.
    ConstChirho,
    /// `#size`: the size of a type, in parentheses.
    SizeChirho,
    /// `#alignment`: the alignment of a type.
    AlignmentChirho,
    /// `#offset`: the offset of a field, in parentheses.
    OffsetChirho,
    /// `#peek`: a function that reads a field at its offset.
    PeekChirho,
    /// `#poke`: a function that writes a field at its offset.
    PokeChirho,
    /// `#ptr`: a function that moves a pointer to a field.
    PtrChirho,
    /// The value of one entry of `#enum`.
    EnumChirho,
}

impl PlaceholderKindChirho {
    /// What typing mode writes: the form hsc2hs's template prints, with the number 0.
    pub const fn text_chirho(self) -> &'static str {
        match self {
            Self::ConstChirho | Self::AlignmentChirho | Self::EnumChirho => "0",
            Self::SizeChirho | Self::OffsetChirho => "(0)",
            Self::PeekChirho => "(\\hsc_ptr -> peekByteOff hsc_ptr 0)",
            Self::PokeChirho => "(\\hsc_ptr -> pokeByteOff hsc_ptr 0)",
            Self::PtrChirho => "(\\hsc_ptr -> hsc_ptr `plusPtr` 0)",
        }
    }

    /// The key of the special form.
    pub const fn key_chirho(self) -> &'static str {
        match self {
            Self::ConstChirho => "const",
            Self::SizeChirho => "size",
            Self::AlignmentChirho => "alignment",
            Self::OffsetChirho => "offset",
            Self::PeekChirho => "peek",
            Self::PokeChirho => "poke",
            Self::PtrChirho => "ptr",
            Self::EnumChirho => "enum",
        }
    }

    fn of_key_chirho(key_chirho: &str) -> Option<Self> {
        [
            Self::ConstChirho,
            Self::SizeChirho,
            Self::AlignmentChirho,
            Self::OffsetChirho,
            Self::PeekChirho,
            Self::PokeChirho,
            Self::PtrChirho,
        ]
        .into_iter()
        .find(|kind_chirho| kind_chirho.key_chirho() == key_chirho)
    }
}

/// One placeholder of the output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceholderChirho {
    pub kind_chirho: PlaceholderKindChirho,
    /// Its bytes in [`HscOutputChirho::text_chirho`]: the typing-mode output as hsc2hs
    /// would have written it, before its header is read and before the preprocessor runs
    /// on it. They hold [`PlaceholderKindChirho::text_chirho`].
    pub range_chirho: Range<usize>,
    /// The line of its special form, as hsc2hs counts lines.
    pub line_chirho: i64,
}

/// What reading a `.hsc` file gave besides the Haskell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HscReadingChirho {
    pub mode_chirho: HscModeChirho,
    /// Every placeholder, in the order of the output.
    pub placeholders_chirho: Vec<PlaceholderChirho>,
}

/// The Haskell typing mode wrote for a `.hsc` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HscOutputChirho {
    pub text_chirho: String,
    pub reading_chirho: HscReadingChirho,
}

/// What a typing-mode run needs besides the file.
#[derive(Clone, Copy)]
pub(crate) struct HscSetupChirho<'a> {
    /// The platform the code is built for, whose `_HOST_ARCH` and `_HOST_OS` are defined.
    pub(crate) target_chirho: GhcPlatformChirho,
    /// The package's `cpp-options`, which Hadrian passes to hsc2hs's C compiler. `-D`
    /// and `-U` are understood, with the argument joined or as the next word.
    pub(crate) cpp_options_chirho: &'a [&'a str],
    /// The `-I` directories of the C compiler.
    pub(crate) include_directories_chirho: &'a [&'a str],
    /// The directory under which the target's generated configure headers are embedded.
    pub(crate) generated_root_chirho: &'a str,
    pub(crate) premises_chirho: &'a HscPremisesChirho,
    pub(crate) reader_chirho: &'a dyn FileReaderChirho,
    /// The bounds of the preprocessor run. The output is held to its output bound too.
    pub(crate) limits_chirho: LimitsChirho,
}

/// One `-D` or `-U` word of the C compiler's command line.
enum MacroWordChirho {
    /// `NAME`, `NAME=VALUE` or `NAME(PARAMETERS)=VALUE`.
    DefineChirho(String),
    UndefineChirho(String),
}

impl MacroWordChirho {
    /// The name the word defines or undefines.
    fn name_chirho(&self) -> &str {
        match self {
            Self::DefineChirho(text_chirho) => {
                text_chirho.split(['=', '(']).next().unwrap_or(text_chirho)
            }
            Self::UndefineChirho(name_chirho) => name_chirho,
        }
    }
}

/// What a special form is to the C program.
enum FormChirho {
    /// Not a special.
    TextChirho,
    /// `#include`, `#define` or `#undef`: a directive at file scope only. The code is the
    /// argument without its comments.
    FileScopeChirho { code_chirho: String },
    /// A conditional, `#error` or `#warning`: a directive in each part of the program.
    ConditionalChirho { code_chirho: String },
    /// A value, which the body prints.
    ValueChirho(PlaceholderKindChirho),
    /// `#enum`, which the body prints.
    EnumChirho,
    /// `#type`, which the body prints. hsc2hs's C program works the type out, and typing
    /// mode refuses the file only when the special is printed.
    TypeChirho,
}

/// An error at the position of a token.
fn error_at_chirho(
    token_chirho: &TokenChirho,
    kind_chirho: HscErrorKindChirho,
    message_chirho: &str,
) -> HscErrorChirho {
    let (TokenChirho::TextChirho {
        position_chirho, ..
    }
    | TokenChirho::SpecialChirho {
        position_chirho, ..
    }) = token_chirho;
    error_at_position_chirho(position_chirho, kind_chirho, message_chirho.to_owned())
}

/// A text of the file, one character per byte, as the UTF-8 text it is when it is one.
fn bytes_as_text_chirho(text_chirho: &str) -> String {
    let bytes_chirho: Vec<u8> = text_chirho
        .chars()
        .map(|character_chirho| u8::try_from(character_chirho).unwrap_or(b'?'))
        .collect();
    String::from_utf8_lossy(&bytes_chirho).into_owned()
}

fn error_at_position_chirho(
    position_chirho: &PositionChirho,
    kind_chirho: HscErrorKindChirho,
    message_chirho: String,
) -> HscErrorChirho {
    HscErrorChirho {
        kind_chirho,
        file_chirho: bytes_as_text_chirho(&position_chirho.name_chirho),
        line_chirho: position_chirho.line_chirho,
        message_chirho,
    }
}

fn read_fault_chirho(fault_chirho: ReadFaultChirho) -> HscErrorChirho {
    let kind_chirho = if fault_chirho.beyond_reader_chirho {
        HscErrorKindChirho::LimitChirho
    } else {
        HscErrorKindChirho::SourceChirho
    };
    let message_chirho = format!(
        "{} (column {})",
        fault_chirho.message_chirho, fault_chirho.position_chirho.column_chirho
    );
    error_at_position_chirho(&fault_chirho.position_chirho, kind_chirho, message_chirho)
}

/// The command line of the C compiler as Hadrian builds it: the package's `cpp-options`,
/// then the target's macros.
fn macro_words_chirho(
    setup_chirho: &HscSetupChirho<'_>,
) -> Result<Vec<MacroWordChirho>, HscErrorChirho> {
    let mut words_chirho = Vec::new();
    let mut options_chirho = setup_chirho.cpp_options_chirho.iter();
    while let Some(option_chirho) = options_chirho.next() {
        let (define_chirho, joined_chirho) =
            if let Some(rest_chirho) = option_chirho.strip_prefix("-D") {
                (true, rest_chirho)
            } else if let Some(rest_chirho) = option_chirho.strip_prefix("-U") {
                (false, rest_chirho)
            } else {
                return Err(HscErrorChirho {
                    kind_chirho: HscErrorKindChirho::UnsupportedChirho,
                    file_chirho: String::new(),
                    line_chirho: 0,
                    message_chirho: format!(
                        "the cpp-option {option_chirho} is not passed to hsc2hs here yet"
                    ),
                });
            };
        let text_chirho = if joined_chirho.is_empty() {
            options_chirho.next().copied().unwrap_or_default()
        } else {
            joined_chirho
        };
        words_chirho.push(if define_chirho {
            MacroWordChirho::DefineChirho(text_chirho.to_owned())
        } else {
            MacroWordChirho::UndefineChirho(text_chirho.to_owned())
        });
    }
    let target_chirho = setup_chirho.target_chirho;
    words_chirho.push(MacroWordChirho::DefineChirho(format!(
        "{}_HOST_ARCH=1",
        target_chirho.arch_chirho
    )));
    words_chirho.push(MacroWordChirho::DefineChirho(format!(
        "{}_HOST_OS=1",
        target_chirho.os_chirho
    )));
    words_chirho.push(MacroWordChirho::DefineChirho(format!(
        "__GLASGOW_HASKELL__={GLASGOW_HASKELL_CHIRHO}"
    )));
    Ok(words_chirho)
}

/// What each token is to the C program, refusing what typing mode does not read.
fn forms_chirho(tokens_chirho: &[TokenChirho]) -> Result<Vec<FormChirho>, HscErrorChirho> {
    let mut forms_chirho = Vec::with_capacity(tokens_chirho.len());
    for token_chirho in tokens_chirho {
        let TokenChirho::SpecialChirho {
            position_chirho,
            key_chirho,
            argument_chirho,
        } = token_chirho
        else {
            forms_chirho.push(FormChirho::TextChirho);
            continue;
        };
        let unsupported_chirho = |message_chirho: &str| {
            Err(error_at_chirho(
                token_chirho,
                HscErrorKindChirho::UnsupportedChirho,
                message_chirho,
            ))
        };
        if !(1..=MAX_LINE_CHIRHO).contains(&position_chirho.line_chirho) {
            return unsupported_chirho(
                "a special form on a line a #line directive cannot name is not read yet",
            );
        }
        if key_chirho == "type" {
            forms_chirho.push(FormChirho::TypeChirho);
            continue;
        }
        if let Some(kind_chirho) = PlaceholderKindChirho::of_key_chirho(key_chirho) {
            forms_chirho.push(FormChirho::ValueChirho(kind_chirho));
            continue;
        }
        if key_chirho == "enum" {
            forms_chirho.push(FormChirho::EnumChirho);
            continue;
        }
        // A directive: its text goes into the C program as it is, without comments.
        let code_chirho = without_comments_chirho(argument_chirho);
        if !code_chirho.is_ascii() || code_chirho.contains('\n') || code_chirho.ends_with('\\') {
            return unsupported_chirho(
                "a directive with a character beyond ASCII or a line break in it is not read yet",
            );
        }
        if key_chirho == "define" && code_chirho.contains('#') {
            // C stringizes and pastes in a definition, which the preprocessor here, made
            // for Haskell sources, does not.
            return unsupported_chirho("a #define that stringizes or pastes is not read yet");
        }
        forms_chirho.push(
            if matches!(key_chirho.as_str(), "include" | "define" | "undef") {
                FormChirho::FileScopeChirho { code_chirho }
            } else {
                FormChirho::ConditionalChirho { code_chirho }
            },
        );
    }
    Ok(forms_chirho)
}

/// Refuses a condition that tests a name whose state on the target is not known here.
fn check_conditions_chirho(
    tokens_chirho: &[TokenChirho],
    forms_chirho: &[FormChirho],
    words_chirho: &[MacroWordChirho],
    setup_chirho: &HscSetupChirho<'_>,
) -> Result<(), HscErrorChirho> {
    let mut known_chirho: BTreeSet<String> =
        configured_names_chirho(setup_chirho.generated_root_chirho);
    known_chirho.extend(
        setup_chirho
            .premises_chirho
            .fact_names_chirho
            .iter()
            .map(|name_chirho| (*name_chirho).to_owned()),
    );
    known_chirho.extend(
        words_chirho
            .iter()
            .map(|word_chirho| word_chirho.name_chirho().to_owned()),
    );
    for (token_chirho, form_chirho) in tokens_chirho.iter().zip(forms_chirho) {
        let (
            TokenChirho::SpecialChirho { key_chirho, .. },
            FormChirho::ConditionalChirho { code_chirho },
        ) = (token_chirho, form_chirho)
        else {
            continue;
        };
        if !matches!(key_chirho.as_str(), "if" | "elif" | "ifdef" | "ifndef") {
            continue;
        }
        if let Some(unknown_chirho) =
            identifiers_chirho(code_chirho)
                .into_iter()
                .find(|name_chirho| {
                    name_chirho != "defined"
                        && !known_chirho.contains(name_chirho)
                        && !is_platform_family_chirho(name_chirho)
                })
        {
            return Err(error_at_chirho(
                token_chirho,
                HscErrorKindChirho::UnsupportedChirho,
                &format!(
                    "the condition tests {unknown_chirho}, which nothing read in typing mode settles"
                ),
            ));
        }
    }
    Ok(())
}

/// Reads one `.hsc` file in typing mode. `name_chirho` is the name hsc2hs is given the
/// file by, which its `LINE` pragmas show.
// workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho (reading a .hsc file)
pub(crate) fn typing_chirho(
    name_chirho: &str,
    text_chirho: &str,
    setup_chirho: &HscSetupChirho<'_>,
) -> Result<HscOutputChirho, HscErrorChirho> {
    if !name_chirho.is_ascii() {
        return Err(HscErrorChirho {
            kind_chirho: HscErrorKindChirho::UnsupportedChirho,
            file_chirho: name_chirho.to_owned(),
            line_chirho: 0,
            message_chirho: "a file name beyond ASCII is not read yet".to_owned(),
        });
    }
    let tokens_chirho =
        token_chirho::tokens_chirho(name_chirho, text_chirho).map_err(read_fault_chirho)?;
    for token_chirho in &tokens_chirho {
        if let TokenChirho::SpecialChirho { key_chirho, .. } = token_chirho
            && !CROSS_SAFE_KEYS_CHIRHO.contains(&key_chirho.as_str())
        {
            return Err(error_at_chirho(
                token_chirho,
                HscErrorKindChirho::SourceChirho,
                &format!(
                    "directive \"{}\" is not safe for cross-compilation",
                    bytes_as_text_chirho(key_chirho)
                ),
            ));
        }
    }
    let forms_chirho = forms_chirho(&tokens_chirho)?;
    let words_chirho = macro_words_chirho(setup_chirho)?;
    check_conditions_chirho(&tokens_chirho, &forms_chirho, &words_chirho, setup_chirho)?;
    let selection_chirho = select_chirho::selection_chirho(
        &tokens_chirho,
        &forms_chirho,
        &words_chirho,
        setup_chirho,
    )?;
    let (bytes_chirho, placeholders_chirho) = write_chirho::output_chirho(
        name_chirho,
        &tokens_chirho,
        &forms_chirho,
        &selection_chirho,
        setup_chirho.limits_chirho.max_output_bytes_chirho,
    )?;
    let text_chirho = String::from_utf8(bytes_chirho).map_err(|_| HscErrorChirho {
        kind_chirho: HscErrorKindChirho::InternalChirho,
        file_chirho: name_chirho.to_owned(),
        line_chirho: 0,
        message_chirho: "the output is not UTF-8".to_owned(),
    })?;
    Ok(HscOutputChirho {
        text_chirho,
        reading_chirho: HscReadingChirho {
            mode_chirho: HscModeChirho::TypingChirho,
            placeholders_chirho,
        },
    })
}

impl BootLibraryChirho {
    /// Reads a `.hsc` source of this package in typing mode, with every header read from
    /// the embedded files or the target's premises. `name_chirho` is the source's path in
    /// the package, as in [`crate::ModuleSourceChirho::path_chirho`].
    ///
    /// This is hsc2hs and nothing after it. [`Self::ready_chirho`] reads the Haskell it
    /// writes as it reads any source, and is the entry for a module's source.
    pub fn hsc_typing_chirho(
        &self,
        name_chirho: &str,
        text_chirho: &str,
    ) -> Result<HscOutputChirho, HscErrorChirho> {
        self.hsc_typing_with_chirho(name_chirho, text_chirho, &self.reader_chirho())
    }

    /// [`Self::hsc_typing_chirho`] with the files read through `reader_chirho`.
    pub fn hsc_typing_with_chirho(
        &self,
        name_chirho: &str,
        text_chirho: &str,
        reader_chirho: &dyn FileReaderChirho,
    ) -> Result<HscOutputChirho, HscErrorChirho> {
        let premises_chirho = HscPremisesChirho::for_target_chirho(self.target_chirho.name_chirho)
            .ok_or_else(|| HscErrorChirho {
                kind_chirho: HscErrorKindChirho::UnsupportedChirho,
                file_chirho: name_chirho.to_owned(),
                line_chirho: 0,
                message_chirho: format!(
                    "typing mode has no header premises for {} yet",
                    self.target_chirho.name_chirho
                ),
            })?;
        let options_chirho: Vec<&str> = self
            .library_chirho
            .cpp_options_chirho
            .iter()
            .map(String::as_str)
            .collect();
        let include_directories_chirho: Vec<&str> = self
            .include_directories_chirho
            .iter()
            .map(String::as_str)
            .collect();
        typing_chirho(
            name_chirho,
            text_chirho,
            &HscSetupChirho {
                target_chirho: self.target_chirho.platform_chirho,
                cpp_options_chirho: &options_chirho,
                include_directories_chirho: &include_directories_chirho,
                generated_root_chirho: self.target_chirho.generated_root_chirho,
                premises_chirho,
                reader_chirho,
                limits_chirho: self.limits_chirho,
            },
        )
    }
}
