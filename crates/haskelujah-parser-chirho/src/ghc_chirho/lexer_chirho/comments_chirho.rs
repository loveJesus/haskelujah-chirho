// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Block comments, `nested_comment` of `Lexer.x`. A `#line` at the start of a line counts
//! inside a comment too.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (tokens and layout)

use crate::ghc_chirho::message_chirho::PResultChirho;
use crate::ghc_chirho::state_chirho::{LexStateChirho, PStateChirho};
use crate::ghc_chirho::token_chirho::TokenChirho;

impl PStateChirho<'_> {
    /// Goes past the end of the comment whose opening has been read. Comments nest.
    pub(super) fn nested_comment_chirho(&mut self) -> PResultChirho<()> {
        let opening_chirho = self.last_start_chirho.offset_chirho;
        let mut depth_chirho = 1_usize;
        while depth_chirho > 0 {
            let offset_chirho = self.at_chirho.offset_chirho;
            let Some(character_chirho) = self.char_at_chirho(offset_chirho) else {
                return self.report_chirho(opening_chirho, offset_chirho, "comment without an end");
            };
            self.at_chirho.advance_chirho(character_chirho);
            let next_chirho = self.char_at_chirho(self.at_chirho.offset_chirho);
            match (character_chirho, next_chirho) {
                ('-', Some('}')) => {
                    self.at_chirho.advance_chirho('}');
                    depth_chirho -= 1;
                }
                ('{', Some('-')) => {
                    self.at_chirho.advance_chirho('-');
                    depth_chirho += 1;
                }
                ('\n', Some('#')) => self.nested_pragma_chirho()?,
                _ => {}
            }
        }
        Ok(())
    }

    /// `parseNestedPragma`: reads the line as the lexer reads one outside comments.
    fn nested_pragma_chirho(&mut self) -> PResultChirho<()> {
        self.in_nested_comment_chirho = true;
        self.push_state_chirho(LexStateChirho::BolChirho);
        let token_chirho = self.lex_token_chirho();
        self.pop_state_chirho();
        self.in_nested_comment_chirho = false;
        match token_chirho? {
            (_, TokenChirho::ITcommentLinePragChirho) => Ok(()),
            (span_chirho, _) => {
                self.lexical_error_chirho(span_chirho, "in a line pragma inside a comment")
            }
        }
    }
}
