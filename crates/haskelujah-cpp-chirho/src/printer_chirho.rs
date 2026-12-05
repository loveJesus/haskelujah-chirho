// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Tokens written back as text with line markers, after clang's `-E` printer
//! (`clang/lib/Frontend/PrintPreprocessedOutput.cpp`) and its rule for when two tokens
//! need a space between them (`clang/lib/Lex/TokenConcatenation.cpp`).
//!
//! GHC never asks clang to print directives, so the printer's "a directive was written on
//! this line" state is always clear and is left out here.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use crate::token_chirho::{
    BuffersChirho, KindChirho, NO_BUFFER_CHIRHO, TokenChirho, is_number_body_chirho,
};

/// The preprocessor moved to another file, or `#line` renamed the current one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FileChangeChirho {
    /// An `#include` was entered. `include_line_chirho` is the line of the included name.
    EnterChirho {
        include_line_chirho: u32,
        file_chirho: u32,
    },
    /// An included file ended. The place is where the including file continues.
    ExitChirho {
        file_chirho: u32,
        line_chirho: u32,
    },
    RenameChirho {
        file_chirho: u32,
        line_chirho: u32,
    },
}

/// The text a run writes, which never holds more than the caller's bound. A write that
/// would pass the bound is left out whole, and so is every write after it: what is held
/// stays the start of clang's output, and the run ends with the limit error.
pub(crate) struct BoundedTextChirho {
    text_chirho: String,
    /// The most bytes the text may hold. The text is never longer.
    limit_chirho: usize,
    /// Whether a write was left out.
    over_chirho: bool,
}

impl BoundedTextChirho {
    pub(crate) fn new_chirho(max_bytes_chirho: u64) -> Self {
        Self {
            text_chirho: String::new(),
            // A bound past what this machine can address is one no text reaches.
            limit_chirho: usize::try_from(max_bytes_chirho).unwrap_or(usize::MAX),
            over_chirho: false,
        }
    }

    pub(crate) fn push_str_chirho(&mut self, text_chirho: &str) {
        if self.over_chirho || text_chirho.len() > self.limit_chirho - self.text_chirho.len() {
            self.over_chirho = true;
        } else {
            self.text_chirho.push_str(text_chirho);
        }
    }

    pub(crate) fn push_chirho(&mut self, character_chirho: char) {
        self.push_str_chirho(character_chirho.encode_utf8(&mut [0; 4]));
    }

    /// What is held, for the tests of the bound.
    #[cfg(test)]
    pub(crate) fn text_chirho(&self) -> &str {
        &self.text_chirho
    }

    /// Whether a write was left out because the text would have passed its bound.
    pub(crate) fn is_over_chirho(&self) -> bool {
        self.over_chirho
    }
}

pub(crate) struct PrinterChirho {
    /// Every byte of output goes through this, so none is written past the bound.
    output_chirho: BoundedTextChirho,
    current_line_chirho: u32,
    /// The presumed file name, already written as the inside of a string literal.
    current_file_chirho: String,
    emitted_tokens_chirho: bool,
    /// clang's loop variable `IsStartOfLine`: the next token may begin a new output line.
    start_of_line_chirho: bool,
    previous_chirho: TokenChirho,
    before_previous_chirho: TokenChirho,
}

impl PrinterChirho {
    /// Starts the output of a main file with its first line marker. The output is held
    /// to `max_bytes_chirho` bytes.
    pub(crate) fn new_chirho(main_name_chirho: &str, max_bytes_chirho: u64) -> Self {
        let mut printer_chirho = Self {
            output_chirho: BoundedTextChirho::new_chirho(max_bytes_chirho),
            current_line_chirho: 1,
            current_file_chirho: stringify_chirho(main_name_chirho),
            emitted_tokens_chirho: false,
            start_of_line_chirho: false,
            previous_chirho: TokenChirho::start_chirho(),
            before_previous_chirho: TokenChirho::start_chirho(),
        };
        printer_chirho.write_line_info_chirho(1, "");
        printer_chirho
    }

    /// The markers clang writes once it has read its own definitions and the command
    /// line's, which are the same for every run: into the file `<built-in>`, a system
    /// header (the trailing 3); from the line after its `builtin_lines_chirho` lines of
    /// definitions into `<command line>`; and back. The list of forced includes follows as
    /// line 1 of `<built-in>` again.
    pub(crate) fn predefines_done_chirho(&mut self, builtin_lines_chirho: u32) {
        self.output_chirho.push_str_chirho(&format!(
            "# 1 \"<built-in>\" 1\n# 1 \"<built-in>\" 3\n# {} \"<built-in>\" 3\n# 1 \"<command line>\" 1\n# 1 \"<built-in>\" 2\n",
            builtin_lines_chirho + 1
        ));
        self.current_file_chirho = stringify_chirho(crate::PREDEFINES_NAME_CHIRHO);
        self.current_line_chirho = 1;
    }

    /// Whether the output would have passed its bound: the run is over.
    pub(crate) fn is_over_chirho(&self) -> bool {
        self.output_chirho.is_over_chirho()
    }

    /// clang's `startNewLineIfNeeded`.
    fn start_new_line_if_needed_chirho(&mut self) {
        if self.emitted_tokens_chirho {
            self.output_chirho.push_chirho('\n');
            self.emitted_tokens_chirho = false;
        }
    }

    /// clang's `WriteLineInfo`: a GNU line marker.
    fn write_line_info_chirho(&mut self, line_chirho: u32, extra_chirho: &str) {
        self.start_new_line_if_needed_chirho();
        let mut marker_chirho = format!("# {line_chirho} \"");
        write_escaped_chirho(&mut marker_chirho, &self.current_file_chirho);
        marker_chirho.push('"');
        marker_chirho.push_str(extra_chirho);
        marker_chirho.push('\n');
        self.output_chirho.push_str_chirho(&marker_chirho);
    }

    /// clang's `MoveToLine`: reaches a line with newlines when it is near, with a line marker
    /// otherwise. Returns whether the output is now at the start of a line.
    fn move_to_line_chirho(&mut self, line_chirho: u32) -> bool {
        let mut started_chirho = false;
        // The distance wraps when the target is behind, as clang's unsigned arithmetic does.
        let distance_chirho = line_chirho.wrapping_sub(self.current_line_chirho);
        if distance_chirho == 0 {
            // Already there.
        } else if distance_chirho == 1 {
            self.output_chirho.push_chirho('\n');
            started_chirho = true;
        } else {
            if distance_chirho <= 8 {
                for _ in 0..distance_chirho {
                    self.output_chirho.push_chirho('\n');
                }
            } else {
                self.write_line_info_chirho(line_chirho, "");
            }
            started_chirho = true;
        }
        if started_chirho {
            self.emitted_tokens_chirho = false;
        }
        self.current_line_chirho = line_chirho;
        started_chirho
    }

    /// clang's `FileChanged` callback.
    pub(crate) fn file_changed_chirho(
        &mut self,
        change_chirho: FileChangeChirho,
        names_chirho: &[String],
    ) {
        let (file_chirho, line_chirho, extra_chirho) = match change_chirho {
            FileChangeChirho::EnterChirho {
                include_line_chirho,
                file_chirho,
            } => {
                self.move_to_line_chirho(include_line_chirho);
                (file_chirho, 1, " 1")
            }
            FileChangeChirho::ExitChirho {
                file_chirho,
                line_chirho,
            } => (file_chirho, line_chirho, " 2"),
            FileChangeChirho::RenameChirho {
                file_chirho,
                line_chirho,
            } => (file_chirho, line_chirho, ""),
        };
        self.current_line_chirho = line_chirho;
        self.current_file_chirho = stringify_chirho(&names_chirho[file_chirho as usize]);
        self.write_line_info_chirho(line_chirho, extra_chirho);
    }

    /// clang's `HandleWhitespaceBeforeTok`.
    fn whitespace_before_chirho(
        &mut self,
        buffers_chirho: &BuffersChirho,
        token_chirho: &TokenChirho,
        require_same_line_chirho: bool,
    ) {
        if token_chirho.is_chirho(KindChirho::EofChirho) {
            return;
        }
        let place_chirho = token_chirho.place_chirho;
        let moved_chirho = !require_same_line_chirho && {
            let first_in_file_chirho =
                token_chirho.start_of_line_chirho && place_chirho.line_chirho == 1;
            self.move_to_line_chirho(place_chirho.line_chirho) || first_in_file_chirho
        };
        if moved_chirho {
            let mut column_chirho = place_chirho.column_chirho;
            if column_chirho == 1 && token_chirho.leading_space_chirho {
                column_chirho = 2;
            }
            // A `#` in the first column would read as a directive.
            if column_chirho <= 1 && token_chirho.is_chirho(KindChirho::HashChirho) {
                self.output_chirho.push_chirho(' ');
            }
            for _ in 1..column_chirho {
                self.output_chirho.push_chirho(' ');
            }
        } else if token_chirho.leading_space_chirho
            || (self.emitted_tokens_chirho
                && avoid_concat_chirho(
                    buffers_chirho,
                    &self.before_previous_chirho,
                    &self.previous_chirho,
                    token_chirho,
                ))
        {
            self.output_chirho.push_chirho(' ');
        }
        self.before_previous_chirho = self.previous_chirho;
        self.previous_chirho = *token_chirho;
    }

    /// One turn of clang's `PrintPreprocessedTokens` loop.
    pub(crate) fn token_chirho(
        &mut self,
        buffers_chirho: &BuffersChirho,
        token_chirho: &TokenChirho,
    ) {
        self.start_of_line_chirho = self.start_of_line_chirho || token_chirho.start_of_line_chirho;
        self.whitespace_before_chirho(buffers_chirho, token_chirho, !self.start_of_line_chirho);
        match token_chirho.kind_chirho {
            // Comments are dropped. The next token still starts the line if this one did.
            KindChirho::CommentChirho => return,
            // The end of an unknown directive line is not text.
            KindChirho::EodChirho => {
                self.start_of_line_chirho = true;
                return;
            }
            _ => {}
        }
        let spelling_chirho = buffers_chirho.spelling_chirho(token_chirho);
        self.output_chirho.push_str_chirho(&spelling_chirho);
        if token_chirho.is_unknown_chirho() {
            self.current_line_chirho += count_newlines_chirho(&spelling_chirho);
        }
        self.emitted_tokens_chirho = true;
        self.start_of_line_chirho = false;
    }

    /// The whole output, which ends with clang's final newline. `None` when it would
    /// have passed its bound, that newline counted.
    pub(crate) fn finish_chirho(mut self) -> Option<String> {
        self.output_chirho.push_chirho('\n');
        (!self.output_chirho.is_over_chirho()).then_some(self.output_chirho.text_chirho)
    }
}

/// clang's `HandleNewlinesInToken`: `\r\n` and `\n\r` count as one line.
fn count_newlines_chirho(text_chirho: &str) -> u32 {
    let bytes_chirho = text_chirho.as_bytes();
    let mut count_chirho = 0;
    let mut index_chirho = 0;
    while index_chirho < bytes_chirho.len() {
        let byte_chirho = bytes_chirho[index_chirho];
        index_chirho += 1;
        if byte_chirho != b'\n' && byte_chirho != b'\r' {
            continue;
        }
        count_chirho += 1;
        if let Some(next_chirho) = bytes_chirho.get(index_chirho)
            && (*next_chirho == b'\n' || *next_chirho == b'\r')
            && *next_chirho != byte_chirho
        {
            index_chirho += 1;
        }
    }
    count_chirho
}

/// clang's `Lexer::Stringify`: text as it reads inside a string literal.
pub(crate) fn stringify_chirho(text_chirho: &str) -> String {
    let mut literal_chirho = String::with_capacity(text_chirho.len());
    let mut characters_chirho = text_chirho.chars().peekable();
    while let Some(character_chirho) = characters_chirho.next() {
        match character_chirho {
            '\\' | '"' => {
                literal_chirho.push('\\');
                literal_chirho.push(character_chirho);
            }
            '\n' | '\r' => {
                let pair_chirho = characters_chirho.peek().is_some_and(|next_chirho| {
                    matches!(next_chirho, '\n' | '\r') && *next_chirho != character_chirho
                });
                if pair_chirho {
                    characters_chirho.next();
                }
                literal_chirho.push_str("\\n");
            }
            _ => literal_chirho.push(character_chirho),
        }
    }
    literal_chirho
}

/// LLVM's `raw_ostream::write_escaped`: bytes outside printable ASCII become octal escapes.
fn write_escaped_chirho(output_chirho: &mut String, text_chirho: &str) {
    for byte_chirho in text_chirho.bytes() {
        match byte_chirho {
            b'\\' => output_chirho.push_str("\\\\"),
            b'\t' => output_chirho.push_str("\\t"),
            b'\n' => output_chirho.push_str("\\n"),
            b'"' => output_chirho.push_str("\\\""),
            0x20..=0x7e => output_chirho.push(byte_chirho as char),
            _ => {
                output_chirho.push('\\');
                for shift_chirho in [6, 3, 0] {
                    output_chirho.push((b'0' + ((byte_chirho >> shift_chirho) & 7)) as char);
                }
            }
        }
    }
}

/// clang's `TokenConcatenation::AvoidConcat` for C: whether `token_chirho`, written right
/// after `previous_chirho`, would be read back as part of a different token.
fn avoid_concat_chirho(
    buffers_chirho: &BuffersChirho,
    before_previous_chirho: &TokenChirho,
    previous_chirho: &TokenChirho,
    token_chirho: &TokenChirho,
) -> bool {
    use KindChirho::{
        AmpChirho, CaretChirho, CharChirho, ColonChirho, EqualChirho, EqualEqualChirho,
        ExclaimChirho, GreaterChirho, GreaterGreaterChirho, HashChirho, IdentifierChirho,
        LessChirho, LessLessChirho, MinusChirho, NumberChirho, PercentChirho, PeriodChirho,
        PipeChirho, PlusChirho, SlashChirho, StarChirho, StringChirho, WideCharChirho,
        WideStringChirho,
    };
    // Tokens that touched in the source were lexed apart there, so they stay apart.
    if previous_chirho.buffer_chirho != NO_BUFFER_CHIRHO
        && previous_chirho.buffer_chirho == token_chirho.buffer_chirho
        && previous_chirho.start_chirho + previous_chirho.length_chirho == token_chirho.start_chirho
    {
        return false;
    }
    let absorbs_equal_chirho = matches!(
        previous_chirho.kind_chirho,
        AmpChirho
            | PlusChirho
            | MinusChirho
            | SlashChirho
            | LessChirho
            | GreaterChirho
            | PipeChirho
            | PercentChirho
            | StarChirho
            | ExclaimChirho
            | LessLessChirho
            | GreaterGreaterChirho
            | CaretChirho
            | EqualChirho
    );
    if absorbs_equal_chirho && matches!(token_chirho.kind_chirho, EqualChirho | EqualEqualChirho) {
        return true;
    }
    let first_chirho = buffers_chirho.first_byte_chirho(token_chirho);
    match previous_chirho.kind_chirho {
        IdentifierChirho => match token_chirho.kind_chirho {
            NumberChirho => first_chirho != b'.',
            IdentifierChirho | WideStringChirho | WideCharChirho => true,
            // `L "x"` must not become the wide literal `L"x"`.
            CharChirho | StringChirho => buffers_chirho.spelling_chirho(previous_chirho) == "L",
            _ => false,
        },
        NumberChirho => {
            is_number_body_chirho(first_chirho) || first_chirho == b'+' || first_chirho == b'-'
        }
        PeriodChirho => {
            (first_chirho == b'.' && before_previous_chirho.is_chirho(PeriodChirho))
                || first_chirho.is_ascii_digit()
        }
        AmpChirho => first_chirho == b'&',
        PlusChirho => first_chirho == b'+',
        MinusChirho => first_chirho == b'-' || first_chirho == b'>',
        SlashChirho => first_chirho == b'*' || first_chirho == b'/',
        LessChirho => matches!(first_chirho, b'<' | b':' | b'%'),
        GreaterChirho => first_chirho == b'>',
        PipeChirho => first_chirho == b'|',
        PercentChirho => first_chirho == b'>' || first_chirho == b':',
        ColonChirho => first_chirho == b'>',
        HashChirho => matches!(first_chirho, b'#' | b'@' | b'%'),
        _ => false,
    }
}
