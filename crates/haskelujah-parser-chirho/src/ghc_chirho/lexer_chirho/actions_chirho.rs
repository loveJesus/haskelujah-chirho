// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What each rule of the lexer does: the actions of `Lexer.x`. An action gives a token, or
//! nothing when the lexer is to look again from where it now stands.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (tokens and layout)

use std::cmp::Ordering;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho as E;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::SymbolChirho;

use super::RuleChirho;
use crate::ghc_chirho::character_chirho::{is_id_char_chirho, is_large_chirho};
use crate::ghc_chirho::message_chirho::{PResultChirho, PsErrorChirho};
use crate::ghc_chirho::state_chirho::{LayoutContextChirho, LexStateChirho, PStateChirho};
use crate::ghc_chirho::token_chirho::{QuasiQuoteChirho, ReservedChirho, TokenChirho};

pub(super) type ActionResultChirho = PResultChirho<Option<(SpanChirho, TokenChirho)>>;

impl PStateChirho<'_> {
    pub(super) fn act_chirho(&mut self, rule_chirho: RuleChirho) -> ActionResultChirho {
        use TokenChirho::*;
        let source_chirho = self.source_chirho;
        let start_chirho = self.last_start_chirho.offset_chirho;
        let text_chirho = &source_chirho[start_chirho..self.last_end_chirho.offset_chirho];
        let span_chirho = self.last_span_chirho();
        let token_chirho = match rule_chirho {
            RuleChirho::SkipChirho | RuleChirho::LineCommentChirho => return Ok(None),
            RuleChirho::NestedCommentChirho => {
                self.nested_comment_chirho()?;
                return Ok(None);
            }
            RuleChirho::SmartQuoteChirho => {
                return self.fatal_chirho(
                    self.span_chirho(start_chirho, start_chirho),
                    PsErrorChirho::PsErrUnicodeCharLooksLikeChirho,
                );
            }
            RuleChirho::BeginChirho(state_chirho) => {
                self.push_state_chirho(state_chirho);
                return Ok(None);
            }
            RuleChirho::PopChirho => {
                self.pop_state_chirho();
                return Ok(None);
            }
            RuleChirho::DoBolChirho => return self.do_bol_chirho(span_chirho),
            RuleChirho::DoLayoutLeftChirho => {
                self.pop_state_chirho();
                self.push_state_chirho(LexStateChirho::BolChirho);
                ITvccurlyChirho
            }
            RuleChirho::HopefullyOpenBraceChirho => {
                let allowed_chirho = self.on_chirho(E::RelaxedLayoutChirho)
                    || match self.context_chirho() {
                        Some(LayoutContextChirho::LayoutChirho { column_chirho, .. }) => {
                            column_chirho < self.at_chirho.column_chirho
                        }
                        _ => true,
                    };
                if !allowed_chirho {
                    return self.fatal_chirho(span_chirho, PsErrorChirho::PsErrMissingBlockChirho);
                }
                self.pop_state_chirho();
                self.push_context_chirho(LayoutContextChirho::NoLayoutChirho);
                ITocurlyChirho
            }
            RuleChirho::NewLayoutContextChirho {
                strict_chirho,
                semicolons_chirho,
                token_chirho,
            } => {
                self.new_layout_context_chirho(strict_chirho, semicolons_chirho, text_chirho.len());
                token_chirho
            }
            RuleChirho::PragmaChirho(pragma_chirho) => {
                return self.pragma_chirho(pragma_chirho, span_chirho);
            }
            RuleChirho::EndPragmaChirho => {
                self.in_rule_pragma_chirho = false;
                ITclosePragChirho
            }
            RuleChirho::LineOfPragmaChirho(state_chirho) => {
                self.pop_state_chirho();
                self.push_state_chirho(state_chirho);
                return Ok(None);
            }
            RuleChirho::FailLinePragmaChirho => {
                if !self.in_nested_comment_chirho {
                    let at_chirho = self.at_chirho.offset_chirho;
                    return self.report_chirho(at_chirho, at_chirho, "lexical error in a pragma");
                }
                ITcommentLinePragChirho
            }
            RuleChirho::PopLinePragmaChirho => {
                if !self.in_nested_comment_chirho {
                    self.pop_state_chirho();
                    return Ok(None);
                }
                ITcommentLinePragChirho
            }
            RuleChirho::ColumnOfPragmaChirho => {
                let digits_chirho = text_chirho
                    .split(|c_chirho: char| !c_chirho.is_ascii_digit() && c_chirho != '_')
                    .next()
                    .unwrap_or_default();
                match digits_chirho.replace('_', "").parse() {
                    Ok(column_chirho) => self.at_chirho.column_chirho = column_chirho,
                    Err(_) => return self.lexical_error_chirho(span_chirho, "in a column pragma"),
                }
                self.pop_state_chirho();
                return Ok(None);
            }
            RuleChirho::TokenChirho(token_chirho) => token_chirho,
            RuleChirho::LayoutTokenChirho(token_chirho) => {
                self.push_state_chirho(LexStateChirho::LayoutChirho);
                token_chirho
            }
            RuleChirho::OpenBraceChirho => {
                self.push_context_chirho(LayoutContextChirho::NoLayoutChirho);
                ITocurlyChirho
            }
            RuleChirho::CloseBraceChirho => {
                self.pop_context_chirho()?;
                ITccurlyChirho
            }
            RuleChirho::QuasiQuoteChirho => return self.quasi_quote_chirho(text_chirho),
            RuleChirho::ImplicitParameterChirho => {
                ITdupipvaridChirho(SymbolChirho::new_chirho(&text_chirho[1..]))
            }
            RuleChirho::LabelChirho => ITlabelvaridChirho((&text_chirho[1..]).into()),
            RuleChirho::QuotedLabelChirho => {
                let codes_chirho = self.string_codes_chirho(
                    start_chirho + 2,
                    &text_chirho[2..text_chirho.len() - 1],
                )?;
                ITlabelvaridChirho(codes_chirho.into())
            }
            RuleChirho::QualifiedDoChirho { recursive_chirho } => {
                let module_chirho = Some(split_qualified_chirho(text_chirho).0);
                let token_chirho = if recursive_chirho {
                    ITmdoChirho(module_chirho)
                } else {
                    ITdoChirho(module_chirho)
                };
                self.maybe_layout_chirho(&token_chirho);
                token_chirho
            }
            RuleChirho::QualifiedNameChirho(make_chirho) => {
                make_chirho(split_qualified_chirho(text_chirho))
            }
            RuleChirho::WordChirho => self.word_chirho(text_chirho, span_chirho),
            RuleChirho::ConstructorChirho => ITconidChirho(text_chirho.into()),
            RuleChirho::OperatorChirho { constructor_chirho } => {
                self.operator_chirho(text_chirho, constructor_chirho)?
            }
            RuleChirho::NumberChirho(number_chirho) => {
                self.number_chirho(number_chirho, text_chirho, span_chirho)?
            }
            RuleChirho::StringChirho => self.string_chirho(text_chirho, span_chirho)?,
            RuleChirho::MultilineStringChirho => return self.multiline_string_chirho(),
            RuleChirho::CharacterChirho => self.character_chirho(text_chirho, span_chirho)?,
        };
        Ok(Some((span_chirho, token_chirho)))
    }

    /// `do_bol`: the first token of a line closes blocks, or starts the next item of one.
    fn do_bol_chirho(&mut self, span_chirho: SpanChirho) -> ActionResultChirho {
        if self.in_nested_comment_chirho {
            return Ok(Some((span_chirho, TokenChirho::ITcommentLinePragChirho)));
        }
        let (order_chirho, semicolons_chirho) = match self.context_chirho() {
            Some(LayoutContextChirho::LayoutChirho {
                column_chirho,
                semicolons_chirho,
            }) => (
                self.last_start_chirho.column_chirho.cmp(&column_chirho),
                semicolons_chirho,
            ),
            _ => (Ordering::Greater, false),
        };
        if order_chirho == Ordering::Less {
            self.pop_context_chirho()?;
            return Ok(Some((span_chirho, TokenChirho::ITvccurlyChirho)));
        }
        self.pop_state_chirho();
        Ok((order_chirho == Ordering::Equal && semicolons_chirho)
            .then_some((span_chirho, TokenChirho::ITsemiChirho)))
    }

    /// `new_layout_context`: the block begins where the next token stands. When that is
    /// left of the block around it, the block is empty.
    fn new_layout_context_chirho(
        &mut self,
        strict_chirho: bool,
        semicolons_chirho: bool,
        length_chirho: usize,
    ) {
        self.pop_state_chirho();
        let column_chirho =
            self.at_chirho.column_chirho - i64::try_from(length_chirho).unwrap_or_default();
        let strict_chirho = strict_chirho || !self.on_chirho(E::NondecreasingIndentationChirho);
        let empty_chirho = match self.context_chirho() {
            Some(LayoutContextChirho::LayoutChirho {
                column_chirho: outer_chirho,
                ..
            }) => {
                if strict_chirho {
                    outer_chirho >= column_chirho
                } else {
                    outer_chirho > column_chirho
                }
            }
            _ => false,
        };
        if empty_chirho {
            self.push_state_chirho(LexStateChirho::LayoutLeftChirho);
        } else {
            self.push_context_chirho(LayoutContextChirho::LayoutChirho {
                column_chirho,
                semicolons_chirho,
            });
        }
    }

    /// `varid`.
    fn word_chirho(&mut self, text_chirho: &str, span_chirho: SpanChirho) -> TokenChirho {
        use TokenChirho::*;
        let token_chirho = match self
            .reserved_chirho(|words_chirho| words_chirho.word_chirho(text_chirho))
        {
            Some(ITcaseChirho) if self.after_lambda_chirho => {
                if !self.on_chirho(E::LambdaCaseChirho) {
                    self.error_chirho(span_chirho, PsErrorChirho::PsErrLambdaCaseChirho);
                }
                ITlcaseChirho
            }
            Some(ITlcasesChirho) if !self.after_lambda_chirho => ITvaridChirho(text_chirho.into()),
            Some(reserved_chirho) => reserved_chirho,
            None => ITvaridChirho(text_chirho.into()),
        };
        self.maybe_layout_chirho(&token_chirho);
        token_chirho
    }

    fn reserved_chirho<T>(&self, look_chirho: impl FnOnce(&ReservedChirho<'_>) -> T) -> T {
        look_chirho(&ReservedChirho {
            on_chirho: &|extension_chirho| self.on_chirho(extension_chirho),
            safe_imports_chirho: self.safe_imports_chirho(),
        })
    }

    /// `varsym` and `consym`: what an operator means depends on the space around it.
    fn operator_chirho(
        &mut self,
        text_chirho: &str,
        constructor_chirho: bool,
    ) -> PResultChirho<TokenChirho> {
        use TokenChirho::*;
        if let Some(reserved_chirho) =
            self.reserved_chirho(|words_chirho| words_chirho.symbol_chirho(text_chirho))
        {
            return Ok(reserved_chirho);
        }
        if constructor_chirho {
            return Ok(ITconsymChirho(text_chirho.into()));
        }
        let closed_before_chirho =
            self.preceded_by_closing_chirho(self.last_start_chirho.offset_chirho);
        let opened_after_chirho =
            self.followed_by_opening_chirho(self.last_end_chirho.offset_chirho);
        Ok(
            match (closed_before_chirho, opened_after_chirho, text_chirho) {
                // A prefix occurrence.
                (false, true, "@") => ITtypeAppChirho,
                (false, true, "%") if self.on_chirho(E::LinearTypesChirho) => ITpercentChirho,
                (false, true, "$") if self.on_chirho(E::TemplateHaskellQuotesChirho) => {
                    ITdollarChirho
                }
                (false, true, "$$") if self.on_chirho(E::TemplateHaskellQuotesChirho) => {
                    ITdollardollarChirho
                }
                (false, true, "-") => ITprefixminusChirho,
                (false, true, ".") if self.on_chirho(E::OverloadedRecordDotChirho) => {
                    ITprojChirho(true)
                }
                (false, true, "!") => ITbangChirho,
                (false, true, "~") => ITtildeChirho,
                // A suffix occurrence.
                (true, false, "@") => {
                    // `errSuffixAt` has the spaces after it in the place.
                    let start_chirho = self.last_start_chirho.offset_chirho;
                    let end_chirho =
                        self.run_chirho(self.at_chirho.offset_chirho, |c_chirho| c_chirho == ' ');
                    return self.fatal_chirho(
                        self.span_chirho(start_chirho, end_chirho),
                        PsErrorChirho::PsErrSuffixATChirho,
                    );
                }
                // A tight infix occurrence.
                (true, true, "@") => ITatChirho,
                (true, true, ".") if self.on_chirho(E::OverloadedRecordDotChirho) => {
                    ITprojChirho(false)
                }
                (_, _, ".") => ITdotChirho,
                _ => ITvarsymChirho(text_chirho.into()),
            },
        )
    }

    /// `lex_quasiquote_tok` and `lex_qquasiquote_tok`: the text up to `|]` is taken as it is.
    fn quasi_quote_chirho(&mut self, text_chirho: &str) -> ActionResultChirho {
        let start_chirho = self.last_start_chirho.offset_chirho;
        let quoted_chirho = self.at_chirho.offset_chirho;
        let Some(length_chirho) = self.source_chirho[quoted_chirho..].find("|]") else {
            return self.lexical_error_chirho(
                self.span_chirho(quoted_chirho, self.source_chirho.len()),
                "in a quasi-quotation without an end",
            );
        };
        let end_chirho = quoted_chirho + length_chirho;
        self.advance_to_chirho(end_chirho + 2);
        let name_chirho = &text_chirho[1..text_chirho.len() - 1];
        let (module_chirho, quoter_chirho) = if name_chirho.contains('.') {
            let (module_chirho, quoter_chirho) = split_qualified_chirho(name_chirho);
            (Some(module_chirho), quoter_chirho)
        } else {
            (None, name_chirho.into())
        };
        let qualified_chirho = module_chirho.is_some();
        let quote_chirho = QuasiQuoteChirho {
            module_chirho,
            quoter_chirho,
            quoter_span_chirho: self
                .span_chirho(start_chirho + 1, start_chirho + 1 + name_chirho.len()),
            text_chirho: self.source_chirho[quoted_chirho..end_chirho].into(),
            text_span_chirho: self.span_chirho(quoted_chirho, end_chirho + 2),
        };
        Ok(Some((
            self.span_chirho(start_chirho, end_chirho + 2),
            if qualified_chirho {
                TokenChirho::ITqQuasiQuoteChirho(quote_chirho)
            } else {
                TokenChirho::ITquasiQuoteChirho(quote_chirho)
            },
        )))
    }

    pub(super) fn lexical_error_chirho<T>(
        &mut self,
        span_chirho: SpanChirho,
        detail_chirho: &str,
    ) -> PResultChirho<T> {
        self.fatal_about_chirho(span_chirho, PsErrorChirho::PsErrLexerChirho, detail_chirho)
    }

    /// No rule matches here: `AlexError`.
    pub(super) fn stuck_chirho<T>(&mut self) -> PResultChirho<T> {
        let start_chirho = self.at_chirho.offset_chirho;
        self.report_chirho(
            start_chirho,
            self.literal_stuck_chirho(start_chirho),
            "lexical error",
        )
    }

    /// `reportLexError`: something began at one character and could not go on at another.
    pub(super) fn report_chirho<T>(
        &mut self,
        start_chirho: usize,
        stuck_chirho: usize,
        what_chirho: &str,
    ) -> PResultChirho<T> {
        let (start_chirho, where_chirho) = match self.char_at_chirho(stuck_chirho) {
            None => (start_chirho, "at end of input".to_owned()),
            Some('\0') => (
                stuck_chirho,
                "at a byte that is no part of a character".to_owned(),
            ),
            Some(character_chirho) => (start_chirho, format!("at character {character_chirho:?}")),
        };
        self.lexical_error_chirho(
            self.span_chirho(start_chirho, stuck_chirho),
            &format!("{what_chirho} {where_chirho}"),
        )
    }
}

/// `splitQualName`: `A.B.c` is `c` of `A.B`.
fn split_qualified_chirho(text_chirho: &str) -> (SymbolChirho, SymbolChirho) {
    let mut name_chirho = 0;
    loop {
        let rest_chirho = &text_chirho[name_chirho..];
        if !rest_chirho.chars().next().is_some_and(is_large_chirho) {
            break;
        }
        let length_chirho = rest_chirho
            .find(|c_chirho| !is_id_char_chirho(c_chirho))
            .unwrap_or(rest_chirho.len());
        let next_chirho = name_chirho + length_chirho + 1;
        if !rest_chirho[length_chirho..].starts_with('.') || next_chirho >= text_chirho.len() {
            break;
        }
        name_chirho = next_chirho;
    }
    (
        text_chirho[..name_chirho.saturating_sub(1)].into(),
        text_chirho[name_chirho..].into(),
    )
}
