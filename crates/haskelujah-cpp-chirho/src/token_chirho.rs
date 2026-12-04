// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Tokens, their source buffers and the character rules shared by every stage.
//! The token kinds are clang's (`clang/Basic/TokenKinds.def`) for the C dialect GHC selects;
//! the printer's spacing rule depends on them.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::borrow::Cow;
use std::rc::Rc;

use crate::CppErrorKindChirho;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KindChirho {
    EofChirho,
    /// End of a directive line.
    EodChirho,
    /// A run of whitespace kept as a token (clang's keep-whitespace mode, `tok::unknown`).
    WhitespaceChirho,
    /// Any other `tok::unknown`: a stray character, an unterminated literal, a traditional `#`.
    UnknownChirho,
    CommentChirho,
    IdentifierChirho,
    NumberChirho,
    CharChirho,
    StringChirho,
    /// A character constant with an `L`, `u` or `U` prefix.
    WideCharChirho,
    /// A string literal with an `L`, `u`, `U` or `u8` prefix.
    WideStringChirho,
    HeaderNameChirho,
    PeriodChirho,
    EllipsisChirho,
    AmpChirho,
    AmpAmpChirho,
    AmpEqualChirho,
    StarChirho,
    StarEqualChirho,
    PlusChirho,
    PlusPlusChirho,
    PlusEqualChirho,
    MinusChirho,
    ArrowChirho,
    MinusMinusChirho,
    MinusEqualChirho,
    TildeChirho,
    ExclaimChirho,
    ExclaimEqualChirho,
    SlashChirho,
    SlashEqualChirho,
    PercentChirho,
    PercentEqualChirho,
    LessChirho,
    LessLessChirho,
    LessEqualChirho,
    LessLessEqualChirho,
    GreaterChirho,
    GreaterGreaterChirho,
    GreaterEqualChirho,
    GreaterGreaterEqualChirho,
    CaretChirho,
    CaretEqualChirho,
    PipeChirho,
    PipePipeChirho,
    PipeEqualChirho,
    QuestionChirho,
    ColonChirho,
    ColonColonChirho,
    SemiChirho,
    EqualChirho,
    EqualEqualChirho,
    CommaChirho,
    HashChirho,
    HashHashChirho,
    LSquareChirho,
    RSquareChirho,
    LParenChirho,
    RParenChirho,
    LBraceChirho,
    RBraceChirho,
}

/// Where the printer places a token: its presumed file and line, and its column, all taken
/// at the outermost macro invocation when the token comes from an expansion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceChirho {
    pub(crate) file_chirho: u32,
    pub(crate) line_chirho: u32,
    pub(crate) column_chirho: u32,
    /// Presumed line where the outermost invocation ends: the value of `__LINE__`.
    pub(crate) end_line_chirho: u32,
    pub(crate) depth_chirho: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TokenChirho {
    pub(crate) kind_chirho: KindChirho,
    /// Spelling location: the buffer and byte range the token was lexed from.
    pub(crate) buffer_chirho: u32,
    pub(crate) start_chirho: u32,
    pub(crate) length_chirho: u32,
    /// The raw text holds a backslash-newline that the spelling leaves out.
    pub(crate) needs_cleaning_chirho: bool,
    pub(crate) start_of_line_chirho: bool,
    pub(crate) leading_space_chirho: bool,
    /// This identifier named a macro that was being expanded; it never expands again.
    pub(crate) disable_expand_chirho: bool,
    pub(crate) place_chirho: PlaceChirho,
}

/// The buffer id of a token that has no source text, such as an argument end marker.
pub(crate) const NO_BUFFER_CHIRHO: u32 = u32::MAX;

impl TokenChirho {
    /// clang's `Token::startToken`: an unknown token with every flag clear.
    pub(crate) fn start_chirho() -> Self {
        Self {
            kind_chirho: KindChirho::UnknownChirho,
            buffer_chirho: NO_BUFFER_CHIRHO,
            start_chirho: 0,
            length_chirho: 0,
            needs_cleaning_chirho: false,
            start_of_line_chirho: false,
            leading_space_chirho: false,
            disable_expand_chirho: false,
            place_chirho: PlaceChirho::default(),
        }
    }

    pub(crate) fn is_chirho(&self, kind_chirho: KindChirho) -> bool {
        self.kind_chirho == kind_chirho
    }

    /// clang's `tok::unknown`, which covers kept whitespace.
    pub(crate) fn is_unknown_chirho(&self) -> bool {
        matches!(
            self.kind_chirho,
            KindChirho::WhitespaceChirho | KindChirho::UnknownChirho
        )
    }
}

/// Every text a token can be spelled from: source files, and one small buffer for each
/// token the preprocessor writes itself (`__LINE__`, `__FILE__`).
#[derive(Default)]
pub(crate) struct BuffersChirho {
    texts_chirho: Vec<Rc<str>>,
}

impl BuffersChirho {
    pub(crate) fn add_chirho(&mut self, text_chirho: Rc<str>) -> u32 {
        self.texts_chirho.push(text_chirho);
        (self.texts_chirho.len() - 1) as u32
    }

    fn raw_chirho(&self, token_chirho: &TokenChirho) -> &str {
        if token_chirho.buffer_chirho == NO_BUFFER_CHIRHO {
            return "";
        }
        let start_chirho = token_chirho.start_chirho as usize;
        let end_chirho = start_chirho + token_chirho.length_chirho as usize;
        &self.texts_chirho[token_chirho.buffer_chirho as usize][start_chirho..end_chirho]
    }

    /// clang's `Preprocessor::getSpelling`: the token's text without line splices.
    pub(crate) fn spelling_chirho(&self, token_chirho: &TokenChirho) -> Cow<'_, str> {
        let raw_chirho = self.raw_chirho(token_chirho);
        if token_chirho.needs_cleaning_chirho {
            Cow::Owned(clean_chirho(raw_chirho))
        } else {
            Cow::Borrowed(raw_chirho)
        }
    }

    pub(crate) fn first_byte_chirho(&self, token_chirho: &TokenChirho) -> u8 {
        self.spelling_chirho(token_chirho)
            .as_bytes()
            .first()
            .copied()
            .unwrap_or(0)
    }
}

pub(crate) fn is_horizontal_chirho(byte_chirho: u8) -> bool {
    matches!(byte_chirho, b' ' | b'\t' | 0x0b | 0x0c)
}

pub(crate) fn is_vertical_chirho(byte_chirho: u8) -> bool {
    matches!(byte_chirho, b'\n' | b'\r')
}

pub(crate) fn is_identifier_start_chirho(byte_chirho: u8) -> bool {
    byte_chirho.is_ascii_alphabetic() || byte_chirho == b'_'
}

pub(crate) fn is_identifier_continue_chirho(byte_chirho: u8) -> bool {
    byte_chirho.is_ascii_alphanumeric() || byte_chirho == b'_'
}

/// clang's `isPreprocessingNumberBody`.
pub(crate) fn is_number_body_chirho(byte_chirho: u8) -> bool {
    byte_chirho.is_ascii_alphanumeric() || byte_chirho == b'_' || byte_chirho == b'.'
}

/// clang's `isUnicodeWhitespace` table.
pub(crate) fn is_unicode_whitespace_chirho(character_chirho: char) -> bool {
    matches!(
        character_chirho as u32,
        0x0085 | 0x00A0 | 0x1680 | 0x180E | 0x2000
            ..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000
    )
}

pub(crate) fn byte_at_chirho(bytes_chirho: &[u8], index_chirho: usize) -> u8 {
    bytes_chirho.get(index_chirho).copied().unwrap_or(0)
}

/// clang's `Lexer::getEscapedNewLineSize`: the length of optional horizontal whitespace
/// and one line ending at `index_chirho`, or zero when no line ending follows.
fn escaped_newline_size_chirho(bytes_chirho: &[u8], index_chirho: usize) -> usize {
    let mut size_chirho = 0;
    loop {
        let byte_chirho = byte_at_chirho(bytes_chirho, index_chirho + size_chirho);
        if !is_horizontal_chirho(byte_chirho) && !is_vertical_chirho(byte_chirho) {
            return 0;
        }
        size_chirho += 1;
        if !is_vertical_chirho(byte_chirho) {
            continue;
        }
        let next_chirho = byte_at_chirho(bytes_chirho, index_chirho + size_chirho);
        if is_vertical_chirho(next_chirho) && next_chirho != byte_chirho {
            size_chirho += 1;
        }
        return size_chirho;
    }
}

/// clang's `Lexer::getCharAndSizeSlow` without trigraphs: the logical character at
/// `index_chirho` and how many bytes it spans, skipping backslash-newline splices.
/// The end of the buffer reads as a NUL, as in clang's NUL-terminated buffers.
pub(crate) fn char_and_size_chirho(bytes_chirho: &[u8], index_chirho: usize) -> (u8, usize) {
    let mut size_chirho = 0;
    loop {
        let byte_chirho = byte_at_chirho(bytes_chirho, index_chirho + size_chirho);
        if byte_chirho != b'\\' {
            return (byte_chirho, size_chirho + 1);
        }
        let escaped_chirho =
            escaped_newline_size_chirho(bytes_chirho, index_chirho + size_chirho + 1);
        if escaped_chirho == 0 {
            return (b'\\', size_chirho + 1);
        }
        size_chirho += 1 + escaped_chirho;
    }
}

pub(crate) fn has_splice_chirho(raw_chirho: &str) -> bool {
    let bytes_chirho = raw_chirho.as_bytes();
    bytes_chirho
        .iter()
        .enumerate()
        .any(|(index_chirho, byte_chirho)| {
            *byte_chirho == b'\\'
                && escaped_newline_size_chirho(bytes_chirho, index_chirho + 1) != 0
        })
}

/// The spelling of a token whose raw text contains line splices.
pub(crate) fn clean_chirho(raw_chirho: &str) -> String {
    let bytes_chirho = raw_chirho.as_bytes();
    let mut cleaned_chirho = Vec::with_capacity(bytes_chirho.len());
    let mut index_chirho = 0;
    while index_chirho < bytes_chirho.len() {
        let (byte_chirho, size_chirho) = char_and_size_chirho(bytes_chirho, index_chirho);
        if index_chirho + size_chirho > bytes_chirho.len() {
            // A splice that ends the text: nothing follows it.
            break;
        }
        cleaned_chirho.push(byte_chirho);
        index_chirho += size_chirho;
    }
    // A splice is ASCII, so removing one leaves every UTF-8 sequence whole.
    String::from_utf8_lossy(&cleaned_chirho).into_owned()
}

/// A failure found while preprocessing, located by presumed file index and line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FaultChirho {
    pub(crate) file_chirho: u32,
    pub(crate) line_chirho: u32,
    pub(crate) kind_chirho: CppErrorKindChirho,
    pub(crate) message_chirho: String,
}

impl FaultChirho {
    /// An error clang reports for the same input.
    pub(crate) fn at_chirho(place_chirho: PlaceChirho, message_chirho: impl Into<String>) -> Self {
        Self {
            file_chirho: place_chirho.file_chirho,
            line_chirho: place_chirho.line_chirho,
            kind_chirho: CppErrorKindChirho::SourceChirho,
            message_chirho: message_chirho.into(),
        }
    }

    /// Marks the refusal of something clang accepts and this crate does not do.
    pub(crate) fn unsupported_chirho(mut self) -> Self {
        self.kind_chirho = CppErrorKindChirho::UnsupportedChirho;
        self
    }

    /// Marks a bound of the run that was reached.
    pub(crate) fn limit_chirho(mut self) -> Self {
        self.kind_chirho = CppErrorKindChirho::LimitChirho;
        self
    }
}
