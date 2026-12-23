// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Line markers in the lexer: `# 12 "file"`, `#line 12 "file"` and `{-# LINE 12 "file" #-}`
//! each become one trivia token, and a `#pragma` or `#!` line becomes a comment. The rules
//! are GHC's, shared with the header reader through `haskelujah-flags`. Byte offsets stay
//! those of the text that was lexed; what a marker says about files and lines is kept
//! apart, in [`super::LineTableChirho`].
//!
//! Known difference: inside a block comment GHC goes on reading by the rules for the start
//! of a line after a `#pragma` or `#!` line, so a `--` comment on the next line can hide
//! a `-}` there. That is not modelled; a marker inside a comment is.
//! workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho

use haskelujah_flags_chirho::line_marker_chirho::{
    LineStartChirho, MarkerChirho, MarkerFaultChirho, line_pragma_chirho, line_start_chirho,
};
use haskelujah_flags_chirho::pragma_word_chirho::pragma_name_chirho;

use super::{LexerChirho, RawTokenChirho, RawTokenKindChirho};

impl LexerChirho<'_> {
    /// The line markers met so far, in the order of the text, those inside comments and
    /// pragmas among them.
    pub fn markers_chirho(&self) -> &[MarkerChirho] {
        &self.markers_chirho
    }

    /// Why the error token that starts at a byte is one, when it stands for text GHC's
    /// lexer reads and this one does not yet. `None` for text no lexer reads.
    pub fn unread_reason_chirho(&self, start_chirho: usize) -> Option<&'static str> {
        self.unread_chirho
            .iter()
            .find(|(at_chirho, _)| *at_chirho == start_chirho)
            .map(|(_, reason_chirho)| *reason_chirho)
    }

    /// Alex's `^`: the byte before this one is a line end, or there is none.
    pub(super) fn at_line_start_chirho(&self, at_chirho: usize) -> bool {
        at_chirho == 0 || self.bytes_chirho[at_chirho - 1] == b'\n'
    }

    /// The end of the line a byte is in: its line end, or the end of the text.
    fn line_end_chirho(&self, at_chirho: usize) -> usize {
        self.source_chirho[at_chirho..]
            .find('\n')
            .map_or(self.bytes_chirho.len(), |length_chirho| {
                at_chirho + length_chirho
            })
    }

    /// An error token from `start_chirho` to where the lexer stands, with the reason kept
    /// when GHC would have read the text.
    fn fault_token_chirho(
        &mut self,
        fault_chirho: MarkerFaultChirho,
        start_chirho: usize,
    ) -> RawTokenChirho {
        if let MarkerFaultChirho::UnreadChirho(unread_chirho) = fault_chirho {
            self.unread_chirho
                .push((start_chirho, unread_chirho.reason_chirho));
        }
        self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho)
    }

    /// What GHC's lexer reads at the start of a line before any token: a line marker, or a
    /// `#pragma` or `#!` line it passes over. `None` when the line starts like any other.
    // workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho (in the lexer)
    pub(super) fn lex_line_start_chirho(&mut self, start_chirho: usize) -> Option<RawTokenChirho> {
        match line_start_chirho(self.source_chirho, start_chirho, self.block_opens_chirho) {
            Ok(LineStartChirho::PlainChirho) => None,
            Ok(LineStartChirho::MarkerChirho(marker_chirho)) => {
                self.pos_chirho = marker_chirho.end_chirho;
                self.markers_chirho.push(marker_chirho);
                Some(self.make_token_chirho(RawTokenKindChirho::LineMarkerChirho, start_chirho))
            }
            Ok(LineStartChirho::SkippedChirho { end_chirho }) => {
                // The line end stays outside the token, as it does for a comment.
                self.pos_chirho = end_chirho - 1;
                Some(self.make_token_chirho(RawTokenKindChirho::LineCommentChirho, start_chirho))
            }
            Err(fault_chirho) => {
                // GHC stops at a marker it cannot read. The token takes the line, so the
                // rest of the text can still be looked at.
                self.pos_chirho = self.line_end_chirho(start_chirho);
                Some(self.fault_token_chirho(fault_chirho, start_chirho))
            }
        }
    }

    /// Whether the blank at a byte opens a line the lexer passes over: `#!` behind one
    /// space, in the first column.
    pub(super) fn passes_over_line_chirho(&self, at_chirho: usize) -> bool {
        self.line_rules_chirho
            && self.bytes_chirho[at_chirho] == b' '
            && self.bytes_chirho[at_chirho + 1..].starts_with(b"#!")
            && self.at_line_start_chirho(at_chirho)
            && matches!(
                line_start_chirho(self.source_chirho, at_chirho, self.block_opens_chirho),
                Ok(LineStartChirho::SkippedChirho { .. })
            )
    }

    /// Inside a block comment or pragma, at a line end with a `#` behind it: reads a line
    /// marker there and moves to its end. An error names a marker GHC reads and this
    /// lexer does not yet, behind which the end of the block is not known.
    pub(super) fn marker_in_block_chirho(&mut self) -> Result<bool, &'static str> {
        match line_start_chirho(self.source_chirho, self.pos_chirho + 1, false) {
            Ok(LineStartChirho::MarkerChirho(marker_chirho)) => {
                self.pos_chirho = marker_chirho.end_chirho;
                self.markers_chirho.push(marker_chirho);
                Ok(true)
            }
            Err(MarkerFaultChirho::UnreadChirho(unread_chirho)) => Err(unread_chirho.reason_chirho),
            Ok(_) | Err(MarkerFaultChirho::BrokenChirho) => Ok(false),
        }
    }

    /// `{-# LINE 12 "file" #-}` at `start_chirho`. GHC's lexer takes it out of the token
    /// stream, and one it cannot read is an error there, where a pragma with a name it
    /// does not know is a comment. `None` for any other pragma.
    pub(super) fn lex_line_pragma_chirho(&mut self, start_chirho: usize) -> Option<RawTokenChirho> {
        let fault_chirho = match pragma_name_chirho(self.source_chirho, start_chirho + 3) {
            Ok(Some((name_chirho, after_name_chirho))) if name_chirho == "line" => {
                match line_pragma_chirho(self.source_chirho, after_name_chirho) {
                    Ok(marker_chirho) => {
                        self.pos_chirho = marker_chirho.end_chirho;
                        self.markers_chirho.push(marker_chirho);
                        return Some(self.make_token_chirho(
                            RawTokenKindChirho::LineMarkerChirho,
                            start_chirho,
                        ));
                    }
                    Err(fault_chirho) => fault_chirho,
                }
            }
            Ok(_) => return None,
            Err(unread_chirho) => MarkerFaultChirho::UnreadChirho(unread_chirho),
        };
        // The token ends where a pragma would, so the rest of the text can be looked at.
        let _ = self.scan_block_chirho(true);
        Some(self.fault_token_chirho(fault_chirho, start_chirho))
    }
}
