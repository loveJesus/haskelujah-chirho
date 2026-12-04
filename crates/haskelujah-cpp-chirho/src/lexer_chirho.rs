// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! One source buffer turned into tokens, after clang's `Lexer` (`clang/lib/Lex/Lexer.cpp`)
//! as GHC drives it: traditional mode keeps whitespace and comments as tokens outside
//! directives, and assembler mode lets unterminated quotes and stray characters through.
//! The start-of-line flags are clang's, because they decide what counts as a directive.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

mod scan_chirho;

use std::rc::Rc;

use crate::token_chirho::{
    FaultChirho, KindChirho, PlaceChirho, TokenChirho, byte_at_chirho, char_and_size_chirho,
    has_splice_chirho, is_horizontal_chirho, is_identifier_start_chirho, is_vertical_chirho,
};

/// One open `#if` of a file (clang's `PPConditionalInfo`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConditionalChirho {
    pub(crate) was_skipping_chirho: bool,
    pub(crate) found_non_skip_chirho: bool,
    pub(crate) found_else_chirho: bool,
    pub(crate) line_chirho: u32,
}

/// clang's `MultipleIncludeOpt`: finds the macro of a header guard, so that a second
/// `#include` of a guarded header is not entered at all and prints no line markers.
#[derive(Debug, Default)]
pub(crate) struct IncludeOptChirho {
    read_any_tokens_chirho: bool,
    did_macro_expansion_chirho: bool,
    the_macro_chirho: Option<String>,
}

impl IncludeOptChirho {
    fn invalidate_chirho(&mut self) {
        self.read_any_tokens_chirho = true;
        self.the_macro_chirho = None;
    }

    pub(crate) fn has_read_any_tokens_chirho(&self) -> bool {
        self.read_any_tokens_chirho
    }

    pub(crate) fn read_token_chirho(&mut self) {
        self.read_any_tokens_chirho = true;
    }

    pub(crate) fn set_read_token_chirho(&mut self, value_chirho: bool) {
        self.read_any_tokens_chirho = value_chirho;
    }

    pub(crate) fn expanded_macro_chirho(&mut self) {
        self.did_macro_expansion_chirho = true;
    }

    pub(crate) fn enter_top_level_ifndef_chirho(&mut self, macro_chirho: String) {
        if self.the_macro_chirho.is_some() || self.did_macro_expansion_chirho {
            return self.invalidate_chirho();
        }
        self.read_any_tokens_chirho = true;
        self.the_macro_chirho = Some(macro_chirho);
    }

    pub(crate) fn enter_top_level_conditional_chirho(&mut self) {
        self.invalidate_chirho();
    }

    pub(crate) fn exit_top_level_conditional_chirho(&mut self) {
        if self.the_macro_chirho.is_none() {
            return self.invalidate_chirho();
        }
        self.read_any_tokens_chirho = false;
    }

    /// The guard macro, when nothing but the guarded block was read.
    pub(crate) fn controlling_macro_chirho(&self) -> Option<&str> {
        if self.read_any_tokens_chirho {
            None
        } else {
            self.the_macro_chirho.as_deref()
        }
    }
}

pub(crate) enum LexedChirho {
    TokenChirho(TokenChirho),
    /// A `#` at the physical start of a line: the preprocessor runs the directive.
    DirectiveChirho(TokenChirho),
    /// The end of the buffer: the preprocessor leaves the file.
    EndOfFileChirho(TokenChirho),
}

/// What the end of a file means to the printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileRoleChirho {
    /// The main file, an included file, or the list of forced includes: leaving it is a
    /// file change the printer marks.
    OrdinaryChirho,
    /// clang's own definitions. Nothing is written when they end.
    BuiltinChirho,
    /// The command line's definitions. clang's fixed markers follow them.
    CommandLineChirho,
}

pub(crate) struct FileLexerChirho {
    pub(crate) buffer_chirho: u32,
    text_chirho: Rc<str>,
    line_starts_chirho: Vec<u32>,
    /// clang's `BufferPtr`.
    pub(crate) position_chirho: usize,
    pub(crate) at_start_of_line_chirho: bool,
    at_physical_start_of_line_chirho: bool,
    pub(crate) has_leading_space_chirho: bool,
    pub(crate) parsing_directive_chirho: bool,
    pub(crate) keep_whitespace_chirho: bool,
    pub(crate) raw_chirho: bool,
    pub(crate) parsing_filename_chirho: bool,
    /// Index of the presumed file name, which `#line` can change.
    pub(crate) file_chirho: u32,
    pub(crate) line_delta_chirho: i64,
    pub(crate) depth_chirho: u32,
    pub(crate) conditionals_chirho: Vec<ConditionalChirho>,
    pub(crate) include_opt_chirho: IncludeOptChirho,
    /// The name the include resolver gave this file. Unlike the presumed name, `#line`
    /// does not change it, and includes are looked up relative to it.
    pub(crate) resolved_name_chirho: String,
    /// What makes this file the same file under another name, for `#pragma once` and
    /// header guards.
    pub(crate) identity_chirho: String,
    pub(crate) role_chirho: FileRoleChirho,
}

impl FileLexerChirho {
    pub(crate) fn new_chirho(
        buffer_chirho: u32,
        text_chirho: Rc<str>,
        file_chirho: u32,
        depth_chirho: u32,
        resolved_name_chirho: String,
        identity_chirho: String,
    ) -> Self {
        let bytes_chirho = text_chirho.as_bytes();
        let mut line_starts_chirho = vec![0u32];
        let mut index_chirho = 0;
        while index_chirho < bytes_chirho.len() {
            match bytes_chirho[index_chirho] {
                b'\n' => {
                    index_chirho += 1;
                    line_starts_chirho.push(index_chirho as u32);
                }
                b'\r' => {
                    if byte_at_chirho(bytes_chirho, index_chirho + 1) == b'\n' {
                        index_chirho += 1;
                    }
                    index_chirho += 1;
                    line_starts_chirho.push(index_chirho as u32);
                }
                _ => index_chirho += 1,
            }
        }
        // clang skips a UTF-8 byte order mark.
        let position_chirho = if bytes_chirho.starts_with(&[0xEF, 0xBB, 0xBF]) {
            3
        } else {
            0
        };
        Self {
            buffer_chirho,
            text_chirho,
            line_starts_chirho,
            position_chirho,
            at_start_of_line_chirho: true,
            at_physical_start_of_line_chirho: true,
            has_leading_space_chirho: false,
            parsing_directive_chirho: false,
            keep_whitespace_chirho: true,
            raw_chirho: false,
            parsing_filename_chirho: false,
            file_chirho,
            line_delta_chirho: 0,
            depth_chirho,
            conditionals_chirho: Vec::new(),
            include_opt_chirho: IncludeOptChirho::default(),
            resolved_name_chirho,
            identity_chirho,
            role_chirho: FileRoleChirho::OrdinaryChirho,
        }
    }

    fn length_chirho(&self) -> usize {
        self.text_chirho.len()
    }

    fn byte_chirho(&self, index_chirho: usize) -> u8 {
        byte_at_chirho(self.text_chirho.as_bytes(), index_chirho)
    }

    /// clang's `getCharAndSize`.
    fn char_chirho(&self, index_chirho: usize) -> (u8, usize) {
        char_and_size_chirho(self.text_chirho.as_bytes(), index_chirho)
    }

    fn eat_chirho(&self, cursor_chirho: &mut usize, expected_chirho: u8) -> bool {
        let (character_chirho, size_chirho) = self.char_chirho(*cursor_chirho);
        if character_chirho == expected_chirho {
            *cursor_chirho += size_chirho;
            true
        } else {
            false
        }
    }

    /// The presumed place of a byte offset. Columns count bytes, as clang's do.
    pub(crate) fn place_chirho(&self, offset_chirho: usize) -> PlaceChirho {
        let offset_chirho = offset_chirho.min(self.length_chirho()) as u32;
        let physical_chirho = self
            .line_starts_chirho
            .partition_point(|start_chirho| *start_chirho <= offset_chirho);
        let line_start_chirho = self.line_starts_chirho[physical_chirho - 1];
        let line_chirho = (physical_chirho as i64 + self.line_delta_chirho).max(0) as u32;
        PlaceChirho {
            file_chirho: self.file_chirho,
            line_chirho,
            column_chirho: offset_chirho - line_start_chirho + 1,
            end_line_chirho: line_chirho,
            depth_chirho: self.depth_chirho,
        }
    }

    pub(crate) fn current_place_chirho(&self) -> PlaceChirho {
        self.place_chirho(self.position_chirho)
    }

    fn fault_chirho(&self, offset_chirho: usize, message_chirho: &str) -> FaultChirho {
        FaultChirho::at_chirho(self.place_chirho(offset_chirho), message_chirho)
    }

    /// clang's `resetExtendedTokenMode` under `-traditional-cpp`.
    pub(crate) fn reset_extended_mode_chirho(&mut self) {
        self.keep_whitespace_chirho = true;
    }

    /// clang's `FormTokenWithChars`.
    fn form_chirho(
        &mut self,
        mut token_chirho: TokenChirho,
        end_chirho: usize,
        kind_chirho: KindChirho,
    ) -> TokenChirho {
        let start_chirho = self.position_chirho.min(self.length_chirho());
        let end_chirho = end_chirho.clamp(start_chirho, self.length_chirho());
        token_chirho.kind_chirho = kind_chirho;
        token_chirho.buffer_chirho = self.buffer_chirho;
        token_chirho.start_chirho = start_chirho as u32;
        token_chirho.length_chirho = (end_chirho - start_chirho) as u32;
        token_chirho.needs_cleaning_chirho = self
            .text_chirho
            .get(start_chirho..end_chirho)
            .is_some_and(has_splice_chirho);
        token_chirho.place_chirho = self.place_chirho(start_chirho);
        self.position_chirho = end_chirho;
        token_chirho
    }

    /// clang's `Lexer::Lex`.
    pub(crate) fn lex_chirho(&mut self) -> Result<LexedChirho, FaultChirho> {
        let mut token_chirho = TokenChirho::start_chirho();
        if self.at_start_of_line_chirho {
            token_chirho.start_of_line_chirho = true;
            self.at_start_of_line_chirho = false;
        }
        if self.has_leading_space_chirho {
            token_chirho.leading_space_chirho = true;
            self.has_leading_space_chirho = false;
        }
        let at_physical_chirho = self.at_physical_start_of_line_chirho;
        self.at_physical_start_of_line_chirho = false;
        self.lex_internal_chirho(token_chirho, at_physical_chirho)
    }

    /// clang's `Lexer::peekNextPPToken`: the next token in raw mode, with the position and
    /// line flags put back. The whitespace mode is not put back, as in clang.
    pub(crate) fn peek_chirho(&mut self) -> Result<Option<TokenChirho>, FaultChirho> {
        let position_chirho = self.position_chirho;
        let parsing_directive_chirho = self.parsing_directive_chirho;
        let at_start_of_line_chirho = self.at_start_of_line_chirho;
        let at_physical_chirho = self.at_physical_start_of_line_chirho;
        let has_leading_space_chirho = self.has_leading_space_chirho;
        self.raw_chirho = true;
        let lexed_chirho = self.lex_chirho();
        self.position_chirho = position_chirho;
        self.parsing_directive_chirho = parsing_directive_chirho;
        self.has_leading_space_chirho = has_leading_space_chirho;
        self.at_start_of_line_chirho = at_start_of_line_chirho;
        self.at_physical_start_of_line_chirho = at_physical_chirho;
        self.raw_chirho = false;
        match lexed_chirho? {
            LexedChirho::TokenChirho(token_chirho)
                if token_chirho.is_chirho(KindChirho::EofChirho) =>
            {
                Ok(None)
            }
            LexedChirho::TokenChirho(token_chirho) => Ok(Some(token_chirho)),
            LexedChirho::DirectiveChirho(_) | LexedChirho::EndOfFileChirho(_) => Ok(None),
        }
    }

    /// The next token in raw mode: no directives run and the end of the buffer is a token.
    pub(crate) fn lex_raw_chirho(&mut self) -> Result<TokenChirho, FaultChirho> {
        match self.lex_chirho()? {
            LexedChirho::TokenChirho(token_chirho)
            | LexedChirho::DirectiveChirho(token_chirho)
            | LexedChirho::EndOfFileChirho(token_chirho) => Ok(token_chirho),
        }
    }

    /// clang's `Lexer::ReadToEndOfLine`: the rest of a `#error` or `#warning` line as text.
    pub(crate) fn read_to_end_of_line_chirho(&mut self) -> Result<String, FaultChirho> {
        let mut cursor_chirho = self.position_chirho;
        let mut message_chirho = Vec::new();
        loop {
            let (character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
            let at_end_chirho =
                character_chirho == 0 && cursor_chirho + size_chirho > self.length_chirho();
            if at_end_chirho || is_vertical_chirho(character_chirho) {
                self.position_chirho = cursor_chirho + size_chirho - 1;
                break;
            }
            message_chirho.push(character_chirho);
            cursor_chirho += size_chirho;
        }
        self.lex_raw_chirho()?;
        Ok(String::from_utf8_lossy(&message_chirho).trim().to_owned())
    }

    /// clang's `Lexer::LexTokenInternal`.
    fn lex_internal_chirho(
        &mut self,
        mut token_chirho: TokenChirho,
        mut at_physical_chirho: bool,
    ) -> Result<LexedChirho, FaultChirho> {
        loop {
            let mut cursor_chirho = self.position_chirho;
            if is_horizontal_chirho(self.byte_chirho(cursor_chirho)) {
                while is_horizontal_chirho(self.byte_chirho(cursor_chirho)) {
                    cursor_chirho += 1;
                }
                if self.keep_whitespace_chirho {
                    return Ok(LexedChirho::TokenChirho(self.form_chirho(
                        token_chirho,
                        cursor_chirho,
                        KindChirho::WhitespaceChirho,
                    )));
                }
                self.position_chirho = cursor_chirho;
                token_chirho.leading_space_chirho = true;
            }
            let (character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
            cursor_chirho += size_chirho;
            let kind_chirho = match character_chirho {
                0 => {
                    if cursor_chirho > self.length_chirho() {
                        return self.lex_end_of_file_chirho(token_chirho, cursor_chirho - 1);
                    }
                    return Err(self
                        .fault_chirho(
                            cursor_chirho - 1,
                            "a NUL character in the source is not supported",
                        )
                        .unsupported_chirho());
                }
                b'\r' | b'\n' => {
                    if character_chirho == b'\r' && self.byte_chirho(cursor_chirho) == b'\n' {
                        cursor_chirho += 1;
                    }
                    if !self.parsing_directive_chirho {
                        token_chirho.leading_space_chirho = false;
                        if let Some(found_chirho) = self.skip_whitespace_chirho(
                            &mut token_chirho,
                            cursor_chirho,
                            &mut at_physical_chirho,
                        ) {
                            return Ok(LexedChirho::TokenChirho(found_chirho));
                        }
                        continue;
                    }
                    self.parsing_directive_chirho = false;
                    self.reset_extended_mode_chirho();
                    self.at_start_of_line_chirho = true;
                    self.at_physical_start_of_line_chirho = true;
                    KindChirho::EodChirho
                }
                b' ' | b'\t' | 0x0b | 0x0c => {
                    'horizontal_chirho: loop {
                        token_chirho.leading_space_chirho = true;
                        if let Some(found_chirho) = self.skip_whitespace_chirho(
                            &mut token_chirho,
                            cursor_chirho,
                            &mut at_physical_chirho,
                        ) {
                            return Ok(LexedChirho::TokenChirho(found_chirho));
                        }
                        loop {
                            cursor_chirho = self.position_chirho;
                            if self.byte_chirho(cursor_chirho) == b'/'
                                && self.byte_chirho(cursor_chirho + 1) == b'*'
                                && !self.keep_whitespace_chirho
                            {
                                if let Some(found_chirho) = self.skip_block_comment_chirho(
                                    &mut token_chirho,
                                    cursor_chirho + 2,
                                    &mut at_physical_chirho,
                                )? {
                                    return Ok(LexedChirho::TokenChirho(found_chirho));
                                }
                                continue;
                            }
                            if is_horizontal_chirho(self.byte_chirho(cursor_chirho)) {
                                continue 'horizontal_chirho;
                            }
                            break 'horizontal_chirho;
                        }
                    }
                    continue;
                }
                b'0'..=b'9' => {
                    self.include_opt_chirho.read_token_chirho();
                    return self.lex_number_chirho(token_chirho, cursor_chirho);
                }
                b'u' | b'U' | b'L' => {
                    self.include_opt_chirho.read_token_chirho();
                    let (next_chirho, next_size_chirho) = self.char_chirho(cursor_chirho);
                    if next_chirho == b'"' {
                        return Ok(self.lex_quoted_chirho(
                            token_chirho,
                            cursor_chirho + next_size_chirho,
                            b'"',
                            KindChirho::WideStringChirho,
                        ));
                    }
                    if next_chirho == b'\'' {
                        return Ok(self.lex_quoted_chirho(
                            token_chirho,
                            cursor_chirho + next_size_chirho,
                            b'\'',
                            KindChirho::WideCharChirho,
                        ));
                    }
                    if character_chirho == b'u' && next_chirho == b'8' {
                        let after_chirho = cursor_chirho + next_size_chirho;
                        let (quote_chirho, quote_size_chirho) = self.char_chirho(after_chirho);
                        if quote_chirho == b'"' {
                            return Ok(self.lex_quoted_chirho(
                                token_chirho,
                                after_chirho + quote_size_chirho,
                                b'"',
                                KindChirho::WideStringChirho,
                            ));
                        }
                    }
                    return self.lex_identifier_chirho(token_chirho, cursor_chirho);
                }
                byte_chirho if is_identifier_start_chirho(byte_chirho) => {
                    self.include_opt_chirho.read_token_chirho();
                    return self.lex_identifier_chirho(token_chirho, cursor_chirho);
                }
                b'\'' => {
                    self.include_opt_chirho.read_token_chirho();
                    return Ok(self.lex_quoted_chirho(
                        token_chirho,
                        cursor_chirho,
                        b'\'',
                        KindChirho::CharChirho,
                    ));
                }
                b'"' => {
                    self.include_opt_chirho.read_token_chirho();
                    let kind_chirho = if self.parsing_filename_chirho {
                        KindChirho::HeaderNameChirho
                    } else {
                        KindChirho::StringChirho
                    };
                    return Ok(self.lex_quoted_chirho(
                        token_chirho,
                        cursor_chirho,
                        b'"',
                        kind_chirho,
                    ));
                }
                b'?' => KindChirho::QuestionChirho,
                b'[' => KindChirho::LSquareChirho,
                b']' => KindChirho::RSquareChirho,
                b'(' => KindChirho::LParenChirho,
                b')' => KindChirho::RParenChirho,
                b'{' => KindChirho::LBraceChirho,
                b'}' => KindChirho::RBraceChirho,
                b'.' => {
                    let (next_chirho, next_size_chirho) = self.char_chirho(cursor_chirho);
                    if next_chirho.is_ascii_digit() {
                        self.include_opt_chirho.read_token_chirho();
                        return self
                            .lex_number_chirho(token_chirho, cursor_chirho + next_size_chirho);
                    }
                    let mut after_chirho = cursor_chirho + next_size_chirho;
                    if next_chirho == b'.' && self.eat_chirho(&mut after_chirho, b'.') {
                        cursor_chirho = after_chirho;
                        KindChirho::EllipsisChirho
                    } else {
                        KindChirho::PeriodChirho
                    }
                }
                b'&' => {
                    if self.eat_chirho(&mut cursor_chirho, b'&') {
                        KindChirho::AmpAmpChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::AmpEqualChirho
                    } else {
                        KindChirho::AmpChirho
                    }
                }
                b'*' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::StarEqualChirho
                    } else {
                        KindChirho::StarChirho
                    }
                }
                b'+' => {
                    if self.eat_chirho(&mut cursor_chirho, b'+') {
                        KindChirho::PlusPlusChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::PlusEqualChirho
                    } else {
                        KindChirho::PlusChirho
                    }
                }
                b'-' => {
                    if self.eat_chirho(&mut cursor_chirho, b'-') {
                        KindChirho::MinusMinusChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'>') {
                        KindChirho::ArrowChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::MinusEqualChirho
                    } else {
                        KindChirho::MinusChirho
                    }
                }
                b'~' => KindChirho::TildeChirho,
                b'!' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::ExclaimEqualChirho
                    } else {
                        KindChirho::ExclaimChirho
                    }
                }
                b'/' => {
                    // `//` does not open a comment in traditional mode.
                    let (next_chirho, next_size_chirho) = self.char_chirho(cursor_chirho);
                    if next_chirho == b'*' {
                        if let Some(found_chirho) = self.skip_block_comment_chirho(
                            &mut token_chirho,
                            cursor_chirho + next_size_chirho,
                            &mut at_physical_chirho,
                        )? {
                            return Ok(LexedChirho::TokenChirho(found_chirho));
                        }
                        continue;
                    }
                    if next_chirho == b'=' {
                        cursor_chirho += next_size_chirho;
                        KindChirho::SlashEqualChirho
                    } else {
                        KindChirho::SlashChirho
                    }
                }
                b'%' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::PercentEqualChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'>') {
                        KindChirho::RBraceChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b':') {
                        let mut after_chirho = cursor_chirho;
                        if self.eat_chirho(&mut after_chirho, b'%')
                            && self.eat_chirho(&mut after_chirho, b':')
                        {
                            cursor_chirho = after_chirho;
                            KindChirho::HashHashChirho
                        } else if at_physical_chirho && !self.raw_chirho {
                            return Ok(LexedChirho::DirectiveChirho(self.form_chirho(
                                token_chirho,
                                cursor_chirho,
                                KindChirho::HashChirho,
                            )));
                        } else {
                            KindChirho::HashChirho
                        }
                    } else {
                        KindChirho::PercentChirho
                    }
                }
                b'<' => {
                    if self.parsing_filename_chirho {
                        return Ok(self.lex_angled_chirho(token_chirho, cursor_chirho));
                    }
                    if self.eat_chirho(&mut cursor_chirho, b'<') {
                        let (after_chirho, after_size_chirho) = self.char_chirho(cursor_chirho);
                        if after_chirho == b'=' {
                            cursor_chirho += after_size_chirho;
                            KindChirho::LessLessEqualChirho
                        } else {
                            if after_chirho == b'<' {
                                self.refuse_conflict_marker_chirho(b"<<<<<<<", b">>>>>>>")?;
                            }
                            KindChirho::LessLessChirho
                        }
                    } else if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::LessEqualChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b':') {
                        KindChirho::LSquareChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'%') {
                        KindChirho::LBraceChirho
                    } else {
                        KindChirho::LessChirho
                    }
                }
                b'>' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::GreaterEqualChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'>') {
                        let (after_chirho, after_size_chirho) = self.char_chirho(cursor_chirho);
                        if after_chirho == b'=' {
                            cursor_chirho += after_size_chirho;
                            KindChirho::GreaterGreaterEqualChirho
                        } else {
                            if after_chirho == b'>' {
                                self.refuse_conflict_marker_chirho(b">>>> ", b"<<<<\n")?;
                            }
                            KindChirho::GreaterGreaterChirho
                        }
                    } else {
                        KindChirho::GreaterChirho
                    }
                }
                b'^' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::CaretEqualChirho
                    } else {
                        KindChirho::CaretChirho
                    }
                }
                b'|' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::PipeEqualChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b'|') {
                        KindChirho::PipePipeChirho
                    } else {
                        KindChirho::PipeChirho
                    }
                }
                b':' => {
                    if self.eat_chirho(&mut cursor_chirho, b'>') {
                        KindChirho::RSquareChirho
                    } else if self.eat_chirho(&mut cursor_chirho, b':') {
                        KindChirho::ColonColonChirho
                    } else {
                        KindChirho::ColonChirho
                    }
                }
                b';' => KindChirho::SemiChirho,
                b'=' => {
                    if self.eat_chirho(&mut cursor_chirho, b'=') {
                        KindChirho::EqualEqualChirho
                    } else {
                        KindChirho::EqualChirho
                    }
                }
                b',' => KindChirho::CommaChirho,
                b'#' => {
                    if self.eat_chirho(&mut cursor_chirho, b'#') {
                        KindChirho::HashHashChirho
                    } else if at_physical_chirho && !self.raw_chirho {
                        return Ok(LexedChirho::DirectiveChirho(self.form_chirho(
                            token_chirho,
                            cursor_chirho,
                            KindChirho::HashChirho,
                        )));
                    } else {
                        KindChirho::HashChirho
                    }
                }
                byte_chirho if byte_chirho.is_ascii() => KindChirho::UnknownChirho,
                _ => {
                    // In assembler mode no character outside ASCII starts an identifier:
                    // each one is a token of its own.
                    let start_chirho = cursor_chirho - 1;
                    let Some(character_chirho) = self
                        .text_chirho
                        .get(start_chirho..)
                        .and_then(|rest_chirho| rest_chirho.chars().next())
                    else {
                        return Err(
                            self.fault_chirho(start_chirho, "the source is not valid UTF-8 here")
                        );
                    };
                    cursor_chirho = start_chirho + character_chirho.len_utf8();
                    KindChirho::UnknownChirho
                }
            };
            self.include_opt_chirho.read_token_chirho();
            return Ok(LexedChirho::TokenChirho(self.form_chirho(
                token_chirho,
                cursor_chirho,
                kind_chirho,
            )));
        }
    }

    /// clang's `Lexer::LexEndOfFile`.
    fn lex_end_of_file_chirho(
        &mut self,
        token_chirho: TokenChirho,
        end_chirho: usize,
    ) -> Result<LexedChirho, FaultChirho> {
        let end_chirho = end_chirho.min(self.length_chirho());
        if self.parsing_directive_chirho {
            self.parsing_directive_chirho = false;
            let end_of_directive_chirho =
                self.form_chirho(token_chirho, end_chirho, KindChirho::EodChirho);
            self.reset_extended_mode_chirho();
            return Ok(LexedChirho::TokenChirho(end_of_directive_chirho));
        }
        if self.raw_chirho {
            self.position_chirho = end_chirho;
            return Ok(LexedChirho::TokenChirho(self.form_chirho(
                TokenChirho::start_chirho(),
                end_chirho,
                KindChirho::EofChirho,
            )));
        }
        if let Some(open_chirho) = self.conditionals_chirho.last() {
            return Err(FaultChirho::at_chirho(
                PlaceChirho {
                    file_chirho: self.file_chirho,
                    line_chirho: open_chirho.line_chirho,
                    ..PlaceChirho::default()
                },
                "unterminated conditional directive",
            ));
        }
        self.position_chirho = end_chirho;
        Ok(LexedChirho::EndOfFileChirho(token_chirho))
    }

    /// The end-of-file token of the main file (clang's `HandleEndOfFile` tail).
    pub(crate) fn end_of_file_token_chirho(&mut self) -> TokenChirho {
        let end_chirho = self.length_chirho();
        self.position_chirho = end_chirho;
        self.form_chirho(
            TokenChirho::start_chirho(),
            end_chirho,
            KindChirho::EofChirho,
        )
    }
}
