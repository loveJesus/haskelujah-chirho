// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What flags do to a compilation, for the flags known so far: `parseDynamicFlagsCmdLine`
//! and `parseDynamicFilePragma` of GHC's `compiler/GHC/Driver/Session.hs` over a small
//! part of its flag table, with `processArgs` of `GHC/Driver/CmdLine.hs` for how a word
//! finds its flag and its argument.
//!
//! The table holds the flags GHC's own libraries pass and their nearest relatives. Every
//! other word is refused: whether GHC knows it, and what it changes, is not known here.
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

use std::slice;

use crate::{
    FlagErrorChirho, FlagErrorKindChirho, HeaderOptionChirho, is_supported_extension_chirho,
};

/// Flags of the form `-f<name>` and `-fno-<name>` that change how code is optimised or
/// what an interface file holds, and nothing a later stage here reads.
const GENERAL_FLAGS_CHIRHO: &[&str] = &[
    // The header of the primitive wrappers GHC's build writes turns it off.
    "do-eta-reduction",
    "expose-all-unfoldings",
    "omit-interface-pragmas",
    "prof-late",
    "strictness",
    "unbox-strict-fields",
];

/// The prefixes GHC takes any warning name after. Without a name each is an error.
const WARNING_PREFIXES_CHIRHO: &[&str] = &[
    "Wno-error=",
    "Werror=",
    "Wwarn=",
    "Wno-",
    "fno-warn-",
    "fwarn-",
];

/// The Safe Haskell modes a `LANGUAGE` pragma can name.
const SAFE_MODES_CHIRHO: &[&str] = &["Safe", "Trustworthy", "Unsafe"];

/// Where a list of flags stands. GHC takes fewer flags in a source's header than on its
/// command line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OriginChirho {
    CommandLineChirho,
    HeaderChirho,
}

struct WordChirho<'a> {
    text_chirho: &'a str,
    span_chirho: Option<(usize, usize)>,
}

/// The part of GHC's `DynFlags` that the stages built so far read. `default()` is what
/// GHC starts from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionChirho {
    /// The CPP extension: the source goes through the C preprocessor.
    pub cpp_chirho: bool,
    /// `-fignore-asserts`, which `-O` turns on and `-O0` turns off again.
    pub ignore_asserts_chirho: bool,
    /// The words for the preprocessor, in the order given: `-optP` words as their
    /// argument, `-D` and `-U` words whole.
    pub preprocessor_words_chirho: Vec<String>,
    /// The `-I` directories, in the order given.
    pub include_directories_chirho: Vec<String>,
    /// Every name given after `-X` or in a `LANGUAGE` pragma, in the order given. What
    /// they turn on together is worked out by the stage that needs it.
    pub extension_words_chirho: Vec<String>,
    /// `Safe`, `Trustworthy` or `Unsafe`, once one of them is named.
    pub safe_haskell_chirho: Option<String>,
    /// `-this-unit-id`: the name of the package being compiled.
    pub this_unit_id_chirho: Option<String>,
}

impl SessionChirho {
    /// Applies the words of a GHC command line that are flags, in order.
    pub fn apply_command_line_chirho(
        &mut self,
        words_chirho: &[&str],
    ) -> Result<(), FlagErrorChirho> {
        let words_chirho: Vec<WordChirho<'_>> = words_chirho
            .iter()
            .map(|text_chirho| WordChirho {
                text_chirho,
                span_chirho: None,
            })
            .collect();
        self.apply_chirho(&words_chirho, OriginChirho::CommandLineChirho)
    }

    /// Applies the option words of a source's header, in order.
    pub fn apply_header_chirho(
        &mut self,
        options_chirho: &[HeaderOptionChirho],
    ) -> Result<(), FlagErrorChirho> {
        let words_chirho: Vec<WordChirho<'_>> = options_chirho
            .iter()
            .map(|option_chirho| WordChirho {
                text_chirho: &option_chirho.text_chirho,
                span_chirho: Some((option_chirho.start_chirho, option_chirho.end_chirho)),
            })
            .collect();
        self.apply_chirho(&words_chirho, OriginChirho::HeaderChirho)
    }

    // workflow: next-pipeline-chirho/sources-chirho/file-header-chirho (applying flags)
    fn apply_chirho(
        &mut self,
        words_chirho: &[WordChirho<'_>],
        origin_chirho: OriginChirho,
    ) -> Result<(), FlagErrorChirho> {
        let mut rest_chirho = words_chirho.iter();
        while let Some(word_chirho) = rest_chirho.next() {
            let fault_chirho = |kind_chirho, message_chirho: String| FlagErrorChirho {
                span_chirho: word_chirho.span_chirho,
                kind_chirho,
                message_chirho,
            };
            let unknown_chirho = || {
                fault_chirho(
                    FlagErrorKindChirho::SourceChirho,
                    format!("unknown flag: {}", word_chirho.text_chirho),
                )
            };
            let missing_chirho = || {
                fault_chirho(
                    FlagErrorKindChirho::SourceChirho,
                    format!("missing argument for flag: {}", word_chirho.text_chirho),
                )
            };
            let unsupported_chirho = || {
                fault_chirho(
                    FlagErrorKindChirho::UnsupportedChirho,
                    format!(
                        "{} is not an option this compiler reads yet",
                        word_chirho.text_chirho
                    ),
                )
            };
            // A word that is no flag is a file name on a command line and an error in a
            // header, unless it names a file of more words (`@file`). None is taken here.
            let Some(flag_chirho) = word_chirho.text_chirho.strip_prefix('-') else {
                let response_file_chirho = word_chirho.text_chirho.starts_with('@');
                return Err(match origin_chirho {
                    OriginChirho::HeaderChirho if !response_file_chirho => unknown_chirho(),
                    _ => unsupported_chirho(),
                });
            };
            if flag_chirho == "cpp" {
                self.cpp_chirho = true;
            } else if let Some(name_chirho) = flag_chirho.strip_prefix('X') {
                if !is_supported_extension_chirho(name_chirho) {
                    return Err(unknown_chirho());
                }
                self.extension_chirho(name_chirho)
                    .map_err(|message_chirho| {
                        fault_chirho(FlagErrorKindChirho::SourceChirho, message_chirho)
                    })?;
            } else if let Some(level_chirho) = flag_chirho.strip_prefix('O') {
                // A missing level is 1, and every level above 2 is 2. `[1,2]` is where
                // GHC's `optLevelFlags` has `Opt_IgnoreAsserts`. GHC reads the level as
                // a machine integer: a number too long for one, and every other spelling
                // its reader knows, is not taken here.
                let digits_chirho = level_chirho.strip_prefix('=').unwrap_or(level_chirho);
                let plain_chirho = !digits_chirho.is_empty()
                    && digits_chirho
                        .bytes()
                        .all(|byte_chirho| byte_chirho.is_ascii_digit());
                self.ignore_asserts_chirho = match (level_chirho, digits_chirho.parse::<u32>()) {
                    ("", _) => true,
                    ("not", _) => false,
                    (_, Ok(number_chirho)) if plain_chirho => number_chirho > 0,
                    _ => return Err(unsupported_chirho()),
                };
            } else if flag_chirho == "fignore-asserts" || flag_chirho == "fno-ignore-asserts" {
                self.ignore_asserts_chirho = flag_chirho == "fignore-asserts";
            } else if let Some(attached_chirho) = flag_chirho.strip_prefix("optP") {
                let given_chirho = argument_chirho(attached_chirho, &mut rest_chirho)
                    .ok_or_else(missing_chirho)?;
                self.preprocessor_words_chirho.push(given_chirho);
            } else if let Some(attached_chirho) = flag_chirho
                .strip_prefix("optcxx")
                .or_else(|| flag_chirho.strip_prefix("optc"))
            {
                // A word for the C or the C++ compiler, which nothing here runs. `hsc2hs`
                // writes `-optc-D<name>` into the headers of its output. GHC takes the
                // longest flag a word starts with, so `-optcxx` alone is that flag
                // waiting for its argument and not `-optc` with the argument `xx`.
                argument_chirho(attached_chirho, &mut rest_chirho).ok_or_else(missing_chirho)?;
            } else if flag_chirho.starts_with('D') || flag_chirho.starts_with('U') {
                self.preprocessor_words_chirho
                    .push(word_chirho.text_chirho.to_owned());
            } else if let Some(attached_chirho) = flag_chirho.strip_prefix('I') {
                let directory_chirho = attached_chirho.strip_prefix('=').unwrap_or(attached_chirho);
                if directory_chirho.is_empty() {
                    return Err(missing_chirho());
                }
                self.include_directories_chirho
                    .push(directory_chirho.to_owned());
            } else if flag_chirho == "Werror"
                || (flag_chirho.starts_with("Werror=") && flag_chirho != "Werror=")
            {
                // Warnings as errors: this compiler does not give GHC's warnings.
                return Err(unsupported_chirho());
            } else if WARNING_PREFIXES_CHIRHO.contains(&flag_chirho) {
                return Err(missing_chirho());
            } else if let Some(attached_chirho) = flag_chirho
                .strip_prefix("#include")
                .or_else(|| flag_chirho.strip_prefix("haddock-opts"))
            {
                // The text of an `INCLUDE` pragma, which GHC no longer uses, and the
                // options for the documentation tool.
                argument_chirho(attached_chirho, &mut rest_chirho).ok_or_else(missing_chirho)?;
            } else if let Some(attached_chirho) = flag_chirho.strip_prefix("this-unit-id") {
                // One of the package flags, which a header cannot hold.
                if origin_chirho == OriginChirho::HeaderChirho {
                    return Err(unknown_chirho());
                }
                let unit_chirho = argument_chirho(attached_chirho, &mut rest_chirho)
                    .ok_or_else(missing_chirho)?;
                self.this_unit_id_chirho = Some(unit_chirho);
            } else {
                // What is left has no effect on anything read here, or is not known.
                // GHC takes any name after its warning prefixes: one it does not know is
                // itself only a warning.
                let warning_chirho = flag_chirho == "w"
                    || flag_chirho.starts_with('W')
                    || flag_chirho.starts_with("fwarn-")
                    || flag_chirho.starts_with("fno-warn-");
                let general_chirho = flag_chirho
                    .strip_prefix("fno-")
                    .or_else(|| flag_chirho.strip_prefix('f'))
                    .is_some_and(|name_chirho| GENERAL_FLAGS_CHIRHO.contains(&name_chirho));
                if !warning_chirho && !general_chirho {
                    return Err(unsupported_chirho());
                }
            }
        }
        Ok(())
    }

    /// `-X` and a name GHC supports. Gives the text of GHC's error for two Safe Haskell
    /// modes that differ.
    fn extension_chirho(&mut self, name_chirho: &str) -> Result<(), String> {
        match name_chirho {
            "CPP" => self.cpp_chirho = true,
            "NoCPP" => self.cpp_chirho = false,
            _ if SAFE_MODES_CHIRHO.contains(&name_chirho) => {
                if let Some(mode_chirho) = &self.safe_haskell_chirho
                    && mode_chirho != name_chirho
                {
                    return Err(format!(
                        "incompatible Safe Haskell flags: {mode_chirho} and {name_chirho}"
                    ));
                }
                self.safe_haskell_chirho = Some(name_chirho.to_owned());
            }
            _ => {}
        }
        self.extension_words_chirho.push(name_chirho.to_owned());
        Ok(())
    }
}

/// The argument of a flag that takes one: the rest of its own word, after an `=` if one
/// is there, or else the next word.
fn argument_chirho(
    attached_chirho: &str,
    rest_chirho: &mut slice::Iter<'_, WordChirho<'_>>,
) -> Option<String> {
    let attached_chirho = attached_chirho.strip_prefix('=').unwrap_or(attached_chirho);
    if attached_chirho.is_empty() {
        return rest_chirho
            .next()
            .map(|word_chirho| word_chirho.text_chirho.to_owned());
    }
    Some(attached_chirho.to_owned())
}
