// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Pragmas in the lexer: which words after `{-#` GHC knows, and the `LINE` and `COLUMN`
//! pragmas with `#line`, which move places. The lines and files these name are the business
//! of `haskelujah_flags::line_marker_chirho`; here they are only read past. A column does
//! matter here, since layout goes by it.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (tokens and layout)

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{InlineSpecChirho, RuleMatchInfoChirho};

use super::actions_chirho::ActionResultChirho;
use super::{BestChirho, RuleChirho};
use crate::ghc_chirho::character_chirho::{
    is_alphanumeric_chirho, is_graphic_chirho, is_pragma_char_chirho, is_white_chirho,
};
use crate::ghc_chirho::state_chirho::{LexStateChirho, PStateChirho};
use crate::ghc_chirho::token_chirho::TokenChirho;

/// What the word after `{-#` starts.
#[derive(Clone, Debug)]
pub(in crate::ghc_chirho) enum PragmaChirho {
    TokenChirho(TokenChirho),
    RulesChirho,
    LineChirho,
    ColumnChirho,
}

impl PStateChirho<'_> {
    /// The word from `offset_chirho` on, after white space: where it ends, and the word in
    /// GHC's spelling (`clean_pragma`).
    fn pragma_word_chirho(&self, offset_chirho: usize) -> Option<(usize, String)> {
        let start_chirho = self.run_chirho(offset_chirho, is_white_chirho);
        let end_chirho = self.run_chirho(start_chirho, is_pragma_char_chirho);
        if end_chirho == start_chirho {
            return None;
        }
        let word_chirho = self.source_chirho[start_chirho..end_chirho].to_lowercase();
        let word_chirho = match word_chirho.as_str() {
            "noinline" => "notinline".to_owned(),
            "specialise" => "specialize".to_owned(),
            "constructorlike" => "conlike".to_owned(),
            _ => word_chirho,
        };
        Some((end_chirho, word_chirho))
    }

    /// The end of a pragma word must not run on in a name character.
    fn pragma_word_ends_chirho(&self, end_chirho: usize) -> bool {
        !self
            .char_at_chirho(end_chirho)
            .is_some_and(|c_chirho| c_chirho == '_' || is_alphanumeric_chirho(c_chirho))
    }

    /// `{-# LINE`, which every start code knows.
    pub(super) fn rule_line_pragma_chirho(
        &self,
        best_chirho: &mut BestChirho,
        start_chirho: usize,
    ) {
        if let Some((end_chirho, word_chirho)) = self.pragma_word_chirho(start_chirho + 3)
            && word_chirho == "line"
            && self.pragma_word_ends_chirho(end_chirho)
        {
            best_chirho.offer_chirho(
                end_chirho,
                RuleChirho::PragmaChirho(PragmaChirho::LineChirho),
            );
        }
    }

    /// The other pragmas of code. One GHC does not know, and one that belongs to the top of
    /// a file, is a comment.
    pub(super) fn rules_pragma_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        if !self.starts_with_chirho(start_chirho, "{-#") {
            return;
        }
        let Some((first_end_chirho, first_chirho)) = self.pragma_word_chirho(start_chirho + 3)
        else {
            best_chirho.offer_chirho(start_chirho + 3, RuleChirho::NestedCommentChirho);
            return;
        };
        if self
            .char_at_chirho(first_end_chirho)
            .is_some_and(is_white_chirho)
            && let Some((second_end_chirho, second_chirho)) =
                self.pragma_word_chirho(first_end_chirho)
            && let Some(token_chirho) = two_word_pragma_chirho(&first_chirho, &second_chirho)
            && self.pragma_word_ends_chirho(second_end_chirho)
        {
            best_chirho.offer_chirho(
                second_end_chirho,
                RuleChirho::PragmaChirho(PragmaChirho::TokenChirho(token_chirho)),
            );
        }
        if let Some(pragma_chirho) = one_word_pragma_chirho(&first_chirho)
            && self.pragma_word_ends_chirho(first_end_chirho)
        {
            best_chirho.offer_chirho(first_end_chirho, RuleChirho::PragmaChirho(pragma_chirho));
        }
        best_chirho.offer_chirho(first_end_chirho, RuleChirho::NestedCommentChirho);
    }

    pub(super) fn pragma_chirho(
        &mut self,
        pragma_chirho: PragmaChirho,
        span_chirho: SpanChirho,
    ) -> ActionResultChirho {
        Ok(match pragma_chirho {
            PragmaChirho::TokenChirho(token_chirho) => Some((span_chirho, token_chirho)),
            PragmaChirho::RulesChirho => {
                self.in_rule_pragma_chirho = true;
                Some((span_chirho, TokenChirho::ITrulesPragChirho))
            }
            PragmaChirho::LineChirho => {
                self.push_state_chirho(LexStateChirho::LinePrag2Chirho);
                None
            }
            PragmaChirho::ColumnChirho => {
                self.push_state_chirho(LexStateChirho::ColumnPragChirho);
                None
            }
        })
    }

    /// `<line_prag1>`, `<line_prag1a>`, `<line_prag2>`, `<line_prag2a>` and `<column_prag>`.
    pub(super) fn rules_line_pragma_chirho(
        &self,
        best_chirho: &mut BestChirho,
        start_chirho: usize,
        state_chirho: LexStateChirho,
    ) {
        match state_chirho {
            LexStateChirho::LinePrag1Chirho => {
                if let Some(end_chirho) = self.line_and_file_chirho(start_chirho) {
                    best_chirho.offer_chirho(
                        end_chirho,
                        RuleChirho::LineOfPragmaChirho(LexStateChirho::LinePrag1aChirho),
                    );
                }
                best_chirho.offer_chirho(start_chirho, RuleChirho::FailLinePragmaChirho);
            }
            LexStateChirho::LinePrag1aChirho => best_chirho.offer_chirho(
                self.run_chirho(start_chirho, |c_chirho| c_chirho != '\n'),
                RuleChirho::PopLinePragmaChirho,
            ),
            LexStateChirho::LinePrag2Chirho => {
                if let Some(end_chirho) = self.line_and_file_chirho(start_chirho) {
                    best_chirho.offer_chirho(
                        end_chirho,
                        RuleChirho::LineOfPragmaChirho(LexStateChirho::LinePrag2aChirho),
                    );
                }
            }
            LexStateChirho::LinePrag2aChirho => {
                for closing_chirho in ["#-}", "-}"] {
                    if self.starts_with_chirho(start_chirho, closing_chirho) {
                        best_chirho.offer_chirho(
                            start_chirho + closing_chirho.len(),
                            RuleChirho::PopChirho,
                        );
                    }
                }
            }
            _ => {
                if let Some(digits_chirho) = self.digits_chirho(start_chirho, 10) {
                    let end_chirho = self.run_chirho(digits_chirho, is_white_chirho);
                    if self.starts_with_chirho(end_chirho, "#-}") {
                        best_chirho.offer_chirho(end_chirho + 3, RuleChirho::ColumnOfPragmaChirho);
                    }
                }
            }
        }
    }

    /// `@decimal $white_no_nl+ \" [$graphic \ ]* \"`: as far as the last quotation mark of
    /// the line that only graphic characters and spaces stand before.
    fn line_and_file_chirho(&self, start_chirho: usize) -> Option<usize> {
        let digits_chirho = self.digits_chirho(start_chirho, 10)?;
        let quote_chirho = self.run_chirho(digits_chirho, Self::is_white_no_newline_chirho);
        if quote_chirho == digits_chirho || self.char_at_chirho(quote_chirho) != Some('"') {
            return None;
        }
        let end_chirho = self.run_chirho(quote_chirho + 1, |c_chirho| {
            c_chirho == ' ' || is_graphic_chirho(c_chirho)
        });
        let last_chirho = self.source_chirho[quote_chirho + 1..end_chirho].rfind('"')?;
        Some(quote_chirho + 1 + last_chirho + 1)
    }
}

/// `oneWordPrags`.
fn one_word_pragma_chirho(word_chirho: &str) -> Option<PragmaChirho> {
    use RuleMatchInfoChirho::FunLikeChirho;
    use TokenChirho::*;
    Some(PragmaChirho::TokenChirho(match word_chirho {
        "rules" => return Some(PragmaChirho::RulesChirho),
        "column" => return Some(PragmaChirho::ColumnChirho),
        "inline" => ITinlinePragChirho((InlineSpecChirho::InlineChirho, FunLikeChirho)),
        "inlinable" | "inlineable" => {
            ITinlinePragChirho((InlineSpecChirho::InlinableChirho, FunLikeChirho))
        }
        "notinline" => ITinlinePragChirho((InlineSpecChirho::NoInlineChirho, FunLikeChirho)),
        "opaque" => ITopaquePragChirho,
        "specialize" => ITspecPragChirho,
        "source" => ITsourcePragChirho,
        "warning" => ITwarningPragChirho,
        "deprecated" => ITdeprecatedPragChirho,
        "scc" => ITsccPragChirho,
        "unpack" => ITunpackPragChirho,
        "nounpack" => ITnounpackPragChirho,
        "ann" => ITannPragChirho,
        "minimal" => ITminimalPragChirho,
        "overlaps" => IToverlapsPragChirho,
        "overlappable" => IToverlappablePragChirho,
        "overlapping" => IToverlappingPragChirho,
        "incoherent" => ITincoherentPragChirho,
        "ctype" => ITctypeChirho,
        "complete" => ITcompletePragChirho,
        _ => return None,
    }))
}

/// `twoWordPrags`.
fn two_word_pragma_chirho(first_chirho: &str, second_chirho: &str) -> Option<TokenChirho> {
    use RuleMatchInfoChirho::ConLikeChirho;
    use TokenChirho::*;
    Some(match (first_chirho, second_chirho) {
        ("inline", "conlike") => {
            ITinlinePragChirho((InlineSpecChirho::InlineChirho, ConLikeChirho))
        }
        ("notinline", "conlike") => {
            ITinlinePragChirho((InlineSpecChirho::NoInlineChirho, ConLikeChirho))
        }
        ("specialize", "inline") => ITspecInlinePragChirho(true),
        ("specialize", "notinline") => ITspecInlinePragChirho(false),
        _ => return None,
    })
}
