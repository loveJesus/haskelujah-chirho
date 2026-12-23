// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! `getOptions` of GHC's `compiler/GHC/Parser/Header.hs`, with the part of the lexer
//! (`compiler/GHC/Parser/Lexer.x`) it runs on: the rules of the states `bol` and
//! `option_prags`, the line and column pragmas, and the rules that hold in every state.
//!
//! The header ends, without a word, at the first token that is neither a comment nor a
//! header pragma, and at the first thing the lexer cannot read: an error there belongs to
//! the parser, which meets it again. Only a `LANGUAGE` or `OPTIONS_GHC` pragma that
//! cannot be read is an error here, as in GHC.
//!
//! GHC sorts characters outside ASCII by their Unicode category. This file knows only
//! which of them are spaces, so in the few places where another category decides, such a
//! character ends the reading with an error.
//!
//! GHC drops one byte order mark at the very start of a file before anything reads it,
//! and so does the reading here ([`byte_order_mark_length_chirho`]).
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

use crate::line_marker_chirho::{
    self, LineStartChirho, MarkerChirho, MarkerFaultChirho, UnreadChirho, is_space_chirho,
    is_unsorted_chirho,
};
use crate::pragma_word_chirho::{
    self, DECLARATION_PRAGMAS_CHIRHO, TWO_WORD_PRAGMAS_CHIRHO, is_pragma_name_byte_chirho,
};
use crate::{FlagErrorChirho, FlagErrorKindChirho, is_supported_extension_chirho};

/// One option word of a header and the text it was read from, as byte offsets in the
/// source: the word itself in an `OPTIONS_GHC` pragma, the name in a `LANGUAGE` pragma,
/// the pragma's text for the two words of an `INCLUDE` or `OPTIONS_HADDOCK` pragma.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderOptionChirho {
    pub text_chirho: String,
    pub start_chirho: usize,
    pub end_chirho: usize,
}

/// How many bytes at the start of a source GHC drops before its header reader and its
/// parser see the text: the length of one byte order mark, or zero. Only a mark at the
/// very start of a file is one (`skipBOM` in GHC's `compiler/GHC/Data/StringBuffer.hs`);
/// anywhere else the same character is text. The first character behind the mark is in
/// line one, column one.
pub fn byte_order_mark_length_chirho(text_chirho: &str) -> usize {
    const MARK_CHIRHO: char = '\u{feff}';
    if text_chirho.starts_with(MARK_CHIRHO) {
        MARK_CHIRHO.len_utf8()
    } else {
        0
    }
}

/// The lexer's `$ascsymbol`.
const SYMBOLS_CHIRHO: &str = "!#$%&*+./<=>?@\\^|-~:";

fn error_chirho(
    kind_chirho: FlagErrorKindChirho,
    start_chirho: usize,
    end_chirho: usize,
    message_chirho: &str,
) -> FlagErrorChirho {
    FlagErrorChirho {
        span_chirho: Some((start_chirho, end_chirho)),
        kind_chirho,
        message_chirho: message_chirho.to_owned(),
    }
}

impl From<UnreadChirho> for FlagErrorChirho {
    fn from(unread_chirho: UnreadChirho) -> Self {
        error_chirho(
            FlagErrorKindChirho::UnsupportedChirho,
            unread_chirho.start_chirho,
            unread_chirho.end_chirho,
            unread_chirho.reason_chirho,
        )
    }
}

/// The three pragmas whose text the lexer hands over as it stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StringPragmaChirho {
    OptionsChirho,
    IncludeChirho,
    DocOptionsChirho,
}

/// The tokens `getOptions` tells apart.
enum TokenChirho {
    StringPragmaChirho(StringPragmaChirho),
    LanguageChirho,
    ConidChirho,
    CommaChirho,
    CloseChirho,
    /// Any other token, something the lexer cannot read, or the end of the text.
    OtherChirho,
}

struct LexedChirho {
    token_chirho: TokenChirho,
    start_chirho: usize,
    end_chirho: usize,
}

/// What the rules for text between tokens did at a place.
enum SkipChirho {
    SkippedChirho,
    NothingChirho,
    /// The lexer cannot read what is there.
    FailedChirho,
}

enum PragmaChirho {
    TokenChirho(LexedChirho),
    SkippedChirho,
    FailedChirho,
}

struct ScannerChirho<'a> {
    text_chirho: &'a str,
    /// Where the reading starts: behind a byte order mark, or at the start of the text.
    /// GHC's buffer starts there, so for its lexer no character stands before this place.
    start_chirho: usize,
    at_chirho: usize,
    /// The lexer's `bol` state: it holds at the start of the text and after each line end
    /// between tokens, until something other than blank text is met.
    at_bol_chirho: bool,
}

impl<'a> ScannerChirho<'a> {
    fn rest_chirho(&self) -> &'a str {
        &self.text_chirho[self.at_chirho..]
    }

    /// Alex's `^`: the character before this one is a line end, or there is none.
    fn at_line_start_chirho(&self) -> bool {
        self.at_chirho == self.start_chirho
            || self.text_chirho.as_bytes()[self.at_chirho - 1] == b'\n'
    }

    fn line_rest_chirho(&self) -> &'a str {
        let rest_chirho = self.rest_chirho();
        &rest_chirho[..rest_chirho.find('\n').unwrap_or(rest_chirho.len())]
    }

    /// Whether the dashes here start a line comment. Two or more dashes followed by a
    /// symbol are an operator.
    fn line_comment_starts_chirho(&self) -> Result<bool, FlagErrorChirho> {
        let rest_chirho = self.rest_chirho();
        let dashes_chirho = rest_chirho
            .bytes()
            .take_while(|byte_chirho| *byte_chirho == b'-');
        let after_chirho = &rest_chirho[dashes_chirho.count()..];
        match after_chirho.chars().next() {
            None => Ok(true),
            Some(next_chirho) if is_unsorted_chirho(next_chirho) => Err(error_chirho(
                FlagErrorKindChirho::UnsupportedChirho,
                self.at_chirho,
                self.at_chirho + rest_chirho.len() - after_chirho.len() + next_chirho.len_utf8(),
                "dashes followed by a character outside ASCII are not read yet",
            )),
            Some(next_chirho) => Ok(!SYMBOLS_CHIRHO.contains(next_chirho)),
        }
    }

    /// `nested_comment_logic`: from just inside a block comment to just after the `-}`
    /// that closes it. False when the text ends first.
    ///
    /// A line inside the comment that starts with `#` is first read by the rules for the
    /// start of a line, so a line marker there takes the rest of its line with it.
    fn nested_comment_chirho(&mut self) -> Result<bool, FlagErrorChirho> {
        let bytes_chirho = self.text_chirho.as_bytes();
        let mut depth_chirho = 1usize;
        while depth_chirho > 0 {
            let Some(byte_chirho) = bytes_chirho.get(self.at_chirho) else {
                return Ok(false);
            };
            let Some(next_chirho) = bytes_chirho.get(self.at_chirho + 1) else {
                return Ok(false);
            };
            match (byte_chirho, next_chirho) {
                (b'-', b'}') => {
                    depth_chirho -= 1;
                    self.at_chirho += 2;
                }
                (b'{', b'-') => {
                    depth_chirho += 1;
                    self.at_chirho += 2;
                }
                (b'\n', b'#') => {
                    self.at_chirho += 1;
                    if !self.bol_chirho(true)? {
                        return Ok(false);
                    }
                }
                _ => self.at_chirho += 1,
            }
        }
        Ok(true)
    }

    /// The rules that hold in every state: blank text, block comments and line comments.
    fn everywhere_chirho(&mut self) -> Result<SkipChirho, FlagErrorChirho> {
        let rest_chirho = self.rest_chirho();
        let blank_chirho: usize = rest_chirho
            .chars()
            .take_while(|character_chirho| {
                *character_chirho != '\n' && is_space_chirho(*character_chirho)
            })
            .map(char::len_utf8)
            .sum();
        if blank_chirho > 0 {
            self.at_chirho += blank_chirho;
            return Ok(SkipChirho::SkippedChirho);
        }
        // `{-#` is a pragma, or a comment only once its name is found to be unknown.
        if rest_chirho.starts_with("{-") && !rest_chirho.starts_with("{-#") {
            self.at_chirho += 2;
            return Ok(if self.nested_comment_chirho()? {
                SkipChirho::SkippedChirho
            } else {
                SkipChirho::FailedChirho
            });
        }
        if rest_chirho.starts_with("--") && self.line_comment_starts_chirho()? {
            self.at_chirho += self.line_rest_chirho().len();
            return Ok(SkipChirho::SkippedChirho);
        }
        Ok(SkipChirho::NothingChirho)
    }

    /// Blank text inside a column pragma. A comment there is not read yet.
    fn skip_blanks_chirho(&mut self) -> Result<(), FlagErrorChirho> {
        self.at_chirho = line_marker_chirho::skip_blanks_chirho(self.text_chirho, self.at_chirho)?;
        Ok(())
    }

    /// Moves behind a marker that was read. False for one the lexer cannot read.
    fn marker_chirho(
        &mut self,
        read_chirho: Result<MarkerChirho, MarkerFaultChirho>,
    ) -> Result<bool, FlagErrorChirho> {
        match read_chirho {
            Ok(marker_chirho) => {
                self.at_chirho = marker_chirho.end_chirho;
                Ok(true)
            }
            Err(MarkerFaultChirho::BrokenChirho) => Ok(false),
            Err(MarkerFaultChirho::UnreadChirho(unread_chirho)) => Err(unread_chirho.into()),
        }
    }

    /// `{-# LINE` after its name: the lexer's states `line_prag2` and `line_prag2a`.
    fn line_pragma_chirho(&mut self) -> Result<bool, FlagErrorChirho> {
        let read_chirho = line_marker_chirho::line_pragma_chirho(self.text_chirho, self.at_chirho);
        self.marker_chirho(read_chirho)
    }

    /// `{-# COLUMN` after its name: the lexer's state `column_prag`.
    fn column_pragma_chirho(&mut self) -> Result<bool, FlagErrorChirho> {
        self.skip_blanks_chirho()?;
        let Some(after_number_chirho) =
            line_marker_chirho::decimal_chirho(self.text_chirho, self.at_chirho)
        else {
            return Ok(false);
        };
        let after_chirho =
            self.text_chirho[after_number_chirho..].trim_start_matches(is_space_chirho);
        if !after_chirho.starts_with("#-}") {
            return Ok(false);
        }
        self.at_chirho = self.text_chirho.len() - after_chirho.len() + 3;
        Ok(true)
    }

    /// The lexer's `bol` state, entered at the start of a line: blank lines, line markers,
    /// the `#pragma` lines of old preprocessors, the `#!` lines of scripts and whatever
    /// every state skips. False when the lexer cannot read what is there.
    ///
    /// Inside a block comment (`nested_chirho`) the lexer comes here for a line that
    /// starts with `#`, and goes back to the comment after a line marker, read or not.
    // workflow: next-pipeline-chirho/sources-chirho/file-header-chirho (the start of a line)
    fn bol_chirho(&mut self, nested_chirho: bool) -> Result<bool, FlagErrorChirho> {
        loop {
            let rest_chirho = self.rest_chirho();
            if rest_chirho.starts_with('\n') {
                self.at_chirho += 1;
                continue;
            }
            if self.at_line_start_chirho() {
                match line_marker_chirho::line_start_chirho(self.text_chirho, self.at_chirho, false)
                {
                    Ok(LineStartChirho::MarkerChirho(marker_chirho)) => {
                        self.at_chirho = marker_chirho.end_chirho;
                        if nested_chirho {
                            return Ok(true);
                        }
                        continue;
                    }
                    Ok(LineStartChirho::SkippedChirho { end_chirho }) => {
                        self.at_chirho = end_chirho;
                        continue;
                    }
                    Ok(LineStartChirho::PlainChirho) => {}
                    Err(MarkerFaultChirho::BrokenChirho) => {
                        // The comment goes on behind the `#`; outside one the lexer stops.
                        self.at_chirho += 1;
                        return Ok(nested_chirho);
                    }
                    Err(MarkerFaultChirho::UnreadChirho(unread_chirho)) => {
                        return Err(unread_chirho.into());
                    }
                }
            }
            match self.everywhere_chirho()? {
                SkipChirho::SkippedChirho => continue,
                SkipChirho::FailedChirho => return Ok(false),
                SkipChirho::NothingChirho => {}
            }
            // `{-# LINE` is the one pragma with a rule in this state.
            if rest_chirho.starts_with("{-#")
                && let Some((name_chirho, name_end_chirho)) =
                    self.pragma_name_chirho(self.at_chirho + 3)?
                && name_chirho == "line"
            {
                self.at_chirho = name_end_chirho;
                if !self.line_pragma_chirho()? {
                    return Ok(false);
                }
                continue;
            }
            return Ok(true);
        }
    }

    /// One word of a pragma's name from an offset on, as `clean_pragma` spells it, with the
    /// offset after it.
    fn pragma_name_chirho(
        &self,
        from_chirho: usize,
    ) -> Result<Option<(String, usize)>, FlagErrorChirho> {
        Ok(pragma_word_chirho::pragma_name_chirho(
            self.text_chirho,
            from_chirho,
        )?)
    }

    /// The pragma that opens here with `{-#`.
    // workflow: next-pipeline-chirho/sources-chirho/file-header-chirho (a pragma)
    fn pragma_chirho(&mut self) -> Result<PragmaChirho, FlagErrorChirho> {
        let start_chirho = self.at_chirho;
        let other_chirho = PragmaChirho::TokenChirho(LexedChirho {
            token_chirho: TokenChirho::OtherChirho,
            start_chirho,
            end_chirho: start_chirho,
        });
        let Some((name_chirho, name_end_chirho)) = self.pragma_name_chirho(start_chirho + 3)?
        else {
            // No name at all: an unknown pragma, which the lexer reads as a comment.
            self.at_chirho = start_chirho + 3;
            return self.comment_pragma_chirho();
        };
        let blank_chirho = self.text_chirho[name_end_chirho..]
            .chars()
            .next()
            .is_some_and(is_space_chirho);
        if blank_chirho
            && let Some((second_chirho, _)) = self.pragma_name_chirho(name_end_chirho)?
            && TWO_WORD_PRAGMAS_CHIRHO.contains(&(name_chirho.as_str(), second_chirho.as_str()))
        {
            return Ok(other_chirho);
        }
        self.at_chirho = name_end_chirho;
        match name_chirho.as_str() {
            "line" => Ok(if self.line_pragma_chirho()? {
                PragmaChirho::SkippedChirho
            } else {
                PragmaChirho::FailedChirho
            }),
            "column" => Ok(if self.column_pragma_chirho()? {
                PragmaChirho::SkippedChirho
            } else {
                PragmaChirho::FailedChirho
            }),
            "options" | "options_ghc" => {
                Ok(self.string_pragma_chirho(StringPragmaChirho::OptionsChirho))
            }
            "options_haddock" => {
                Ok(self.string_pragma_chirho(StringPragmaChirho::DocOptionsChirho))
            }
            "include" => Ok(self.string_pragma_chirho(StringPragmaChirho::IncludeChirho)),
            "language" => Ok(PragmaChirho::TokenChirho(LexedChirho {
                token_chirho: TokenChirho::LanguageChirho,
                start_chirho,
                end_chirho: name_end_chirho,
            })),
            name_chirho if DECLARATION_PRAGMAS_CHIRHO.contains(&name_chirho) => Ok(other_chirho),
            // The pragmas of other compilers and every unknown one are comments.
            _ => self.comment_pragma_chirho(),
        }
    }

    fn comment_pragma_chirho(&mut self) -> Result<PragmaChirho, FlagErrorChirho> {
        Ok(if self.nested_comment_chirho()? {
            PragmaChirho::SkippedChirho
        } else {
            PragmaChirho::FailedChirho
        })
    }

    /// `lex_string_prag`: the text up to `#-}` as it stands, and the `#-}` after it.
    fn string_pragma_chirho(&mut self, kind_chirho: StringPragmaChirho) -> PragmaChirho {
        let start_chirho = self.at_chirho;
        let Some(length_chirho) = self.rest_chirho().find("#-}") else {
            return PragmaChirho::FailedChirho;
        };
        self.at_chirho = start_chirho + length_chirho + 3;
        PragmaChirho::TokenChirho(LexedChirho {
            token_chirho: TokenChirho::StringPragmaChirho(kind_chirho),
            start_chirho,
            end_chirho: start_chirho + length_chirho,
        })
    }

    /// A name that starts with a capital letter. A qualified name is another token.
    fn conid_chirho(&mut self) -> Result<LexedChirho, FlagErrorChirho> {
        let start_chirho = self.at_chirho;
        let rest_chirho = self.rest_chirho();
        let length_chirho = rest_chirho
            .bytes()
            .take_while(|byte_chirho| {
                is_pragma_name_byte_chirho(*byte_chirho) || *byte_chirho == b'\''
            })
            .count();
        let end_chirho = start_chirho + length_chirho;
        let mut after_chirho = rest_chirho[length_chirho..].chars();
        let next_chirho = after_chirho.next();
        let second_chirho = after_chirho.next();
        let unsorted_chirho = next_chirho.is_some_and(is_unsorted_chirho)
            || (next_chirho == Some('.') && second_chirho.is_some_and(is_unsorted_chirho));
        if unsorted_chirho {
            return Err(error_chirho(
                FlagErrorKindChirho::UnsupportedChirho,
                start_chirho,
                end_chirho,
                "a name beside a character outside ASCII is not read yet",
            ));
        }
        let qualified_chirho = next_chirho == Some('.')
            && second_chirho.is_some_and(|character_chirho| {
                character_chirho.is_ascii_alphabetic() || character_chirho == '_'
            });
        if qualified_chirho {
            return Ok(LexedChirho {
                token_chirho: TokenChirho::OtherChirho,
                start_chirho,
                end_chirho: start_chirho,
            });
        }
        self.at_chirho = end_chirho;
        Ok(LexedChirho {
            token_chirho: TokenChirho::ConidChirho,
            start_chirho,
            end_chirho,
        })
    }

    /// The next token, as the lexer gives it in the state GHC reads a header in.
    // workflow: next-pipeline-chirho/sources-chirho/file-header-chirho (the next token)
    fn token_chirho(&mut self) -> Result<LexedChirho, FlagErrorChirho> {
        loop {
            let other_chirho = |at_chirho: usize| LexedChirho {
                token_chirho: TokenChirho::OtherChirho,
                start_chirho: at_chirho,
                end_chirho: at_chirho,
            };
            if self.at_bol_chirho {
                if !self.bol_chirho(false)? {
                    return Ok(other_chirho(self.at_chirho));
                }
                self.at_bol_chirho = false;
            }
            let rest_chirho = self.rest_chirho();
            let start_chirho = self.at_chirho;
            if rest_chirho.starts_with('\n') {
                self.at_chirho += 1;
                self.at_bol_chirho = true;
                continue;
            }
            match self.everywhere_chirho()? {
                SkipChirho::SkippedChirho => continue,
                SkipChirho::FailedChirho => return Ok(other_chirho(start_chirho)),
                SkipChirho::NothingChirho => {}
            }
            if rest_chirho.starts_with("{-#") {
                match self.pragma_chirho()? {
                    PragmaChirho::TokenChirho(lexed_chirho) => return Ok(lexed_chirho),
                    PragmaChirho::SkippedChirho => continue,
                    PragmaChirho::FailedChirho => return Ok(other_chirho(start_chirho)),
                }
            }
            let fixed_chirho = if rest_chirho.starts_with("#-}") {
                Some((TokenChirho::CloseChirho, 3))
            } else if rest_chirho.starts_with(',') {
                Some((TokenChirho::CommaChirho, 1))
            } else {
                None
            };
            if let Some((token_chirho, length_chirho)) = fixed_chirho {
                self.at_chirho += length_chirho;
                return Ok(LexedChirho {
                    token_chirho,
                    start_chirho,
                    end_chirho: start_chirho + length_chirho,
                });
            }
            if rest_chirho
                .starts_with(|character_chirho: char| character_chirho.is_ascii_uppercase())
            {
                return self.conid_chirho();
            }
            return Ok(other_chirho(start_chirho));
        }
    }
}

/// `toArgs`: the words of an `OPTIONS_GHC` pragma. Words in quotes and the list form are
/// not read yet.
fn option_words_chirho(
    text_chirho: &str,
    start_chirho: usize,
    end_chirho: usize,
    options_chirho: &mut Vec<HeaderOptionChirho>,
) -> Result<(), FlagErrorChirho> {
    let body_chirho = &text_chirho[start_chirho..end_chirho];
    if body_chirho.contains('"')
        || body_chirho
            .trim_start_matches(is_space_chirho)
            .starts_with('[')
    {
        return Err(error_chirho(
            FlagErrorKindChirho::UnsupportedChirho,
            start_chirho,
            end_chirho,
            "an OPTIONS_GHC pragma with quoted words or a list is not read yet",
        ));
    }
    let mut word_chirho = None;
    let ends_chirho = body_chirho
        .char_indices()
        .map(|(offset_chirho, character_chirho)| (offset_chirho, is_space_chirho(character_chirho)))
        .chain([(body_chirho.len(), true)]);
    for (offset_chirho, blank_chirho) in ends_chirho {
        match (blank_chirho, word_chirho) {
            (true, Some(word_start_chirho)) => {
                options_chirho.push(HeaderOptionChirho {
                    text_chirho: body_chirho[word_start_chirho..offset_chirho].to_owned(),
                    start_chirho: start_chirho + word_start_chirho,
                    end_chirho: start_chirho + offset_chirho,
                });
                word_chirho = None;
            }
            (false, None) => word_chirho = Some(offset_chirho),
            _ => {}
        }
    }
    Ok(())
}

/// The names of a `LANGUAGE` pragma after its opening, each as an `-X` word.
fn language_chirho(
    scanner_chirho: &mut ScannerChirho<'_>,
    options_chirho: &mut Vec<HeaderOptionChirho>,
) -> Result<(), FlagErrorChirho> {
    let unreadable_chirho = |lexed_chirho: &LexedChirho| {
        error_chirho(
            FlagErrorKindChirho::SourceChirho,
            lexed_chirho.start_chirho,
            lexed_chirho.end_chirho,
            "cannot parse the LANGUAGE pragma: it holds names with capital letters, separated by commas",
        )
    };
    loop {
        let name_chirho = scanner_chirho.token_chirho()?;
        if !matches!(name_chirho.token_chirho, TokenChirho::ConidChirho) {
            return Err(unreadable_chirho(&name_chirho));
        }
        let text_chirho =
            &scanner_chirho.text_chirho[name_chirho.start_chirho..name_chirho.end_chirho];
        if !is_supported_extension_chirho(text_chirho) {
            return Err(FlagErrorChirho {
                span_chirho: Some((name_chirho.start_chirho, name_chirho.end_chirho)),
                kind_chirho: FlagErrorKindChirho::SourceChirho,
                message_chirho: format!("unsupported extension: {text_chirho}"),
            });
        }
        options_chirho.push(HeaderOptionChirho {
            text_chirho: format!("-X{text_chirho}"),
            start_chirho: name_chirho.start_chirho,
            end_chirho: name_chirho.end_chirho,
        });
        let after_chirho = scanner_chirho.token_chirho()?;
        match after_chirho.token_chirho {
            TokenChirho::CommaChirho => {}
            TokenChirho::CloseChirho => return Ok(()),
            _ => return Err(unreadable_chirho(&after_chirho)),
        }
    }
}

/// The option words in a source's header, in the order GHC gives them to its flag
/// parser: each name of a `LANGUAGE` pragma as `-X` and the name, the words of an
/// `OPTIONS_GHC` pragma as they stand, `-haddock-opts` and the text of an
/// `OPTIONS_HADDOCK` pragma, `-#include` and the text of an `INCLUDE` pragma.
///
/// A pragma after the first token of the module is not part of the header. GHC warns
/// about one there; this function says nothing.
///
/// `text_chirho` is the whole file as it is stored. A byte order mark at its start is
/// stepped over, and every place given is a byte offset in `text_chirho`, the mark's
/// bytes counted.
// workflow: next-pipeline-chirho/sources-chirho/file-header-chirho (reading a header)
pub fn header_options_chirho(
    text_chirho: &str,
) -> Result<Vec<HeaderOptionChirho>, FlagErrorChirho> {
    let start_chirho = byte_order_mark_length_chirho(text_chirho);
    let mut scanner_chirho = ScannerChirho {
        text_chirho,
        start_chirho,
        at_chirho: start_chirho,
        at_bol_chirho: true,
    };
    let mut options_chirho = Vec::new();
    loop {
        let lexed_chirho = scanner_chirho.token_chirho()?;
        let (start_chirho, end_chirho) = (lexed_chirho.start_chirho, lexed_chirho.end_chirho);
        match lexed_chirho.token_chirho {
            TokenChirho::StringPragmaChirho(StringPragmaChirho::OptionsChirho) => {
                option_words_chirho(text_chirho, start_chirho, end_chirho, &mut options_chirho)?;
            }
            TokenChirho::StringPragmaChirho(kind_chirho) => {
                let flag_chirho = if kind_chirho == StringPragmaChirho::IncludeChirho {
                    "-#include"
                } else {
                    "-haddock-opts"
                };
                let argument_chirho =
                    text_chirho[start_chirho..end_chirho].trim_matches(is_space_chirho);
                for word_chirho in [flag_chirho, argument_chirho] {
                    options_chirho.push(HeaderOptionChirho {
                        text_chirho: word_chirho.to_owned(),
                        start_chirho,
                        end_chirho,
                    });
                }
            }
            TokenChirho::LanguageChirho => {
                language_chirho(&mut scanner_chirho, &mut options_chirho)?
            }
            TokenChirho::ConidChirho
            | TokenChirho::CommaChirho
            | TokenChirho::CloseChirho
            | TokenChirho::OtherChirho => return Ok(options_chirho),
        }
    }
}
