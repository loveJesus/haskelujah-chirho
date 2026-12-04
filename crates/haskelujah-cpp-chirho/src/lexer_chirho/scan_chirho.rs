// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The scanners behind `lex_internal_chirho`: whitespace, comments, identifiers, numbers
//! and quoted text, each after the function of clang's `Lexer.cpp` that it names.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use super::{FileLexerChirho, LexedChirho};
use crate::token_chirho::{
    FaultChirho, KindChirho, TokenChirho, is_horizontal_chirho, is_identifier_continue_chirho,
    is_number_body_chirho, is_unicode_whitespace_chirho, is_vertical_chirho,
};

impl FileLexerChirho {
    /// clang's `Lexer::SkipWhitespace`. `cursor_chirho` is just past the first whitespace
    /// character. Returns the whitespace token when whitespace is kept.
    pub(super) fn skip_whitespace_chirho(
        &mut self,
        token_chirho: &mut TokenChirho,
        mut cursor_chirho: usize,
        at_physical_chirho: &mut bool,
    ) -> Option<TokenChirho> {
        let mut saw_newline_chirho =
            cursor_chirho > 0 && is_vertical_chirho(self.byte_chirho(cursor_chirho - 1));
        loop {
            while is_horizontal_chirho(self.byte_chirho(cursor_chirho)) {
                cursor_chirho += 1;
            }
            if !is_vertical_chirho(self.byte_chirho(cursor_chirho)) {
                break;
            }
            if self.parsing_directive_chirho {
                self.position_chirho = cursor_chirho;
                return None;
            }
            saw_newline_chirho = true;
            cursor_chirho += 1;
        }
        if self.keep_whitespace_chirho {
            let found_chirho =
                self.form_chirho(*token_chirho, cursor_chirho, KindChirho::WhitespaceChirho);
            if saw_newline_chirho {
                self.at_start_of_line_chirho = true;
                self.at_physical_start_of_line_chirho = true;
            }
            return Some(found_chirho);
        }
        let previous_chirho = if cursor_chirho > 0 {
            self.byte_chirho(cursor_chirho - 1)
        } else {
            0
        };
        token_chirho.leading_space_chirho = !is_vertical_chirho(previous_chirho);
        if saw_newline_chirho {
            token_chirho.start_of_line_chirho = true;
            *at_physical_chirho = true;
        }
        self.position_chirho = cursor_chirho;
        None
    }

    /// clang's `Lexer::SkipBlockComment`. `cursor_chirho` is just past the `/*`. Returns the
    /// comment token when comments are kept.
    pub(super) fn skip_block_comment_chirho(
        &mut self,
        token_chirho: &mut TokenChirho,
        mut cursor_chirho: usize,
        at_physical_chirho: &mut bool,
    ) -> Result<Option<TokenChirho>, FaultChirho> {
        let unterminated_chirho = "unterminated /* comment";
        let (mut character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
        cursor_chirho += size_chirho;
        if character_chirho == 0 && cursor_chirho > self.length_chirho() {
            return Err(self.fault_chirho(self.position_chirho, unterminated_chirho));
        }
        // In `/*/` the slash does not close the comment.
        if character_chirho == b'/' {
            character_chirho = self.byte_chirho(cursor_chirho);
            cursor_chirho += 1;
        }
        loop {
            while character_chirho != b'/' && character_chirho != 0 {
                character_chirho = self.byte_chirho(cursor_chirho);
                cursor_chirho += 1;
            }
            if character_chirho == b'/' {
                let before_chirho = self.byte_chirho(cursor_chirho - 2);
                if before_chirho == b'*' {
                    break;
                }
                if is_vertical_chirho(before_chirho)
                    && self.splice_ends_comment_chirho(cursor_chirho - 2)
                {
                    break;
                }
            } else if cursor_chirho > self.length_chirho() {
                return Err(self.fault_chirho(self.position_chirho, unterminated_chirho));
            }
            character_chirho = self.byte_chirho(cursor_chirho);
            cursor_chirho += 1;
        }
        if self.keep_whitespace_chirho {
            return Ok(Some(self.form_chirho(
                *token_chirho,
                cursor_chirho,
                KindChirho::CommentChirho,
            )));
        }
        if is_horizontal_chirho(self.byte_chirho(cursor_chirho)) {
            // Whitespace is not kept here, so this never yields a token.
            let _ =
                self.skip_whitespace_chirho(token_chirho, cursor_chirho + 1, at_physical_chirho);
            return Ok(None);
        }
        self.position_chirho = cursor_chirho;
        token_chirho.leading_space_chirho = true;
        Ok(None)
    }

    /// clang's `isEndOfBlockCommentWithEscapedNewLine`: whether the `/` after the line
    /// ending at `newline_chirho` closes a comment whose `*` sits before a line splice.
    fn splice_ends_comment_chirho(&self, newline_chirho: usize) -> bool {
        let mut index_chirho = newline_chirho;
        loop {
            if index_chirho == 0 {
                return false;
            }
            index_chirho -= 1;
            let here_chirho = self.byte_chirho(index_chirho);
            if is_vertical_chirho(here_chirho) {
                if here_chirho == self.byte_chirho(index_chirho + 1) || index_chirho == 0 {
                    return false;
                }
                index_chirho -= 1;
            }
            while is_horizontal_chirho(self.byte_chirho(index_chirho)) {
                if index_chirho == 0 {
                    return false;
                }
                index_chirho -= 1;
            }
            if self.byte_chirho(index_chirho) != b'\\' || index_chirho == 0 {
                return false;
            }
            index_chirho -= 1;
            let before_chirho = self.byte_chirho(index_chirho);
            if before_chirho == b'*' {
                return true;
            }
            if !is_vertical_chirho(before_chirho) {
                return false;
            }
        }
    }

    /// clang reports a version control conflict marker as an error. So do we.
    pub(super) fn refuse_conflict_marker_chirho(
        &self,
        marker_chirho: &[u8],
        end_chirho: &[u8],
    ) -> Result<(), FaultChirho> {
        let bytes_chirho = self.text_chirho.as_bytes();
        let start_chirho = self.position_chirho;
        if self.raw_chirho
            || (start_chirho != 0 && !is_vertical_chirho(bytes_chirho[start_chirho - 1]))
            || !bytes_chirho[start_chirho..].starts_with(marker_chirho)
        {
            return Ok(());
        }
        let mut search_chirho = start_chirho + marker_chirho.len();
        while let Some(found_chirho) = bytes_chirho[search_chirho..]
            .windows(end_chirho.len())
            .position(|window_chirho| window_chirho == end_chirho)
        {
            let at_chirho = search_chirho + found_chirho;
            if at_chirho > start_chirho + marker_chirho.len()
                && is_vertical_chirho(bytes_chirho[at_chirho - 1])
            {
                return Err(
                    self.fault_chirho(start_chirho, "version control conflict marker in file")
                );
            }
            search_chirho = at_chirho + end_chirho.len();
        }
        Ok(())
    }

    /// Whether a universal character name starts at this backslash. clang would make it part
    /// of the identifier or number before it; we refuse the source instead.
    fn universal_name_chirho(&self, backslash_chirho: usize) -> bool {
        let hex_chirho = |from_chirho: usize, count_chirho: usize| {
            (from_chirho..from_chirho + count_chirho)
                .all(|index_chirho| self.byte_chirho(index_chirho).is_ascii_hexdigit())
        };
        match self.byte_chirho(backslash_chirho + 1) {
            b'u' => {
                self.byte_chirho(backslash_chirho + 2) == b'{'
                    || hex_chirho(backslash_chirho + 2, 4)
            }
            b'U' => hex_chirho(backslash_chirho + 2, 8),
            b'N' => self.byte_chirho(backslash_chirho + 2) == b'{',
            _ => false,
        }
    }

    /// clang's `tryConsumeIdentifierUTF8Char`: a character outside ASCII continues an
    /// identifier or number unless it is Unicode whitespace. Returns the offset after it.
    fn utf8_continue_chirho(&self, start_chirho: usize) -> Option<usize> {
        let character_chirho = self.text_chirho.get(start_chirho..)?.chars().next()?;
        if character_chirho.is_ascii() || is_unicode_whitespace_chirho(character_chirho) {
            return None;
        }
        Some(start_chirho + character_chirho.len_utf8())
    }

    /// The tail shared by identifiers and numbers: a universal character name is refused,
    /// a character outside ASCII is taken. Returns the new cursor when something was taken.
    fn continue_extended_chirho(&self, cursor_chirho: usize) -> Result<Option<usize>, FaultChirho> {
        let (character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
        let start_chirho = cursor_chirho + size_chirho - 1;
        if character_chirho == b'\\' && self.universal_name_chirho(start_chirho) {
            return Err(self
                .fault_chirho(
                    start_chirho,
                    "a universal character name inside an identifier or number is not supported",
                )
                .unsupported_chirho());
        }
        if character_chirho >= 0x80 {
            return Ok(self.utf8_continue_chirho(start_chirho));
        }
        Ok(None)
    }

    /// clang's `Lexer::LexIdentifierContinue`.
    pub(super) fn lex_identifier_chirho(
        &mut self,
        token_chirho: TokenChirho,
        mut cursor_chirho: usize,
    ) -> Result<LexedChirho, FaultChirho> {
        loop {
            let (character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
            if is_identifier_continue_chirho(character_chirho) {
                cursor_chirho += size_chirho;
                continue;
            }
            match self.continue_extended_chirho(cursor_chirho)? {
                Some(next_chirho) => cursor_chirho = next_chirho,
                None => break,
            }
        }
        Ok(LexedChirho::TokenChirho(self.form_chirho(
            token_chirho,
            cursor_chirho,
            KindChirho::IdentifierChirho,
        )))
    }

    /// clang's `Lexer::LexNumericConstant`: a preprocessing number.
    pub(super) fn lex_number_chirho(
        &mut self,
        token_chirho: TokenChirho,
        mut cursor_chirho: usize,
    ) -> Result<LexedChirho, FaultChirho> {
        loop {
            let (mut character_chirho, mut size_chirho) = self.char_chirho(cursor_chirho);
            let mut previous_chirho = 0u8;
            while is_number_body_chirho(character_chirho) {
                cursor_chirho += size_chirho;
                previous_chirho = character_chirho;
                (character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
            }
            let sign_chirho = character_chirho == b'-' || character_chirho == b'+';
            if sign_chirho && matches!(previous_chirho, b'e' | b'E' | b'p' | b'P') {
                cursor_chirho += size_chirho;
                continue;
            }
            match self.continue_extended_chirho(cursor_chirho)? {
                Some(next_chirho) => cursor_chirho = next_chirho,
                None => break,
            }
        }
        Ok(LexedChirho::TokenChirho(self.form_chirho(
            token_chirho,
            cursor_chirho,
            KindChirho::NumberChirho,
        )))
    }

    /// clang's `LexCharConstant` and `LexStringLiteral`. `cursor_chirho` is just past the
    /// opening quote. A literal that the line ends first is an unknown token up to the
    /// line end, and so is an empty character constant.
    pub(super) fn lex_quoted_chirho(
        &mut self,
        token_chirho: TokenChirho,
        mut cursor_chirho: usize,
        quote_chirho: u8,
        kind_chirho: KindChirho,
    ) -> LexedChirho {
        let (mut character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
        cursor_chirho += size_chirho;
        if quote_chirho == b'\'' && character_chirho == b'\'' {
            return LexedChirho::TokenChirho(self.form_chirho(
                token_chirho,
                cursor_chirho,
                KindChirho::UnknownChirho,
            ));
        }
        while character_chirho != quote_chirho {
            if character_chirho == b'\\' {
                let (escaped_chirho, escaped_size_chirho) = self.char_chirho(cursor_chirho);
                cursor_chirho += escaped_size_chirho;
                character_chirho = escaped_chirho;
            }
            let at_end_chirho = character_chirho == 0 && cursor_chirho > self.length_chirho();
            if is_vertical_chirho(character_chirho) || at_end_chirho {
                return LexedChirho::TokenChirho(self.form_chirho(
                    token_chirho,
                    cursor_chirho - 1,
                    KindChirho::UnknownChirho,
                ));
            }
            let (next_chirho, next_size_chirho) = self.char_chirho(cursor_chirho);
            cursor_chirho += next_size_chirho;
            character_chirho = next_chirho;
        }
        LexedChirho::TokenChirho(self.form_chirho(token_chirho, cursor_chirho, kind_chirho))
    }

    /// clang's `LexAngledStringLiteral`, for the name after `#include`.
    pub(super) fn lex_angled_chirho(
        &mut self,
        token_chirho: TokenChirho,
        mut cursor_chirho: usize,
    ) -> LexedChirho {
        let after_less_chirho = cursor_chirho;
        let (mut character_chirho, size_chirho) = self.char_chirho(cursor_chirho);
        cursor_chirho += size_chirho;
        while character_chirho != b'>' {
            if character_chirho == b'\\' {
                let (escaped_chirho, escaped_size_chirho) = self.char_chirho(cursor_chirho);
                cursor_chirho += escaped_size_chirho;
                character_chirho = escaped_chirho;
            }
            let at_end_chirho = character_chirho == 0 && cursor_chirho > self.length_chirho();
            if is_vertical_chirho(character_chirho) || at_end_chirho {
                return LexedChirho::TokenChirho(self.form_chirho(
                    token_chirho,
                    after_less_chirho,
                    KindChirho::LessChirho,
                ));
            }
            let (next_chirho, next_size_chirho) = self.char_chirho(cursor_chirho);
            cursor_chirho += next_size_chirho;
            character_chirho = next_chirho;
        }
        LexedChirho::TokenChirho(self.form_chirho(
            token_chirho,
            cursor_chirho,
            KindChirho::HeaderNameChirho,
        ))
    }
}
