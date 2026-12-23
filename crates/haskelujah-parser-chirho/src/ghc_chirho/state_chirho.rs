// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the lexer and the grammar's actions share: GHC's `PState` and the operations of
//! its `P` monad (`compiler/GHC/Parser/Lexer.x`). An action is a function that takes the
//! state by `&mut` and may fail.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (parser state)

use haskelujah_flags_chirho::extension_chirho::{ExtensionChirho, ExtensionSetChirho};
use haskelujah_span_chirho::{ByteOffsetChirho, FileIdChirho, SpanChirho};

use super::message_chirho::{PResultChirho, ParseFailedChirho, PsErrorChirho, PsMessageChirho};
use super::token_chirho::TokenChirho;

/// Where the lexer is. The column is what layout goes by. A `COLUMN` pragma changes it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlaceChirho {
    pub offset_chirho: usize,
    pub column_chirho: i64,
}

impl PlaceChirho {
    pub const START_CHIRHO: Self = Self {
        offset_chirho: 0,
        column_chirho: 1,
    };

    /// `advanceSrcLoc`.
    pub fn advance_chirho(&mut self, character_chirho: char) {
        self.offset_chirho += character_chirho.len_utf8();
        self.column_chirho = match character_chirho {
            '\n' => 1,
            '\t' => (((self.column_chirho - 1) >> 3) + 1) * 8 + 1,
            _ => self.column_chirho + 1,
        };
    }
}

/// `LayoutContext`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutContextChirho {
    NoLayoutChirho,
    LayoutChirho {
        column_chirho: i64,
        /// Whether a line that starts at the column starts a new item.
        semicolons_chirho: bool,
    },
}

/// The start codes of `Lexer.x`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LexStateChirho {
    /// `0`.
    CodeChirho,
    BolChirho,
    LayoutChirho,
    LayoutDoChirho,
    LayoutIfChirho,
    LayoutLeftChirho,
    LinePrag1Chirho,
    LinePrag1aChirho,
    LinePrag2Chirho,
    LinePrag2aChirho,
    ColumnPragChirho,
}

/// What the source is read with: `ParserOpts`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ParserOptionsChirho {
    pub extensions_chirho: ExtensionSetChirho,
    /// The module is compiled under Safe Haskell.
    pub safe_imports_chirho: bool,
}

pub struct PStateChirho<'s> {
    pub(super) source_chirho: &'s str,
    file_chirho: FileIdChirho,
    options_chirho: ParserOptionsChirho,
    /// `loc`: where the next token is looked for.
    pub(super) at_chirho: PlaceChirho,
    /// `last_loc`: the token last matched, before its action ran.
    pub(super) last_start_chirho: PlaceChirho,
    pub(super) last_end_chirho: PlaceChirho,
    /// Whether `last_tk` was a lambda: `\case` and `\cases` hang on it.
    pub(super) after_lambda_chirho: bool,
    contexts_chirho: Vec<LayoutContextChirho>,
    pub(super) states_chirho: Vec<LexStateChirho>,
    /// `InRulePragBit`: `forall` binds the variables of a rule.
    pub(super) in_rule_pragma_chirho: bool,
    pub(super) in_nested_comment_chirho: bool,
    errors_chirho: Vec<PsMessageChirho>,
}

impl<'s> PStateChirho<'s> {
    /// `initParserState`.
    pub fn new_chirho(
        source_chirho: &'s str,
        file_chirho: FileIdChirho,
        options_chirho: ParserOptionsChirho,
    ) -> Self {
        Self {
            source_chirho,
            file_chirho,
            options_chirho,
            at_chirho: PlaceChirho::START_CHIRHO,
            last_start_chirho: PlaceChirho::START_CHIRHO,
            last_end_chirho: PlaceChirho::START_CHIRHO,
            after_lambda_chirho: false,
            contexts_chirho: Vec::new(),
            states_chirho: vec![LexStateChirho::CodeChirho, LexStateChirho::BolChirho],
            in_rule_pragma_chirho: false,
            in_nested_comment_chirho: false,
            errors_chirho: Vec::new(),
        }
    }

    /// `xopt`: whether the extension is on for this source.
    pub fn on_chirho(&self, extension_chirho: ExtensionChirho) -> bool {
        self.options_chirho
            .extensions_chirho
            .contains_chirho(extension_chirho)
    }

    pub(super) fn safe_imports_chirho(&self) -> bool {
        self.options_chirho.safe_imports_chirho
    }

    pub(super) fn span_chirho(&self, start_chirho: usize, end_chirho: usize) -> SpanChirho {
        SpanChirho::new_chirho(
            self.file_chirho,
            ByteOffsetChirho::from_usize_chirho(start_chirho),
            ByteOffsetChirho::from_usize_chirho(end_chirho),
        )
    }

    /// `fileSrcSpan`: the file, as the place of its module.
    pub(super) fn file_span_chirho(&self) -> SpanChirho {
        self.span_chirho(0, 0)
    }

    /// The source at a place: a word that may be spelled in two ways.
    pub(super) fn text_at_chirho(&self, span_chirho: SpanChirho) -> &'s str {
        span_chirho
            .text_chirho(self.source_chirho)
            .unwrap_or_default()
    }

    /// The place of the token last matched.
    pub fn last_span_chirho(&self) -> SpanChirho {
        self.span_chirho(
            self.last_start_chirho.offset_chirho,
            self.last_end_chirho.offset_chirho,
        )
    }

    pub fn errors_chirho(&self) -> &[PsMessageChirho] {
        &self.errors_chirho
    }

    pub fn into_errors_chirho(self) -> Vec<PsMessageChirho> {
        self.errors_chirho
    }

    /// `addError`: the source is refused, and reading goes on to find more.
    pub fn error_chirho(&mut self, span_chirho: SpanChirho, error_chirho: PsErrorChirho) {
        self.errors_chirho.push(PsMessageChirho {
            span_chirho,
            error_chirho,
            detail_chirho: None,
        });
    }

    pub fn error_about_chirho(
        &mut self,
        span_chirho: SpanChirho,
        error_chirho: PsErrorChirho,
        detail_chirho: impl Into<String>,
    ) {
        self.errors_chirho.push(PsMessageChirho {
            span_chirho,
            error_chirho,
            detail_chirho: Some(detail_chirho.into()),
        });
    }

    /// `addFatalError`.
    pub fn fatal_chirho<T>(
        &mut self,
        span_chirho: SpanChirho,
        error_chirho: PsErrorChirho,
    ) -> PResultChirho<T> {
        self.error_chirho(span_chirho, error_chirho);
        Err(ParseFailedChirho)
    }

    pub fn fatal_about_chirho<T>(
        &mut self,
        span_chirho: SpanChirho,
        error_chirho: PsErrorChirho,
        detail_chirho: impl Into<String>,
    ) -> PResultChirho<T> {
        self.error_about_chirho(span_chirho, error_chirho, detail_chirho);
        Err(ParseFailedChirho)
    }

    /// `srcParseFail`: a parse error at the token last read.
    pub fn parse_fail_chirho<T>(&mut self) -> PResultChirho<T> {
        let text_chirho = &self.source_chirho
            [self.last_start_chirho.offset_chirho..self.last_end_chirho.offset_chirho];
        let detail_chirho = if text_chirho.is_empty() {
            "possibly incorrect indentation or mismatched brackets".to_owned()
        } else {
            format!("on input `{text_chirho}`")
        };
        self.fatal_about_chirho(
            self.last_span_chirho(),
            PsErrorChirho::PsErrParseChirho,
            detail_chirho,
        )
    }

    pub(super) fn context_chirho(&self) -> Option<LayoutContextChirho> {
        self.contexts_chirho.last().copied()
    }

    pub(super) fn push_context_chirho(&mut self, context_chirho: LayoutContextChirho) {
        self.contexts_chirho.push(context_chirho);
    }

    /// `popContext`.
    pub fn pop_context_chirho(&mut self) -> PResultChirho<()> {
        match self.contexts_chirho.pop() {
            Some(_) => Ok(()),
            None => self.parse_fail_chirho(),
        }
    }

    /// `pushModuleContext`: the block of a module without a header, at the token last read.
    pub fn push_module_context_chirho(&mut self) {
        self.push_context_chirho(LayoutContextChirho::LayoutChirho {
            column_chirho: self.last_start_chirho.column_chirho,
            semicolons_chirho: true,
        });
    }

    pub(super) fn pop_state_chirho(&mut self) {
        self.states_chirho.pop();
    }

    pub(super) fn push_state_chirho(&mut self, state_chirho: LexStateChirho) {
        self.states_chirho.push(state_chirho);
    }

    /// `maybe_layout`: a word after which a block begins.
    pub(super) fn maybe_layout_chirho(&mut self, token_chirho: &TokenChirho) {
        use TokenChirho::*;
        let state_chirho = match token_chirho {
            ITdoChirho(_) | ITmdoChirho(_) => LexStateChirho::LayoutDoChirho,
            ITofChirho | ITlcaseChirho | ITlcasesChirho | ITletChirho | ITwhereChirho
            | ITrecChirho => LexStateChirho::LayoutChirho,
            ITifChirho => LexStateChirho::LayoutIfChirho,
            _ => return,
        };
        self.push_state_chirho(state_chirho);
    }
}
