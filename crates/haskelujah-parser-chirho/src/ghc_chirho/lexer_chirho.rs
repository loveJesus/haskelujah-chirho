// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC's lexer, `compiler/GHC/Parser/Lexer.x`, with its layout algorithm. The rules are the
//! ones of that file and keep its order: the longest match wins, and of two equally long
//! ones the rule that stands first. What a rule does once it has matched is in
//! [`actions_chirho`].
//!
//! Left out are the tokens tools ask for (comments, documentation), the warnings, and the
//! alternative layout rule.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (tokens and layout)

mod actions_chirho;
mod comments_chirho;
mod literals_chirho;
mod pragmas_chirho;
mod strings_chirho;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho as E;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::SymbolChirho;

use super::character_chirho::{
    is_alphanumeric_chirho, is_ascii_space_chirho, is_graphic_chirho, is_id_char_chirho,
    is_large_chirho, is_small_chirho, is_smart_quote_chirho, is_space_chirho,
    is_symbol_char_chirho, is_uni_graphic_chirho,
};
use super::message_chirho::PResultChirho;
use super::state_chirho::{LexStateChirho, PStateChirho};
use super::token_chirho::TokenChirho;

use literals_chirho::NumberChirho;
use pragmas_chirho::PragmaChirho;

/// What a rule does when it matches: the right-hand sides of the rules of `Lexer.x`.
#[derive(Clone, Debug)]
pub(super) enum RuleChirho {
    /// `;`.
    SkipChirho,
    LineCommentChirho,
    NestedCommentChirho,
    SmartQuoteChirho,
    BeginChirho(LexStateChirho),
    PopChirho,
    DoBolChirho,
    DoLayoutLeftChirho,
    HopefullyOpenBraceChirho,
    NewLayoutContextChirho {
        strict_chirho: bool,
        semicolons_chirho: bool,
        token_chirho: TokenChirho,
    },
    PragmaChirho(PragmaChirho),
    EndPragmaChirho,
    LineOfPragmaChirho(LexStateChirho),
    FailLinePragmaChirho,
    PopLinePragmaChirho,
    ColumnOfPragmaChirho,
    /// `token`, `special`.
    TokenChirho(TokenChirho),
    /// `layout_token`.
    LayoutTokenChirho(TokenChirho),
    OpenBraceChirho,
    CloseBraceChirho,
    QuasiQuoteChirho,
    ImplicitParameterChirho,
    LabelChirho,
    QuotedLabelChirho,
    QualifiedDoChirho {
        recursive_chirho: bool,
    },
    QualifiedNameChirho(fn((SymbolChirho, SymbolChirho)) -> TokenChirho),
    WordChirho,
    ConstructorChirho,
    OperatorChirho {
        constructor_chirho: bool,
    },
    NumberChirho(NumberChirho),
    StringChirho,
    MultilineStringChirho,
    CharacterChirho,
}

/// The longest match so far, with the rule that made it.
#[derive(Default)]
pub(super) struct BestChirho(Option<(usize, RuleChirho)>);

impl BestChirho {
    /// Rules are offered in the order of `Lexer.x`, so a later one must be longer.
    pub(super) fn offer_chirho(&mut self, end_chirho: usize, rule_chirho: RuleChirho) {
        if self
            .0
            .as_ref()
            .is_none_or(|(best_chirho, _)| end_chirho > *best_chirho)
        {
            self.0 = Some((end_chirho, rule_chirho));
        }
    }
}

impl PStateChirho<'_> {
    /// `lexToken`.
    pub fn lex_token_chirho(&mut self) -> PResultChirho<(SpanChirho, TokenChirho)> {
        loop {
            let start_chirho = self.at_chirho;
            let state_chirho = self
                .states_chirho
                .last()
                .copied()
                .unwrap_or(LexStateChirho::CodeChirho);
            let Some((end_chirho, rule_chirho)) = self.scan_chirho(state_chirho).0 else {
                self.last_start_chirho = start_chirho;
                self.last_end_chirho = start_chirho;
                if start_chirho.offset_chirho >= self.source_chirho.len() {
                    self.after_lambda_chirho = false;
                    return Ok((self.last_span_chirho(), TokenChirho::ITeofChirho));
                }
                return self.stuck_chirho();
            };
            self.advance_to_chirho(end_chirho);
            if matches!(rule_chirho, RuleChirho::SkipChirho) {
                continue;
            }
            self.last_start_chirho = start_chirho;
            self.last_end_chirho = self.at_chirho;
            if let Some((span_chirho, token_chirho)) = self.act_chirho(rule_chirho)? {
                self.after_lambda_chirho = matches!(token_chirho, TokenChirho::ITlamChirho);
                return Ok((span_chirho, token_chirho));
            }
        }
    }

    pub(super) fn char_at_chirho(&self, offset_chirho: usize) -> Option<char> {
        // Nearly every character is ASCII.
        match self.source_chirho.as_bytes().get(offset_chirho) {
            Some(byte_chirho) if byte_chirho.is_ascii() => Some(char::from(*byte_chirho)),
            Some(_) => self.source_chirho[offset_chirho..].chars().next(),
            None => None,
        }
    }

    pub(super) fn char_before_chirho(&self, offset_chirho: usize) -> char {
        self.source_chirho[..offset_chirho]
            .chars()
            .next_back()
            .unwrap_or('\n')
    }

    /// The end of the run of characters from `offset_chirho` that `accept_chirho` takes.
    pub(super) fn run_chirho(
        &self,
        offset_chirho: usize,
        accept_chirho: impl Fn(char) -> bool,
    ) -> usize {
        let mut end_chirho = offset_chirho;
        while let Some(character_chirho) = self.char_at_chirho(end_chirho) {
            if !accept_chirho(character_chirho) {
                break;
            }
            end_chirho += character_chirho.len_utf8();
        }
        end_chirho
    }

    pub(super) fn starts_with_chirho(&self, offset_chirho: usize, text_chirho: &str) -> bool {
        self.source_chirho.as_bytes()[offset_chirho..].starts_with(text_chirho.as_bytes())
    }

    /// `.*`.
    fn rest_of_line_chirho(&self, offset_chirho: usize) -> usize {
        self.run_chirho(offset_chirho, |c_chirho| c_chirho != '\n')
    }

    pub(super) fn advance_to_chirho(&mut self, end_chirho: usize) {
        while let Some(character_chirho) = self
            .char_at_chirho(self.at_chirho.offset_chirho)
            .filter(|_| self.at_chirho.offset_chirho < end_chirho)
        {
            self.at_chirho.advance_chirho(character_chirho);
        }
    }

    fn scan_chirho(&self, state_chirho: LexStateChirho) -> BestChirho {
        let mut best_chirho = BestChirho::default();
        let start_chirho = self.at_chirho.offset_chirho;
        self.rules_everywhere_chirho(&mut best_chirho, start_chirho);
        match state_chirho {
            LexStateChirho::CodeChirho => self.rules_code_chirho(&mut best_chirho, start_chirho),
            LexStateChirho::BolChirho => {
                self.rules_bol_chirho(&mut best_chirho, start_chirho);
                best_chirho.offer_chirho(start_chirho, RuleChirho::DoBolChirho);
            }
            LexStateChirho::LayoutChirho
            | LexStateChirho::LayoutDoChirho
            | LexStateChirho::LayoutIfChirho => {
                self.rules_layout_chirho(&mut best_chirho, start_chirho, state_chirho);
            }
            LexStateChirho::LayoutLeftChirho => {
                best_chirho.offer_chirho(start_chirho, RuleChirho::DoLayoutLeftChirho);
            }
            LexStateChirho::LinePrag1Chirho
            | LexStateChirho::LinePrag1aChirho
            | LexStateChirho::LinePrag2Chirho
            | LexStateChirho::LinePrag2aChirho
            | LexStateChirho::ColumnPragChirho => {
                self.rules_line_pragma_chirho(&mut best_chirho, start_chirho, state_chirho);
            }
        }
        best_chirho
    }

    /// The rules without a start code: white space, comments, smart quotes and the `LINE`
    /// pragma.
    fn rules_everywhere_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        let Some(first_chirho) = self.char_at_chirho(start_chirho) else {
            return;
        };
        let white_chirho = |c_chirho: char| {
            matches!(c_chirho, '\r' | '\x0c' | '\x0b') || is_space_chirho(c_chirho)
        };
        match first_chirho {
            '\t' => best_chirho.offer_chirho(start_chirho + 1, RuleChirho::SkipChirho),
            '{' if self.starts_with_chirho(start_chirho, "{-") => {
                if self.char_at_chirho(start_chirho + 2) == Some('#') {
                    self.rule_line_pragma_chirho(best_chirho, start_chirho);
                } else {
                    best_chirho.offer_chirho(start_chirho + 2, RuleChirho::NestedCommentChirho);
                }
            }
            '-' if self.starts_with_chirho(start_chirho, "--") => {
                let dashes_chirho = self.run_chirho(start_chirho, |c_chirho| c_chirho == '-');
                if self
                    .char_at_chirho(dashes_chirho)
                    .is_none_or(|c_chirho| !is_symbol_char_chirho(c_chirho))
                {
                    best_chirho.offer_chirho(
                        self.rest_of_line_chirho(dashes_chirho),
                        RuleChirho::LineCommentChirho,
                    );
                }
            }
            _ if white_chirho(first_chirho) => best_chirho.offer_chirho(
                self.run_chirho(start_chirho, white_chirho),
                RuleChirho::SkipChirho,
            ),
            _ if is_smart_quote_chirho(first_chirho) => best_chirho.offer_chirho(
                start_chirho + first_chirho.len_utf8(),
                RuleChirho::SmartQuoteChirho,
            ),
            _ => {}
        }
    }

    /// `<bol>`, but for its last rule.
    fn rules_bol_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        if self.char_at_chirho(start_chirho) == Some('\n') {
            best_chirho.offer_chirho(start_chirho + 1, RuleChirho::SkipChirho);
        }
        if self.char_before_chirho(start_chirho) != '\n' {
            return;
        }
        let whole_line_chirho = |best_chirho: &mut BestChirho| {
            let end_chirho = self.rest_of_line_chirho(start_chirho);
            if self.char_at_chirho(end_chirho) == Some('\n') {
                best_chirho.offer_chirho(end_chirho + 1, RuleChirho::SkipChirho);
            }
        };
        if self.starts_with_chirho(start_chirho, "#") {
            let marker_chirho = || RuleChirho::BeginChirho(LexStateChirho::LinePrag1Chirho);
            if self.starts_with_chirho(start_chirho, "#line") {
                best_chirho.offer_chirho(start_chirho + 5, marker_chirho());
            }
            let after_chirho = match self.char_at_chirho(start_chirho + 1) {
                Some(' ') => self.char_at_chirho(start_chirho + 2),
                other_chirho => other_chirho,
            };
            if after_chirho.is_some_and(|c_chirho| c_chirho.is_ascii_digit()) {
                best_chirho.offer_chirho(start_chirho + 1, marker_chirho());
            }
            if self.starts_with_chirho(start_chirho, "#pragma")
                || self.starts_with_chirho(start_chirho, "#!")
            {
                whole_line_chirho(best_chirho);
            }
        }
        if self.starts_with_chirho(start_chirho, " #!") {
            whole_line_chirho(best_chirho);
        }
    }

    /// `<layout>`, `<layout_do>` and `<layout_if>`.
    fn rules_layout_chirho(
        &self,
        best_chirho: &mut BestChirho,
        start_chirho: usize,
        state_chirho: LexStateChirho,
    ) {
        match self.char_at_chirho(start_chirho) {
            Some('{') if self.char_at_chirho(start_chirho + 1) != Some('-') => {
                best_chirho.offer_chirho(start_chirho + 1, RuleChirho::HopefullyOpenBraceChirho);
            }
            Some('\n') => best_chirho.offer_chirho(start_chirho + 1, RuleChirho::SkipChirho),
            Some('#') if self.char_before_chirho(start_chirho) == '\n' => {
                let end_chirho = if self.starts_with_chirho(start_chirho, "#line") {
                    start_chirho + 5
                } else {
                    start_chirho + 1
                };
                best_chirho.offer_chirho(
                    end_chirho,
                    RuleChirho::BeginChirho(LexStateChirho::LinePrag1Chirho),
                );
            }
            Some('|')
                if state_chirho == LexStateChirho::LayoutIfChirho
                    && self.not_followed_by_symbol_chirho(start_chirho + 1) =>
            {
                best_chirho.offer_chirho(
                    start_chirho + 1,
                    RuleChirho::NewLayoutContextChirho {
                        strict_chirho: true,
                        semicolons_chirho: false,
                        token_chirho: TokenChirho::ITvbarChirho,
                    },
                );
            }
            _ => {}
        }
        best_chirho.offer_chirho(
            start_chirho,
            if state_chirho == LexStateChirho::LayoutIfChirho {
                RuleChirho::PopChirho
            } else {
                RuleChirho::NewLayoutContextChirho {
                    strict_chirho: state_chirho == LexStateChirho::LayoutChirho,
                    semicolons_chirho: true,
                    token_chirho: TokenChirho::ITvocurlyChirho,
                }
            },
        );
    }

    /// `notFollowedBySymbol`.
    fn not_followed_by_symbol_chirho(&self, offset_chirho: usize) -> bool {
        !self
            .char_at_chirho(offset_chirho)
            .is_some_and(|c_chirho| "!#$%&*+./<=>?@\\^|-~".contains(c_chirho))
    }

    /// `<0>`, in the order of `Lexer.x`.
    fn rules_code_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        let Some(first_chirho) = self.char_at_chirho(start_chirho) else {
            return;
        };
        match first_chirho {
            '\n' => best_chirho.offer_chirho(
                start_chirho + 1,
                RuleChirho::BeginChirho(LexStateChirho::BolChirho),
            ),
            '{' | '}' | ',' | ';' | '`' | ')' | ']' => {
                self.rules_pragma_chirho(best_chirho, start_chirho);
                self.rules_brackets_chirho(best_chirho, start_chirho);
            }
            '(' => {
                if self.starts_with_chirho(start_chirho, "(|")
                    && self.on_chirho(E::ArrowsChirho)
                    && self.not_followed_by_symbol_chirho(start_chirho + 2)
                {
                    best_chirho.offer_chirho(
                        start_chirho + 2,
                        RuleChirho::TokenChirho(TokenChirho::IToparenbarChirho),
                    );
                }
                if self.starts_with_chirho(start_chirho, "(#") && self.unboxed_parens_chirho() {
                    best_chirho.offer_chirho(
                        start_chirho + 2,
                        RuleChirho::TokenChirho(TokenChirho::IToubxparenChirho),
                    );
                }
                self.rules_brackets_chirho(best_chirho, start_chirho);
            }
            '[' => {
                self.rules_quotes_chirho(best_chirho, start_chirho);
                self.rules_brackets_chirho(best_chirho, start_chirho);
            }
            '\'' => self.rules_character_chirho(best_chirho, start_chirho),
            '"' => self.rules_string_chirho(best_chirho, start_chirho),
            _ if is_uni_graphic_chirho(first_chirho) => {
                self.rules_unicode_brackets_chirho(best_chirho, start_chirho, first_chirho);
            }
            _ if is_symbol_char_chirho(first_chirho) => {
                self.rules_symbol_chirho(best_chirho, start_chirho, first_chirho);
            }
            _ => {
                self.rules_names_chirho(best_chirho, start_chirho);
                if first_chirho == '_' || first_chirho.is_ascii_digit() {
                    self.rules_number_chirho(best_chirho, start_chirho);
                }
            }
        }
    }

    /// The rules whose first character can start an operator.
    fn rules_symbol_chirho(
        &self,
        best_chirho: &mut BestChirho,
        start_chirho: usize,
        first_chirho: char,
    ) {
        let two_chirho = |text_chirho: &str| self.starts_with_chirho(start_chirho, text_chirho);
        let mut token_chirho = |length_chirho: usize, token_chirho: TokenChirho| {
            best_chirho.offer_chirho(
                start_chirho + length_chirho,
                RuleChirho::TokenChirho(token_chirho),
            );
        };
        match first_chirho {
            '|' => {
                if two_chirho("|]") {
                    token_chirho(2, TokenChirho::ITcloseQuoteChirho);
                }
                if two_chirho("||]") {
                    token_chirho(3, TokenChirho::ITcloseTExpQuoteChirho);
                }
                if two_chirho("|)") && self.on_chirho(E::ArrowsChirho) {
                    token_chirho(2, TokenChirho::ITcparenbarChirho);
                }
            }
            '#' => {
                if two_chirho("#-}") {
                    best_chirho.offer_chirho(start_chirho + 3, RuleChirho::EndPragmaChirho);
                } else if two_chirho("#)") && self.unboxed_parens_chirho() {
                    token_chirho(2, TokenChirho::ITcubxparenChirho);
                }
                if self.on_chirho(E::OverloadedLabelsChirho) {
                    let end_chirho = self.run_chirho(start_chirho + 1, is_id_char_chirho);
                    if end_chirho > start_chirho + 1 {
                        best_chirho.offer_chirho(end_chirho, RuleChirho::LabelChirho);
                    }
                    if two_chirho("#\"")
                        && let Ok(end_chirho) = self.string_end_chirho(start_chirho + 1)
                    {
                        best_chirho.offer_chirho(end_chirho, RuleChirho::QuotedLabelChirho);
                    }
                }
            }
            '?' if self.on_chirho(E::ImplicitParamsChirho) => {
                if self
                    .char_at_chirho(start_chirho + 1)
                    .is_some_and(is_small_chirho)
                {
                    best_chirho.offer_chirho(
                        self.run_chirho(start_chirho + 1, is_id_char_chirho),
                        RuleChirho::ImplicitParameterChirho,
                    );
                }
            }
            _ => {}
        }
        best_chirho.offer_chirho(
            self.run_chirho(start_chirho, is_symbol_char_chirho),
            RuleChirho::OperatorChirho {
                constructor_chirho: first_chirho == ':',
            },
        );
        if first_chirho == '-' {
            self.rules_number_chirho(best_chirho, start_chirho);
        }
    }

    fn unboxed_parens_chirho(&self) -> bool {
        self.on_chirho(E::UnboxedTuplesChirho) || self.on_chirho(E::UnboxedSumsChirho)
    }

    /// The Template Haskell brackets and quasi-quotes that start with `[`.
    fn rules_quotes_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        use TokenChirho::*;
        let mut fixed_chirho = |text_chirho: &str, rule_chirho: RuleChirho| {
            if self.starts_with_chirho(start_chirho, text_chirho) {
                best_chirho.offer_chirho(start_chirho + text_chirho.len(), rule_chirho);
            }
        };
        fixed_chirho("[|", RuleChirho::TokenChirho(ITopenExpQuoteChirho));
        fixed_chirho("[||", RuleChirho::TokenChirho(ITopenTExpQuoteChirho));
        if self.on_chirho(E::TemplateHaskellQuotesChirho) {
            fixed_chirho("[e|", RuleChirho::TokenChirho(ITopenExpQuoteChirho));
            fixed_chirho("[e||", RuleChirho::TokenChirho(ITopenTExpQuoteChirho));
            fixed_chirho("[p|", RuleChirho::TokenChirho(ITopenPatQuoteChirho));
            fixed_chirho("[d|", RuleChirho::LayoutTokenChirho(ITopenDecQuoteChirho));
            fixed_chirho("[t|", RuleChirho::TokenChirho(ITopenTypQuoteChirho));
        }
        if self.on_chirho(E::QuasiQuotesChirho) {
            let quoter_chirho = self.after_qualifier_chirho(start_chirho + 1);
            if self
                .char_at_chirho(quoter_chirho)
                .is_some_and(is_small_chirho)
            {
                let end_chirho = self.run_chirho(quoter_chirho, is_id_char_chirho);
                if self.char_at_chirho(end_chirho) == Some('|') {
                    best_chirho.offer_chirho(end_chirho + 1, RuleChirho::QuasiQuoteChirho);
                }
            }
        }
    }

    fn rules_unicode_brackets_chirho(
        &self,
        best_chirho: &mut BestChirho,
        start_chirho: usize,
        first_chirho: char,
    ) {
        if !self.on_chirho(E::UnicodeSyntaxChirho) {
            return;
        }
        let (extension_chirho, token_chirho) = match first_chirho {
            '⟦' => (
                E::TemplateHaskellQuotesChirho,
                TokenChirho::ITopenExpQuoteChirho,
            ),
            '⟧' => (
                E::TemplateHaskellQuotesChirho,
                TokenChirho::ITcloseQuoteChirho,
            ),
            '⦇' => (E::ArrowsChirho, TokenChirho::IToparenbarChirho),
            '⦈' => (E::ArrowsChirho, TokenChirho::ITcparenbarChirho),
            _ => return,
        };
        if self.on_chirho(extension_chirho) {
            best_chirho.offer_chirho(
                start_chirho + first_chirho.len_utf8(),
                RuleChirho::TokenChirho(token_chirho),
            );
        }
    }

    fn rules_brackets_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        use TokenChirho::*;
        let rule_chirho = match self.char_at_chirho(start_chirho) {
            Some('(') => RuleChirho::TokenChirho(IToparenChirho),
            Some(')') => RuleChirho::TokenChirho(ITcparenChirho),
            Some('[') => RuleChirho::TokenChirho(ITobrackChirho),
            Some(']') => RuleChirho::TokenChirho(ITcbrackChirho),
            Some(',') => RuleChirho::TokenChirho(ITcommaChirho),
            Some(';') => RuleChirho::TokenChirho(ITsemiChirho),
            Some('`') => RuleChirho::TokenChirho(ITbackquoteChirho),
            Some('{') => RuleChirho::OpenBraceChirho,
            Some('}') => RuleChirho::CloseBraceChirho,
            _ => return,
        };
        best_chirho.offer_chirho(start_chirho + 1, rule_chirho);
    }

    /// `(@conid \.)+`, as far as it goes: the offset after the last dot.
    fn after_qualifier_chirho(&self, start_chirho: usize) -> usize {
        let mut offset_chirho = start_chirho;
        while self
            .char_at_chirho(offset_chirho)
            .is_some_and(is_large_chirho)
        {
            let end_chirho = self.run_chirho(offset_chirho, is_id_char_chirho);
            if self.char_at_chirho(end_chirho) != Some('.') {
                break;
            }
            offset_chirho = end_chirho + 1;
        }
        offset_chirho
    }

    /// Variables, constructors and qualified operators.
    fn rules_names_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        use TokenChirho::*;
        let Some(first_chirho) = self.char_at_chirho(start_chirho) else {
            return;
        };
        let hashes_chirho = |end_chirho: usize| {
            if self.on_chirho(E::MagicHashChirho) {
                self.run_chirho(end_chirho, |c_chirho| c_chirho == '#')
            } else {
                end_chirho
            }
        };
        if is_small_chirho(first_chirho) {
            let end_chirho = self.run_chirho(start_chirho, is_id_char_chirho);
            best_chirho.offer_chirho(hashes_chirho(end_chirho), RuleChirho::WordChirho);
            return;
        }
        if !is_large_chirho(first_chirho) {
            return;
        }
        // Each longer qualifier gives a longer match, so the shorter ones need no offer
        // unless nothing can follow the last dot.
        let name_chirho = self.after_qualifier_chirho(start_chirho);
        let qualified_chirho = name_chirho > start_chirho;
        match self.char_at_chirho(name_chirho) {
            Some(c_chirho) if qualified_chirho && is_small_chirho(c_chirho) => {
                let end_chirho = self.run_chirho(name_chirho, is_id_char_chirho);
                match &self.source_chirho[name_chirho..end_chirho] {
                    "do" => best_chirho.offer_chirho(
                        end_chirho,
                        RuleChirho::QualifiedDoChirho {
                            recursive_chirho: false,
                        },
                    ),
                    "mdo" if self.on_chirho(E::RecursiveDoChirho) => best_chirho.offer_chirho(
                        end_chirho,
                        RuleChirho::QualifiedDoChirho {
                            recursive_chirho: true,
                        },
                    ),
                    _ => {}
                }
                best_chirho.offer_chirho(
                    hashes_chirho(end_chirho),
                    RuleChirho::QualifiedNameChirho(ITqvaridChirho),
                );
            }
            Some(c_chirho) if is_large_chirho(c_chirho) => {
                let end_chirho = hashes_chirho(self.run_chirho(name_chirho, is_id_char_chirho));
                best_chirho.offer_chirho(
                    end_chirho,
                    if qualified_chirho {
                        RuleChirho::QualifiedNameChirho(ITqconidChirho)
                    } else {
                        RuleChirho::ConstructorChirho
                    },
                );
            }
            Some(c_chirho) if qualified_chirho && is_symbol_char_chirho(c_chirho) => {
                best_chirho.offer_chirho(
                    self.run_chirho(name_chirho, is_symbol_char_chirho),
                    RuleChirho::QualifiedNameChirho(if c_chirho == ':' {
                        ITqconsymChirho
                    } else {
                        ITqvarsymChirho
                    }),
                );
            }
            _ => {
                // The last dot belongs to nothing: the name ends before it.
                let end_chirho = name_chirho - 1;
                let before_chirho = self.source_chirho[start_chirho..end_chirho].contains('.');
                best_chirho.offer_chirho(
                    end_chirho,
                    if before_chirho {
                        RuleChirho::QualifiedNameChirho(ITqconidChirho)
                    } else {
                        RuleChirho::ConstructorChirho
                    },
                );
            }
        }
    }

    /// `followedByOpeningToken`.
    pub(super) fn followed_by_opening_chirho(&self, offset_chirho: usize) -> bool {
        match self.char_at_chirho(offset_chirho) {
            None => false,
            Some('{') => self.char_at_chirho(offset_chirho + 1) != Some('-'),
            Some('(' | '[' | '"' | '\'' | '_' | '⟦' | '⦇') => true,
            Some(c_chirho) => is_alphanumeric_chirho(c_chirho),
        }
    }

    /// `precededByClosingToken`.
    pub(super) fn preceded_by_closing_chirho(&self, offset_chirho: usize) -> bool {
        match self.char_before_chirho(offset_chirho) {
            '}' => self.char_before_chirho(offset_chirho - 1) != '-',
            ')' | ']' | '"' | '\'' | '_' | '⟧' | '⦈' => true,
            c_chirho => is_alphanumeric_chirho(c_chirho),
        }
    }

    /// The rules that start with a single quote.
    fn rules_character_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        if let Some(end_chirho) = self.character_end_chirho(start_chirho) {
            let hash_chirho =
                self.on_chirho(E::MagicHashChirho) && self.char_at_chirho(end_chirho) == Some('#');
            best_chirho.offer_chirho(
                end_chirho + usize::from(hash_chirho),
                RuleChirho::CharacterChirho,
            );
        }
        if self.char_at_chirho(start_chirho + 1) == Some('\\')
            && let Some(quote_chirho) = self
                .char_at_chirho(start_chirho + 2)
                .filter(|c_chirho| is_smart_quote_chirho(*c_chirho))
        {
            best_chirho.offer_chirho(
                start_chirho + 2 + quote_chirho.len_utf8(),
                RuleChirho::SmartQuoteChirho,
            );
        }
        if self.char_at_chirho(start_chirho + 1) == Some('\'') {
            best_chirho.offer_chirho(
                start_chirho + 2,
                RuleChirho::TokenChirho(TokenChirho::ITtyQuoteChirho),
            );
        }
        if self
            .char_at_chirho(start_chirho + 1)
            .is_some_and(|c_chirho| {
                c_chirho == ' ' || (c_chirho != '\\' && is_graphic_chirho(c_chirho))
            })
        {
            best_chirho.offer_chirho(
                start_chirho + 1,
                RuleChirho::TokenChirho(TokenChirho::ITsimpleQuoteChirho),
            );
        }
    }

    /// The rules that start with a double quote.
    fn rules_string_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        if self.on_chirho(E::MultilineStringsChirho)
            && self.starts_with_chirho(start_chirho, "\"\"\"")
        {
            best_chirho.offer_chirho(start_chirho + 3, RuleChirho::MultilineStringChirho);
        }
        match self.string_end_chirho(start_chirho) {
            Ok(end_chirho) => {
                let hash_chirho = self.on_chirho(E::MagicHashChirho)
                    && self.char_at_chirho(end_chirho) == Some('#');
                best_chirho.offer_chirho(
                    end_chirho + usize::from(hash_chirho),
                    RuleChirho::StringChirho,
                );
            }
            Err(stopped_chirho) => {
                // A string that a typographic quotation mark was meant to end.
                let text_chirho =
                    &self.source_chirho[start_chirho..stopped_chirho.quote_limit_chirho];
                if let Some((index_chirho, quote_chirho)) = text_chirho
                    .char_indices()
                    .rev()
                    .find(|(_, c_chirho)| is_smart_quote_chirho(*c_chirho))
                {
                    best_chirho.offer_chirho(
                        start_chirho + index_chirho + quote_chirho.len_utf8(),
                        RuleChirho::SmartQuoteChirho,
                    );
                }
            }
        }
    }

    /// Whether white space without a newline stands here: `$white_no_nl`.
    pub(super) fn is_white_no_newline_chirho(c_chirho: char) -> bool {
        c_chirho != '\n' && (is_ascii_space_chirho(c_chirho) || is_space_chirho(c_chirho))
    }
}
