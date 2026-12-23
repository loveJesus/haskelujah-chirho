// For God so loved the world that he gave his only begotten Son, that whoever
// believes in him should not perish but have eternal life. — John 3:16

//! # Lexer for Haskell source code
//!
//! Produces a stream of tokens from raw source text. Handles:
//! - All Haskell 2010 lexical constructs
//! - Nested block comments (`{- ... {- ... -} ... -}`)
//! - String gaps (`"hello \    \world"`)
//! - Numeric literals (decimal, hex `0x`, octal `0o`)
//! - Character escapes
//! - The layout rule (virtual `{`, `}`, `;` insertion)
//!
//! The lexer is implemented as an iterator that yields `RawTokenChirho` values.
//! Layout rule processing happens as a separate pass over the raw token stream.

use haskelujah_span_chirho::{ByteOffsetChirho, FileIdChirho, SpanChirho};

mod line_table_chirho;
#[cfg(test)]
mod marker_tests_chirho;
mod markers_chirho;
pub mod reference_cases_chirho;
#[cfg(test)]
mod tests_chirho;

pub use haskelujah_flags_chirho::line_marker_chirho::MarkerChirho;
pub use line_table_chirho::LineTableChirho;

// ---------------------------------------------------------------------------
// RawTokenKindChirho — token kinds before layout rule processing
// ---------------------------------------------------------------------------

/// Token kind produced by the raw lexer (before the layout rule inserts
/// virtual braces and semicolons).
///
/// This is a simplified token kind enum. Once the full `TokenKindChirho` from
/// `haskelujah-syntax-chirho` is wired in, this will be replaced or mapped to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawTokenKindChirho {
    // -- Keywords --
    CaseChirho,
    ClassChirho,
    DataChirho,
    DefaultChirho,
    DerivingChirho,
    DoChirho,
    RecChirho,
    ElseChirho,
    ForeignChirho,
    IfChirho,
    ImportChirho,
    InChirho,
    InfixChirho,
    InfixlChirho,
    InfixrChirho,
    InstanceChirho,
    LetChirho,
    ModuleChirho,
    NewtypeChirho,
    OfChirho,
    ThenChirho,
    TypeChirho,
    WhereChirho,
    ForallChirho,

    // -- Identifiers and operators --
    /// A lowercase identifier (variable or function name).
    VarIdChirho,
    /// An uppercase identifier (constructor, type, module name).
    ConIdChirho,
    /// A symbolic operator (e.g. `+`, `>>=`, `.:`)
    VarSymChirho,
    /// A constructor operator (e.g. `:`, `:+:`)
    ConSymChirho,
    /// A qualified identifier (e.g. `Data.List.sort`)
    QualifiedIdChirho,

    // -- Literals --
    IntLitChirho,
    FloatLitChirho,
    CharLitChirho,
    StringLitChirho,

    // -- Punctuation --
    LeftParenChirho,
    RightParenChirho,
    LeftBracketChirho,
    RightBracketChirho,
    LeftBraceChirho,
    RightBraceChirho,
    CommaChirho,
    SemicolonChirho,
    BacktickChirho,

    // -- Special symbols --
    DotDotChirho,      // ..
    ColonColonChirho,  // ::
    EqualsChirho,      // =
    BackslashChirho,   // \ (lambda)
    PipeChirho,        // |
    LeftArrowChirho,   // <-
    RightArrowChirho,  // ->
    LinearArrowChirho, // ⊸  (LinearTypes)
    FatArrowChirho,    // =>
    AtChirho,          // @
    TildeChirho,       // ~
    UnderscoreChirho,  // _ (wildcard)

    // -- Trivia --
    WhitespaceChirho,
    LineCommentChirho,
    BlockCommentChirho,
    DocCommentChirho,
    /// `{-# ... #-}` pragma (LANGUAGE, OPTIONS, etc.)
    PragmaChirho,
    /// A line that only says where the text came from: `# 12 "file"`, `#line 12 "file"`
    /// or `{-# LINE 12 "file" #-}`. GHC's lexer takes it out of the token stream.
    LineMarkerChirho,

    // -- Layout tokens (inserted by layout rule pass) --
    VirtualLeftBraceChirho,
    VirtualRightBraceChirho,
    VirtualSemicolonChirho,

    /// A `'` tick used for DataKinds promoted constructors (`'True`, `'Just`, `'[]`).
    TickChirho,

    // -- Template Haskell --
    /// The `$` splice operator.
    ThSpliceChirho,
    /// The `$$` typed splice operator.
    ThTypedSpliceChirho,
    /// Opening `[|` for expression quotation.
    ThOpenExpQuoteChirho,
    /// Closing `|]` for quotation.
    ThCloseQuoteChirho,
    /// Opening `[d|` for declaration quotation.
    ThOpenDecQuoteChirho,
    /// Opening `[t|` for type quotation.
    ThOpenTypeQuoteChirho,
    /// Opening `[p|` for pattern quotation.
    ThOpenPatQuoteChirho,
    /// Opening `[e|` for expression quotation (explicit).
    ThOpenExpExplicitQuoteChirho,
    /// Opening `[||` for typed expression quotation.
    ThOpenTypedExpQuoteChirho,
    /// Closing `||]` for typed expression quotation.
    ThCloseTypedQuoteChirho,

    // -- Special --
    EofChirho,
    ErrorChirho,
}

impl RawTokenKindChirho {
    /// Whether this token introduces a layout context (requires virtual braces).
    pub fn is_layout_keyword_chirho(self) -> bool {
        matches!(
            self,
            Self::WhereChirho | Self::LetChirho | Self::DoChirho | Self::RecChirho | Self::OfChirho
        )
    }

    /// Whether this token is trivia (whitespace or comment).
    pub fn is_trivia_chirho(self) -> bool {
        matches!(
            self,
            Self::WhitespaceChirho
                | Self::LineCommentChirho
                | Self::BlockCommentChirho
                | Self::DocCommentChirho
                | Self::PragmaChirho
                | Self::LineMarkerChirho
        )
    }

    /// Whether this is a keyword.
    pub fn is_keyword_chirho(self) -> bool {
        matches!(
            self,
            Self::CaseChirho
                | Self::ClassChirho
                | Self::DataChirho
                | Self::DefaultChirho
                | Self::DerivingChirho
                | Self::DoChirho
                | Self::RecChirho
                | Self::ElseChirho
                | Self::ForeignChirho
                | Self::IfChirho
                | Self::ImportChirho
                | Self::InChirho
                | Self::InfixChirho
                | Self::InfixlChirho
                | Self::InfixrChirho
                | Self::InstanceChirho
                | Self::LetChirho
                | Self::ModuleChirho
                | Self::NewtypeChirho
                | Self::OfChirho
                | Self::ThenChirho
                | Self::TypeChirho
                | Self::WhereChirho
                | Self::ForallChirho
        )
    }
}

// ---------------------------------------------------------------------------
// RawTokenChirho — a token with its span
// ---------------------------------------------------------------------------

/// A raw token produced by the lexer, before layout processing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawTokenChirho {
    pub kind_chirho: RawTokenKindChirho,
    pub span_chirho: SpanChirho,
}

/// Why a string that runs over a line end right behind `""` is not called wrong: the three
/// quotes open a multiline string where MultilineStrings is on, and this lexer is told of
/// no language.
pub const MULTILINE_STRING_UNREAD_CHIRHO: &str =
    "three quotes open a multiline string under MultilineStrings, which is not read yet";

/// A character GHC's lexer passes over inside a string gap: its `$whitechar`, without the
/// blanks outside ASCII.
fn is_gap_blank_chirho(byte_chirho: u8) -> bool {
    matches!(byte_chirho, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

// ---------------------------------------------------------------------------
// LexerChirho — the raw lexer
// ---------------------------------------------------------------------------

/// Raw lexer that scans Haskell source text into tokens.
///
/// Does NOT handle the layout rule — that is a separate pass over the
/// raw token stream.
pub struct LexerChirho<'src> {
    source_chirho: &'src str,
    bytes_chirho: &'src [u8],
    pos_chirho: usize,
    file_id_chirho: FileIdChirho,
    paren_stack_chirho: Vec<ParenKindChirho>,
    /// GHC's rules for the start of a line apply: the text is what GHC's lexer is given.
    line_rules_chirho: bool,
    /// The last token opens a layout block that has no token yet. GHC's lexer reads the
    /// start of a line by other rules there.
    block_opens_chirho: bool,
    /// The token before is the empty string `""`, with nothing between it and here.
    after_empty_string_chirho: bool,
    /// The line markers met so far, those inside comments and pragmas among them.
    markers_chirho: Vec<MarkerChirho>,
    /// The error tokens that stand for text GHC's lexer reads and this one does not yet:
    /// the byte each starts at, and what the text is.
    unread_chirho: Vec<(usize, &'static str)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParenKindChirho {
    NormalChirho,
    UnboxedChirho,
}

impl<'src> LexerChirho<'src> {
    /// Create a new lexer for the given source text.
    pub fn new_chirho(source_chirho: &'src str, file_id_chirho: FileIdChirho) -> Self {
        Self {
            source_chirho,
            bytes_chirho: source_chirho.as_bytes(),
            pos_chirho: 0,
            file_id_chirho,
            paren_stack_chirho: Vec::new(),
            line_rules_chirho: true,
            block_opens_chirho: false,
            after_empty_string_chirho: false,
            markers_chirho: Vec::new(),
            unread_chirho: Vec::new(),
        }
    }

    /// A lexer for text the C preprocessor has not been run on yet. A `#` that starts a
    /// line there is a directive for the caller to read, so it stays the operator
    /// character it is anywhere else: no line is read as a line marker and none is passed
    /// over. A `{-# LINE #-}` pragma is no matter of the preprocessor's and is read as ever.
    pub fn unpreprocessed_chirho(source_chirho: &'src str, file_id_chirho: FileIdChirho) -> Self {
        Self {
            line_rules_chirho: false,
            ..Self::new_chirho(source_chirho, file_id_chirho)
        }
    }

    /// Lex the entire source into a vec of tokens (including trivia).
    pub fn lex_all_chirho(&mut self) -> Vec<RawTokenChirho> {
        let mut tokens_chirho = Vec::new();
        loop {
            let token_chirho = self.next_token_chirho();
            let is_eof_chirho = token_chirho.kind_chirho == RawTokenKindChirho::EofChirho;
            tokens_chirho.push(token_chirho);
            if is_eof_chirho {
                break;
            }
        }
        tokens_chirho
    }

    /// Get the next token.
    pub fn next_token_chirho(&mut self) -> RawTokenChirho {
        let token_chirho = self.scan_token_chirho();
        self.after_empty_string_chirho = token_chirho.kind_chirho
            == RawTokenKindChirho::StringLitChirho
            && token_chirho.span_chirho.text_chirho(self.source_chirho) == Some("\"\"");
        if !token_chirho.kind_chirho.is_trivia_chirho() {
            // GHC's `maybe_layout`. `mdo`, `\case` and `\cases` open a block as well, under
            // extensions this lexer is not told of.
            self.block_opens_chirho = matches!(
                token_chirho.kind_chirho,
                RawTokenKindChirho::WhereChirho
                    | RawTokenKindChirho::LetChirho
                    | RawTokenKindChirho::DoChirho
                    | RawTokenKindChirho::RecChirho
                    | RawTokenKindChirho::OfChirho
                    | RawTokenKindChirho::IfChirho
            );
        }
        token_chirho
    }

    fn scan_token_chirho(&mut self) -> RawTokenChirho {
        if self.pos_chirho >= self.bytes_chirho.len() {
            return self.make_token_chirho(RawTokenKindChirho::EofChirho, self.pos_chirho);
        }

        let start_chirho = self.pos_chirho;
        let byte_chirho = self.bytes_chirho[self.pos_chirho];

        if self.line_rules_chirho
            && matches!(byte_chirho, b'#' | b' ')
            && self.at_line_start_chirho(start_chirho)
            && let Some(token_chirho) = self.lex_line_start_chirho(start_chirho)
        {
            return token_chirho;
        }

        match byte_chirho {
            // Whitespace
            b' ' | b'\t' | b'\r' | b'\n' => self.lex_whitespace_chirho(start_chirho),

            // Line comment or operator starting with -
            b'-' => {
                if self.peek_at_chirho(1) == Some(b'-')
                    && self
                        .peek_at_chirho(2)
                        .is_none_or(|b_chirho| b_chirho == b'-' || !is_symbol_char_chirho(b_chirho))
                {
                    self.lex_line_comment_chirho(start_chirho)
                } else if self.peek_at_chirho(1) == Some(b'>') && !self.has_more_symbol_at_chirho(2)
                {
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::RightArrowChirho, start_chirho)
                } else {
                    self.lex_operator_chirho(start_chirho)
                }
            }

            // Block comment
            b'{' => {
                if self.peek_at_chirho(1) == Some(b'-') {
                    self.lex_block_comment_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::LeftBraceChirho, start_chirho)
                }
            }

            // Punctuation
            b'(' => {
                if self.starts_unboxed_paren_open_chirho() {
                    self.pos_chirho += 2;
                    self.paren_stack_chirho.push(ParenKindChirho::UnboxedChirho);
                } else {
                    self.pos_chirho += 1;
                    self.paren_stack_chirho.push(ParenKindChirho::NormalChirho);
                }
                self.make_token_chirho(RawTokenKindChirho::LeftParenChirho, start_chirho)
            }
            b')' => {
                self.pos_chirho += 1;
                if matches!(
                    self.paren_stack_chirho.last(),
                    Some(ParenKindChirho::NormalChirho)
                ) {
                    self.paren_stack_chirho.pop();
                }
                self.make_token_chirho(RawTokenKindChirho::RightParenChirho, start_chirho)
            }
            b'#' if self.peek_at_chirho(1) == Some(b')')
                && matches!(
                    self.paren_stack_chirho.last(),
                    Some(ParenKindChirho::UnboxedChirho)
                ) =>
            {
                self.pos_chirho += 2;
                self.paren_stack_chirho.pop();
                self.make_token_chirho(RawTokenKindChirho::RightParenChirho, start_chirho)
            }
            b'[' => {
                // Template Haskell quotation brackets
                if self.peek_at_chirho(1) == Some(b'|') && self.peek_at_chirho(2) == Some(b'|') {
                    // [|| — typed expression quote
                    self.pos_chirho += 3;
                    self.make_token_chirho(
                        RawTokenKindChirho::ThOpenTypedExpQuoteChirho,
                        start_chirho,
                    )
                } else if self.peek_at_chirho(1) == Some(b'|') {
                    // [| — expression quote
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::ThOpenExpQuoteChirho, start_chirho)
                } else if self.peek_at_chirho(1) == Some(b'd')
                    && self.peek_at_chirho(2) == Some(b'|')
                {
                    // [d| — declaration quote
                    self.pos_chirho += 3;
                    self.make_token_chirho(RawTokenKindChirho::ThOpenDecQuoteChirho, start_chirho)
                } else if self.peek_at_chirho(1) == Some(b't')
                    && self.peek_at_chirho(2) == Some(b'|')
                {
                    // [t| — type quote
                    self.pos_chirho += 3;
                    self.make_token_chirho(RawTokenKindChirho::ThOpenTypeQuoteChirho, start_chirho)
                } else if self.peek_at_chirho(1) == Some(b'p')
                    && self.peek_at_chirho(2) == Some(b'|')
                {
                    // [p| — pattern quote
                    self.pos_chirho += 3;
                    self.make_token_chirho(RawTokenKindChirho::ThOpenPatQuoteChirho, start_chirho)
                } else if self.peek_at_chirho(1) == Some(b'e')
                    && self.peek_at_chirho(2) == Some(b'|')
                {
                    // [e| — explicit expression quote
                    self.pos_chirho += 3;
                    self.make_token_chirho(
                        RawTokenKindChirho::ThOpenExpExplicitQuoteChirho,
                        start_chirho,
                    )
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::LeftBracketChirho, start_chirho)
                }
            }
            b']' => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::RightBracketChirho, start_chirho)
            }
            b'}' => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::RightBraceChirho, start_chirho)
            }
            b',' => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::CommaChirho, start_chirho)
            }
            b';' => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::SemicolonChirho, start_chirho)
            }
            b'`' => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::BacktickChirho, start_chirho)
            }

            // String literal
            b'"' => self.lex_string_chirho(start_chirho),

            // Character literal
            b'\'' => self.lex_char_chirho(start_chirho),

            // Numeric literal
            b'0'..=b'9' => self.lex_number_chirho(start_chirho),

            // Identifiers and keywords
            b'a'..=b'z' | b'_' => self.lex_lower_ident_chirho(start_chirho),
            b'A'..=b'Z' => self.lex_upper_ident_chirho(start_chirho),

            // Operators
            b':' => {
                if self.peek_at_chirho(1) == Some(b':') && !self.has_more_symbol_at_chirho(2) {
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::ColonColonChirho, start_chirho)
                } else {
                    self.lex_operator_chirho(start_chirho)
                }
            }
            b'.' => {
                if self.peek_at_chirho(1) == Some(b'.') && !self.has_more_symbol_at_chirho(2) {
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::DotDotChirho, start_chirho)
                } else if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    // Standalone dot — could be a qualified name separator or operator
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::VarSymChirho, start_chirho)
                }
            }
            b'=' => {
                if self.peek_at_chirho(1) == Some(b'>') && !self.has_more_symbol_at_chirho(2) {
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::FatArrowChirho, start_chirho)
                } else if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::EqualsChirho, start_chirho)
                }
            }
            b'\\' => {
                if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::BackslashChirho, start_chirho)
                }
            }
            b'|' => {
                // Template Haskell closing quotes
                if self.peek_at_chirho(1) == Some(b'|') && self.peek_at_chirho(2) == Some(b']') {
                    // ||] — typed expression quote close
                    self.pos_chirho += 3;
                    self.make_token_chirho(
                        RawTokenKindChirho::ThCloseTypedQuoteChirho,
                        start_chirho,
                    )
                } else if self.peek_at_chirho(1) == Some(b']') {
                    // |] — quote close
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::ThCloseQuoteChirho, start_chirho)
                } else if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::PipeChirho, start_chirho)
                }
            }
            b'<' => {
                if self.peek_at_chirho(1) == Some(b'-') && !self.has_more_symbol_at_chirho(2) {
                    self.pos_chirho += 2;
                    self.make_token_chirho(RawTokenKindChirho::LeftArrowChirho, start_chirho)
                } else {
                    self.lex_operator_chirho(start_chirho)
                }
            }
            b'@' => {
                if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::AtChirho, start_chirho)
                }
            }
            b'~' => {
                if self
                    .peek_at_chirho(1)
                    .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
                {
                    self.lex_operator_chirho(start_chirho)
                } else {
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::TildeChirho, start_chirho)
                }
            }

            // Template Haskell splice: $ or $$
            // $ is a TH splice only when immediately followed by an identifier or '('
            // $$ is a typed splice only when immediately followed by an identifier or '('
            // Otherwise $ is a normal operator (e.g. `f $ x`)
            b'$' => {
                let next_chirho = self.peek_at_chirho(1);
                if next_chirho == Some(b'$') {
                    let after_chirho = self.peek_at_chirho(2);
                    if after_chirho.is_some_and(|b_chirho| {
                        b_chirho.is_ascii_alphabetic() || b_chirho == b'_' || b_chirho == b'('
                    }) {
                        // $$(name) or $$name — typed splice
                        self.pos_chirho += 2;
                        self.make_token_chirho(
                            RawTokenKindChirho::ThTypedSpliceChirho,
                            start_chirho,
                        )
                    } else {
                        self.lex_operator_chirho(start_chirho)
                    }
                } else if next_chirho.is_some_and(|b_chirho| {
                    b_chirho.is_ascii_alphabetic() || b_chirho == b'_' || b_chirho == b'('
                }) {
                    // $(expr) or $name — splice
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::ThSpliceChirho, start_chirho)
                } else {
                    // Standalone $ operator or part of longer operator ($>, etc.)
                    self.lex_operator_chirho(start_chirho)
                }
            }

            // ImplicitParams: ?varName — lex as a single VarId token
            b'?' if self
                .peek_at_chirho(1)
                .is_some_and(|b_chirho| b_chirho.is_ascii_lowercase() || b_chirho == b'_') =>
            {
                self.pos_chirho += 1; // skip '?'
                // Consume the identifier part
                while self.pos_chirho < self.bytes_chirho.len()
                    && is_ident_char_chirho(self.bytes_chirho[self.pos_chirho])
                {
                    self.pos_chirho += 1;
                }
                self.make_token_chirho(RawTokenKindChirho::VarIdChirho, start_chirho)
            }

            // Any other symbol character
            _ if is_symbol_char_chirho(byte_chirho) => self.lex_operator_chirho(start_chirho),

            // Non-ASCII bytes — could be Unicode identifiers, BOM, etc.
            _ if byte_chirho > 0x7F => {
                // UnicodeSyntax: recognize Unicode alternatives for Haskell punctuation
                let rest_chirho_pre = self.source_chirho.get(self.pos_chirho..);
                if let Some(rest_pre_chirho) = rest_chirho_pre {
                    if let Some(ch_pre_chirho) = rest_pre_chirho.chars().next() {
                        let (kind_opt_chirho, len_chirho) = match ch_pre_chirho {
                            '→' => (
                                Some(RawTokenKindChirho::RightArrowChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            '←' => (
                                Some(RawTokenKindChirho::LeftArrowChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            '∷' => (
                                Some(RawTokenKindChirho::ColonColonChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            '⇒' => (
                                Some(RawTokenKindChirho::FatArrowChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            '∀' => (
                                Some(RawTokenKindChirho::ForallChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            'λ' => (
                                Some(RawTokenKindChirho::BackslashChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            '⊸' => (
                                Some(RawTokenKindChirho::LinearArrowChirho),
                                ch_pre_chirho.len_utf8(),
                            ),
                            _ => (None, 0),
                        };
                        if let Some(kind_chirho) = kind_opt_chirho {
                            self.pos_chirho += len_chirho;
                            return self.make_token_chirho(kind_chirho, start_chirho);
                        }
                    }
                }

                // Decode the UTF-8 character to advance by the right number of bytes
                let rest_chirho = match self.source_chirho.get(self.pos_chirho..) {
                    Some(s_chirho) => s_chirho,
                    None => {
                        self.pos_chirho += 1;
                        return self
                            .make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho);
                    }
                };
                if let Some(ch_chirho) = rest_chirho.chars().next() {
                    if ch_chirho.is_alphabetic() || ch_chirho == '\u{FEFF}' {
                        // Unicode identifier or BOM — treat as ident start
                        self.pos_chirho += ch_chirho.len_utf8();
                        // Continue eating ident chars (properly decode non-ASCII)
                        while self.pos_chirho < self.bytes_chirho.len() {
                            let b_chirho = self.bytes_chirho[self.pos_chirho];
                            if b_chirho.is_ascii_alphanumeric()
                                || b_chirho == b'_'
                                || b_chirho == b'\''
                            {
                                self.pos_chirho += 1;
                            } else if b_chirho > 0x7F {
                                let len_chirho = unicode_ident_continue_len_chirho(
                                    self.source_chirho,
                                    self.pos_chirho,
                                );
                                if len_chirho > 0 {
                                    self.pos_chirho += len_chirho;
                                } else {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                        // Determine if it's lower or upper
                        if ch_chirho.is_uppercase() {
                            self.make_token_chirho(RawTokenKindChirho::ConIdChirho, start_chirho)
                        } else {
                            self.make_token_chirho(RawTokenKindChirho::VarIdChirho, start_chirho)
                        }
                    } else if ch_chirho.is_whitespace() {
                        // Unicode whitespace (e.g. non-breaking space \u{A0})
                        self.pos_chirho += ch_chirho.len_utf8();
                        while self.pos_chirho < self.source_chirho.len() {
                            let rest2_chirho = &self.source_chirho[self.pos_chirho..];
                            match rest2_chirho.chars().next() {
                                Some(c_chirho) if c_chirho.is_whitespace() && c_chirho != '\n' => {
                                    self.pos_chirho += c_chirho.len_utf8();
                                }
                                _ => break,
                            }
                        }
                        self.make_token_chirho(RawTokenKindChirho::WhitespaceChirho, start_chirho)
                    } else {
                        // Unicode symbol/punctuation — treat as operator or error
                        self.pos_chirho += ch_chirho.len_utf8();
                        self.make_token_chirho(RawTokenKindChirho::VarSymChirho, start_chirho)
                    }
                } else {
                    // Invalid UTF-8 — advance one byte
                    self.pos_chirho += 1;
                    self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho)
                }
            }

            // Unknown ASCII / error
            _ => {
                self.pos_chirho += 1;
                self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho)
            }
        }
    }

    // -- Helper methods --

    fn peek_at_chirho(&self, offset_chirho: usize) -> Option<u8> {
        self.bytes_chirho
            .get(self.pos_chirho + offset_chirho)
            .copied()
    }

    fn has_more_symbol_at_chirho(&self, offset_chirho: usize) -> bool {
        self.peek_at_chirho(offset_chirho)
            .is_some_and(|b_chirho| is_symbol_char_chirho(b_chirho))
    }

    fn starts_unboxed_paren_open_chirho(&self) -> bool {
        if self.peek_at_chirho(1) != Some(b'#') {
            return false;
        }

        // Preserve parenthesized hash-operator names like `(#.)` and `(#.$)`.
        // When `(#` is followed only by operator characters up to the next `)`,
        // this is an operator-in-parens, not an unboxed tuple/sum opener.
        let Some(next_byte_chirho) = self.peek_at_chirho(2) else {
            return true;
        };
        if is_symbol_char_chirho(next_byte_chirho)
            && next_byte_chirho != b'#'
            && next_byte_chirho != b'|'
        {
            let mut lookahead_chirho = self.pos_chirho + 2;
            while lookahead_chirho < self.bytes_chirho.len()
                && is_symbol_char_chirho(self.bytes_chirho[lookahead_chirho])
            {
                lookahead_chirho += 1;
            }
            if self.bytes_chirho.get(lookahead_chirho) == Some(&b')') {
                return false;
            }
        }

        true
    }

    /// MagicHash: consume one or more trailing `#` characters.
    /// In GHC, `MagicHash` allows `#` at the end of identifiers and literals
    /// (e.g. `Int#`, `foo#`, `42#`, `"hello"#`, `3.14##`).
    /// We always accept this in the lexer since `#` is syntactically unambiguous
    /// at these positions — it cannot appear in standard Haskell here.
    fn consume_magic_hash_chirho(&mut self) {
        while self.pos_chirho < self.bytes_chirho.len()
            && self.bytes_chirho[self.pos_chirho] == b'#'
        {
            if matches!(
                self.paren_stack_chirho.last(),
                Some(ParenKindChirho::UnboxedChirho)
            ) && self.peek_at_chirho(1) == Some(b')')
            {
                break;
            }
            self.pos_chirho += 1;
        }
    }

    fn make_token_chirho(
        &self,
        kind_chirho: RawTokenKindChirho,
        start_chirho: usize,
    ) -> RawTokenChirho {
        RawTokenChirho {
            kind_chirho,
            span_chirho: SpanChirho::new_chirho(
                self.file_id_chirho,
                ByteOffsetChirho::from_usize_chirho(start_chirho),
                ByteOffsetChirho::from_usize_chirho(self.pos_chirho),
            ),
        }
    }

    fn lex_whitespace_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        while self.pos_chirho < self.bytes_chirho.len()
            && matches!(
                self.bytes_chirho[self.pos_chirho],
                b' ' | b'\t' | b'\r' | b'\n'
            )
        {
            if self.passes_over_line_chirho(self.pos_chirho) {
                break;
            }
            self.pos_chirho += 1;
        }
        self.make_token_chirho(RawTokenKindChirho::WhitespaceChirho, start_chirho)
    }

    fn lex_line_comment_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        // Check for haddock: --|, --^, -- |, -- ^
        let after_dashes_chirho = self.pos_chirho + 2;
        let is_doc_chirho = if after_dashes_chirho < self.bytes_chirho.len() {
            let c_chirho = self.bytes_chirho[after_dashes_chirho];
            if c_chirho == b'|' || c_chirho == b'^' {
                true
            } else if c_chirho == b' ' && after_dashes_chirho + 1 < self.bytes_chirho.len() {
                let c2_chirho = self.bytes_chirho[after_dashes_chirho + 1];
                c2_chirho == b'|' || c2_chirho == b'^'
            } else {
                false
            }
        } else {
            false
        };

        while self.pos_chirho < self.bytes_chirho.len()
            && self.bytes_chirho[self.pos_chirho] != b'\n'
        {
            self.pos_chirho += 1;
        }
        let kind_chirho = if is_doc_chirho {
            RawTokenKindChirho::DocCommentChirho
        } else {
            RawTokenKindChirho::LineCommentChirho
        };
        self.make_token_chirho(kind_chirho, start_chirho)
    }

    fn lex_block_comment_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        // Check for pragma: {-#
        let is_pragma_chirho = self.pos_chirho + 2 < self.bytes_chirho.len()
            && self.bytes_chirho[self.pos_chirho + 2] == b'#';
        // Check for haddock: {-| or {-^
        let is_doc_chirho = !is_pragma_chirho
            && self.pos_chirho + 2 < self.bytes_chirho.len()
            && (self.bytes_chirho[self.pos_chirho + 2] == b'|'
                || self.bytes_chirho[self.pos_chirho + 2] == b'^');

        if is_pragma_chirho && let Some(token_chirho) = self.lex_line_pragma_chirho(start_chirho) {
            return token_chirho;
        }
        if let Err(reason_chirho) = self.scan_block_chirho(is_pragma_chirho) {
            self.unread_chirho.push((start_chirho, reason_chirho));
            return self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho);
        }

        let kind_chirho = if is_pragma_chirho {
            RawTokenKindChirho::PragmaChirho
        } else if is_doc_chirho {
            RawTokenKindChirho::DocCommentChirho
        } else {
            RawTokenKindChirho::BlockCommentChirho
        };
        self.make_token_chirho(kind_chirho, start_chirho)
    }

    /// From the `{-` of a block comment or pragma to the byte behind its close, or to the
    /// end of the text. An error names text inside it that GHC's lexer reads and this one
    /// does not yet; the block is passed over all the same.
    fn scan_block_chirho(&mut self, is_pragma_chirho: bool) -> Result<(), &'static str> {
        let mut unread_chirho = Ok(());
        self.pos_chirho += 2; // skip {-
        if is_pragma_chirho {
            self.pos_chirho += 1; // skip #
        }
        let mut depth_chirho: u32 = 1;

        while self.pos_chirho < self.bytes_chirho.len() && depth_chirho > 0 {
            if self.line_rules_chirho
                && self.bytes_chirho[self.pos_chirho] == b'\n'
                && self.peek_at_chirho(1) == Some(b'#')
            {
                // GHC reads a line marker here as it does between tokens.
                match self.marker_in_block_chirho() {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(reason_chirho) => unread_chirho = Err(reason_chirho),
                }
            }
            if is_pragma_chirho
                && self.bytes_chirho[self.pos_chirho] == b'#'
                && self.peek_at_chirho(1) == Some(b'-')
                && self.peek_at_chirho(2) == Some(b'}')
            {
                // Pragma close: #-}
                self.pos_chirho += 3;
                depth_chirho = 0;
            } else if self.bytes_chirho[self.pos_chirho] == b'{'
                && self.peek_at_chirho(1) == Some(b'-')
            {
                depth_chirho += 1;
                self.pos_chirho += 2;
            } else if self.bytes_chirho[self.pos_chirho] == b'-'
                && self.peek_at_chirho(1) == Some(b'}')
            {
                depth_chirho -= 1;
                self.pos_chirho += 2;
            } else {
                self.pos_chirho += 1;
            }
        }
        unread_chirho
    }

    // GHC's `\" @stringchar* \"`: the characters of a string are graphic ones, spaces,
    // escapes and gaps. A line end or any other control character ends the reading.
    // workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho (literals)
    fn lex_string_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        // Three quotes in a row open a multiline string under MultilineStrings.
        let behind_empty_chirho = self.after_empty_string_chirho;
        self.pos_chirho += 1; // skip opening "

        while self.pos_chirho < self.bytes_chirho.len() {
            match self.bytes_chirho[self.pos_chirho] {
                b'"' => {
                    self.pos_chirho += 1;
                    // MagicHash: consume trailing # (e.g. "hello"#)
                    self.consume_magic_hash_chirho();
                    return self
                        .make_token_chirho(RawTokenKindChirho::StringLitChirho, start_chirho);
                }
                b'\\' => {
                    self.pos_chirho += 1;
                    match self.bytes_chirho.get(self.pos_chirho) {
                        // A gap: blanks and line ends between two backslashes.
                        Some(&byte_chirho) if is_gap_blank_chirho(byte_chirho) => {
                            while self
                                .bytes_chirho
                                .get(self.pos_chirho)
                                .is_some_and(|byte_chirho| is_gap_blank_chirho(*byte_chirho))
                            {
                                self.pos_chirho += 1;
                            }
                            if self.bytes_chirho.get(self.pos_chirho) != Some(&b'\\') {
                                return self.broken_literal_chirho(start_chirho, false);
                            }
                            self.pos_chirho += 1; // skip closing backslash
                        }
                        Some(_) => self.consume_escape_sequence_chirho(),
                        None => {}
                    }
                }
                byte_chirho if byte_chirho.is_ascii_control() => {
                    return self.broken_literal_chirho(
                        start_chirho,
                        behind_empty_chirho && matches!(byte_chirho, b'\n' | b'\r'),
                    );
                }
                _ => {
                    self.pos_chirho += 1;
                }
            }
        }

        // Unterminated string
        self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho)
    }

    /// The error token of a string or character literal that cannot be read to its end:
    /// from where it opens to the end of that line, so the lines behind it are still
    /// looked at as lines. `multiline_chirho`: the text opens a multiline string where
    /// MultilineStrings is on, which GHC reads and this lexer does not yet.
    fn broken_literal_chirho(
        &mut self,
        start_chirho: usize,
        multiline_chirho: bool,
    ) -> RawTokenChirho {
        self.pos_chirho = self.source_chirho[start_chirho..]
            .find(['\n', '\r'])
            .map_or(self.bytes_chirho.len(), |length_chirho| {
                start_chirho + length_chirho
            });
        if multiline_chirho {
            self.unread_chirho
                .push((start_chirho, MULTILINE_STRING_UNREAD_CHIRHO));
        }
        self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho)
    }

    /// Moves over one character of the text, whatever its width in bytes.
    fn skip_character_chirho(&mut self) {
        self.pos_chirho += self.source_chirho[self.pos_chirho..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
    }

    fn consume_escape_sequence_chirho(&mut self) {
        if self.pos_chirho >= self.bytes_chirho.len() {
            return;
        }

        match self.bytes_chirho[self.pos_chirho] {
            b'o' => {
                self.pos_chirho += 1;
                while self.pos_chirho < self.bytes_chirho.len()
                    && matches!(self.bytes_chirho[self.pos_chirho], b'0'..=b'7')
                {
                    self.pos_chirho += 1;
                }
            }
            b'x' => {
                self.pos_chirho += 1;
                while self.pos_chirho < self.bytes_chirho.len()
                    && self.bytes_chirho[self.pos_chirho].is_ascii_hexdigit()
                {
                    self.pos_chirho += 1;
                }
            }
            b'^' => {
                self.pos_chirho += 1;
                self.skip_character_chirho();
            }
            b'0'..=b'9' => {
                while self.pos_chirho < self.bytes_chirho.len()
                    && self.bytes_chirho[self.pos_chirho].is_ascii_digit()
                {
                    self.pos_chirho += 1;
                }
            }
            b'A'..=b'Z' => {
                while self.pos_chirho < self.bytes_chirho.len()
                    && (self.bytes_chirho[self.pos_chirho].is_ascii_uppercase()
                        || self.bytes_chirho[self.pos_chirho].is_ascii_digit())
                {
                    self.pos_chirho += 1;
                }
            }
            _ => self.skip_character_chirho(),
        }
    }

    fn lex_char_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        // Template Haskell quoted names: 'foo, ''Bar, '(+)
        if let Some(next_chirho) = self.peek_at_chirho(1) {
            if next_chirho == b'\'' {
                if let Some(after_second_chirho) = self.peek_at_chirho(2) {
                    if after_second_chirho == b'('
                        || after_second_chirho == b'['
                        || after_second_chirho == b'_'
                        || after_second_chirho.is_ascii_alphabetic()
                    {
                        self.pos_chirho += 1;
                        return self
                            .make_token_chirho(RawTokenKindChirho::TickChirho, start_chirho);
                    }
                }
            }
            if next_chirho == b'_' || next_chirho.is_ascii_lowercase() {
                let mut lookahead_chirho = self.pos_chirho + 1;
                while lookahead_chirho < self.bytes_chirho.len()
                    && (self.bytes_chirho[lookahead_chirho].is_ascii_alphanumeric()
                        || self.bytes_chirho[lookahead_chirho] == b'_')
                {
                    lookahead_chirho += 1;
                }
                if self.bytes_chirho.get(lookahead_chirho) != Some(&b'\'') {
                    self.pos_chirho += 1;
                    return self.make_token_chirho(RawTokenKindChirho::TickChirho, start_chirho);
                }
            }
        }

        // DataKinds: if `'` is followed by an uppercase letter (promoted
        // constructor like 'True, 'Just), `[` (promoted list like '[Int]),
        // `(` (promoted tuple), or `:` (promoted constructor operator like
        // `':`), emit a Tick token and let the parser handle it. BUT: `'A'`,
        // `'('`, `'['`, and `':'` are char literals when followed immediately
        // by a closing `'`.
        if let Some(next_chirho) = self.peek_at_chirho(1) {
            let is_single_char_literal_chirho = self.peek_at_chirho(2) == Some(b'\'');
            if (next_chirho == b'[' || next_chirho == b'(' || next_chirho == b':')
                && !is_single_char_literal_chirho
            {
                self.pos_chirho += 1; // consume just the tick
                return self.make_token_chirho(RawTokenKindChirho::TickChirho, start_chirho);
            }
            if next_chirho.is_ascii_uppercase() {
                // Check if this is a single-char literal like 'A' (char at offset+2 is `'`)
                // vs a promoted constructor like 'True (no closing `'` after the ident)
                let is_char_lit_chirho = self.peek_at_chirho(2) == Some(b'\'');
                if !is_char_lit_chirho {
                    self.pos_chirho += 1; // consume just the tick
                    return self.make_token_chirho(RawTokenKindChirho::TickChirho, start_chirho);
                }
            }
        }

        self.pos_chirho += 1; // skip opening '

        if self.pos_chirho >= self.bytes_chirho.len() {
            return self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho);
        }

        if self.bytes_chirho[self.pos_chirho] == b'\\' {
            self.pos_chirho += 1; // skip backslash
            self.consume_escape_sequence_chirho();
        } else if self.bytes_chirho[self.pos_chirho].is_ascii_control() {
            // GHC reads a quote only before a graphic character or a space.
            return self.make_token_chirho(RawTokenKindChirho::ErrorChirho, start_chirho);
        } else {
            self.skip_character_chirho();
        }

        if self.pos_chirho < self.bytes_chirho.len() && self.bytes_chirho[self.pos_chirho] == b'\''
        {
            self.pos_chirho += 1;
            // MagicHash: consume trailing # (e.g. 'a'#)
            self.consume_magic_hash_chirho();
            self.make_token_chirho(RawTokenKindChirho::CharLitChirho, start_chirho)
        } else {
            // Not a char literal — might be a tick used for promoted types
            // or name-priming. For now, emit what we have.
            self.make_token_chirho(RawTokenKindChirho::CharLitChirho, start_chirho)
        }
    }

    fn lex_number_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        // Check for hex (0x), octal (0o), or binary (0b) prefix
        if self.bytes_chirho[self.pos_chirho] == b'0'
            && self.pos_chirho + 1 < self.bytes_chirho.len()
        {
            match self.bytes_chirho[self.pos_chirho + 1] {
                b'x' | b'X' => {
                    self.pos_chirho += 2;
                    while self.pos_chirho < self.bytes_chirho.len()
                        && (self.bytes_chirho[self.pos_chirho].is_ascii_hexdigit()
                            || self.bytes_chirho[self.pos_chirho] == b'_')
                    {
                        self.pos_chirho += 1;
                    }
                    // HexFloatLiterals: 0xHH.HHpEE or 0xHHpEE
                    let mut is_hex_float_chirho = false;
                    if self.pos_chirho < self.bytes_chirho.len()
                        && self.bytes_chirho[self.pos_chirho] == b'.'
                        && self
                            .peek_at_chirho(1)
                            .is_some_and(|b_chirho| b_chirho.is_ascii_hexdigit())
                    {
                        is_hex_float_chirho = true;
                        self.pos_chirho += 1; // skip .
                        while self.pos_chirho < self.bytes_chirho.len()
                            && (self.bytes_chirho[self.pos_chirho].is_ascii_hexdigit()
                                || self.bytes_chirho[self.pos_chirho] == b'_')
                        {
                            self.pos_chirho += 1;
                        }
                    }
                    // Exponent part: p or P followed by optional sign and decimal digits
                    if self.pos_chirho < self.bytes_chirho.len()
                        && matches!(self.bytes_chirho[self.pos_chirho], b'p' | b'P')
                    {
                        is_hex_float_chirho = true;
                        self.pos_chirho += 1;
                        if self.pos_chirho < self.bytes_chirho.len()
                            && matches!(self.bytes_chirho[self.pos_chirho], b'+' | b'-')
                        {
                            self.pos_chirho += 1;
                        }
                        while self.pos_chirho < self.bytes_chirho.len()
                            && (self.bytes_chirho[self.pos_chirho].is_ascii_digit()
                                || self.bytes_chirho[self.pos_chirho] == b'_')
                        {
                            self.pos_chirho += 1;
                        }
                    }
                    // MagicHash: consume trailing # on hex literals
                    self.consume_magic_hash_chirho();
                    return self.make_token_chirho(
                        if is_hex_float_chirho {
                            RawTokenKindChirho::FloatLitChirho
                        } else {
                            RawTokenKindChirho::IntLitChirho
                        },
                        start_chirho,
                    );
                }
                b'o' | b'O' => {
                    self.pos_chirho += 2;
                    while self.pos_chirho < self.bytes_chirho.len()
                        && matches!(self.bytes_chirho[self.pos_chirho], b'0'..=b'7' | b'_')
                    {
                        self.pos_chirho += 1;
                    }
                    // MagicHash: consume trailing # on octal literals
                    self.consume_magic_hash_chirho();
                    return self.make_token_chirho(RawTokenKindChirho::IntLitChirho, start_chirho);
                }
                b'b' | b'B' => {
                    self.pos_chirho += 2;
                    while self.pos_chirho < self.bytes_chirho.len()
                        && matches!(self.bytes_chirho[self.pos_chirho], b'0' | b'1' | b'_')
                    {
                        self.pos_chirho += 1;
                    }
                    // MagicHash: consume trailing # on binary literals
                    self.consume_magic_hash_chirho();
                    return self.make_token_chirho(RawTokenKindChirho::IntLitChirho, start_chirho);
                }
                _ => {}
            }
        }

        // Decimal digits (with NumericUnderscores support)
        while self.pos_chirho < self.bytes_chirho.len()
            && (self.bytes_chirho[self.pos_chirho].is_ascii_digit()
                || self.bytes_chirho[self.pos_chirho] == b'_')
        {
            self.pos_chirho += 1;
        }

        // Check for float (decimal point followed by digits)
        let mut is_float_chirho = false;
        if self.pos_chirho < self.bytes_chirho.len()
            && self.bytes_chirho[self.pos_chirho] == b'.'
            && self
                .peek_at_chirho(1)
                .is_some_and(|b_chirho| b_chirho.is_ascii_digit())
        {
            is_float_chirho = true;
            self.pos_chirho += 1; // skip .
            while self.pos_chirho < self.bytes_chirho.len()
                && (self.bytes_chirho[self.pos_chirho].is_ascii_digit()
                    || self.bytes_chirho[self.pos_chirho] == b'_')
            {
                self.pos_chirho += 1;
            }
        }

        // Check for exponent
        if self.pos_chirho < self.bytes_chirho.len()
            && matches!(self.bytes_chirho[self.pos_chirho], b'e' | b'E')
        {
            is_float_chirho = true;
            self.pos_chirho += 1;
            if self.pos_chirho < self.bytes_chirho.len()
                && matches!(self.bytes_chirho[self.pos_chirho], b'+' | b'-')
            {
                self.pos_chirho += 1;
            }
            while self.pos_chirho < self.bytes_chirho.len()
                && (self.bytes_chirho[self.pos_chirho].is_ascii_digit()
                    || self.bytes_chirho[self.pos_chirho] == b'_')
            {
                self.pos_chirho += 1;
            }
        }

        let kind_chirho = if is_float_chirho {
            RawTokenKindChirho::FloatLitChirho
        } else {
            RawTokenKindChirho::IntLitChirho
        };
        // MagicHash: consume trailing # (e.g. 42#, 3.14##)
        self.consume_magic_hash_chirho();
        self.make_token_chirho(kind_chirho, start_chirho)
    }

    fn lex_lower_ident_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        while self.pos_chirho < self.bytes_chirho.len() {
            let b_chirho = self.bytes_chirho[self.pos_chirho];
            if b_chirho.is_ascii_alphanumeric() || b_chirho == b'_' || b_chirho == b'\'' {
                self.pos_chirho += 1;
            } else if b_chirho > 0x7F {
                // Non-ASCII: decode to check if it's an identifier char (not whitespace)
                let len_chirho =
                    unicode_ident_continue_len_chirho(self.source_chirho, self.pos_chirho);
                if len_chirho > 0 {
                    self.pos_chirho += len_chirho;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // MagicHash: consume trailing # (e.g. foo#, bar##)
        self.consume_magic_hash_chirho();

        let text_chirho = self
            .source_chirho
            .get(start_chirho..self.pos_chirho)
            .unwrap_or("");

        // Check for _ (wildcard) as a special case
        if text_chirho == "_" {
            return self.make_token_chirho(RawTokenKindChirho::UnderscoreChirho, start_chirho);
        }

        let kind_chirho =
            keyword_kind_chirho(text_chirho).unwrap_or(RawTokenKindChirho::VarIdChirho);
        self.make_token_chirho(kind_chirho, start_chirho)
    }

    fn lex_upper_ident_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        while self.pos_chirho < self.bytes_chirho.len() {
            let b_chirho = self.bytes_chirho[self.pos_chirho];
            if b_chirho.is_ascii_alphanumeric() || b_chirho == b'_' || b_chirho == b'\'' {
                self.pos_chirho += 1;
            } else if b_chirho > 0x7F {
                let len_chirho =
                    unicode_ident_continue_len_chirho(self.source_chirho, self.pos_chirho);
                if len_chirho > 0 {
                    self.pos_chirho += len_chirho;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Check for qualified name: Foo.Bar.baz or Foo.Bar.+
        if self.pos_chirho < self.bytes_chirho.len()
            && self.bytes_chirho[self.pos_chirho] == b'.'
            && self.peek_at_chirho(1).is_some_and(|b_chirho| {
                b_chirho.is_ascii_alphanumeric()
                    || b_chirho == b'_'
                    || is_symbol_char_chirho(b_chirho)
            })
        {
            // Consume the rest of the qualified name
            while self.pos_chirho < self.bytes_chirho.len()
                && self.bytes_chirho[self.pos_chirho] == b'.'
            {
                self.pos_chirho += 1; // skip .
                if self.pos_chirho < self.bytes_chirho.len()
                    && is_symbol_char_chirho(self.bytes_chirho[self.pos_chirho])
                {
                    // Qualified operator
                    while self.pos_chirho < self.bytes_chirho.len()
                        && is_symbol_char_chirho(self.bytes_chirho[self.pos_chirho])
                    {
                        self.pos_chirho += 1;
                    }
                    return self
                        .make_token_chirho(RawTokenKindChirho::QualifiedIdChirho, start_chirho);
                }
                // Qualified identifier continuation
                while self.pos_chirho < self.bytes_chirho.len()
                    && is_ident_char_chirho(self.bytes_chirho[self.pos_chirho])
                {
                    self.pos_chirho += 1;
                }
            }
            // MagicHash: consume trailing # on qualified names
            self.consume_magic_hash_chirho();
            return self.make_token_chirho(RawTokenKindChirho::QualifiedIdChirho, start_chirho);
        }

        // MagicHash: consume trailing # (e.g. Int#, MutableArray##)
        self.consume_magic_hash_chirho();
        self.make_token_chirho(RawTokenKindChirho::ConIdChirho, start_chirho)
    }

    fn lex_operator_chirho(&mut self, start_chirho: usize) -> RawTokenChirho {
        let starts_with_colon_chirho = self.bytes_chirho[self.pos_chirho] == b':';

        while self.pos_chirho < self.bytes_chirho.len()
            && is_symbol_char_chirho(self.bytes_chirho[self.pos_chirho])
        {
            self.pos_chirho += 1;
        }

        let kind_chirho = if starts_with_colon_chirho {
            RawTokenKindChirho::ConSymChirho
        } else {
            RawTokenKindChirho::VarSymChirho
        };
        self.make_token_chirho(kind_chirho, start_chirho)
    }
}

// ---------------------------------------------------------------------------
// Helper functions
// ---------------------------------------------------------------------------

/// Whether a byte is a valid Haskell symbol character.
fn is_symbol_char_chirho(byte_chirho: u8) -> bool {
    matches!(
        byte_chirho,
        b'!' | b'#'
            | b'$'
            | b'%'
            | b'&'
            | b'*'
            | b'+'
            | b'.'
            | b'/'
            | b'<'
            | b'='
            | b'>'
            | b'?'
            | b'@'
            | b'\\'
            | b'^'
            | b'|'
            | b'-'
            | b'~'
            | b':'
    )
}

/// Whether a byte can appear in an identifier (after the first character).
fn is_ident_char_chirho(byte_chirho: u8) -> bool {
    byte_chirho.is_ascii_alphanumeric()
        || byte_chirho == b'_'
        || byte_chirho == b'\''
        || byte_chirho > 0x7F // Non-ASCII bytes (part of multi-byte UTF-8 chars)
}

/// Check if the bytes at `pos` form a valid Unicode identifier continuation
/// character. Returns the byte length of the character if it is, 0 otherwise.
/// This properly handles Unicode whitespace like non-breaking space (U+00A0)
/// which should NOT be included in identifiers.
fn unicode_ident_continue_len_chirho(source_chirho: &str, pos_chirho: usize) -> usize {
    if let Some(rest_chirho) = source_chirho.get(pos_chirho..) {
        if let Some(ch_chirho) = rest_chirho.chars().next() {
            if ch_chirho.is_alphanumeric() || ch_chirho == '_' || ch_chirho == '\'' {
                return ch_chirho.len_utf8();
            }
        }
    }
    0
}

/// Look up a keyword kind from text, returning `None` for identifiers.
fn keyword_kind_chirho(text_chirho: &str) -> Option<RawTokenKindChirho> {
    match text_chirho {
        "case" => Some(RawTokenKindChirho::CaseChirho),
        "class" => Some(RawTokenKindChirho::ClassChirho),
        "data" => Some(RawTokenKindChirho::DataChirho),
        "default" => Some(RawTokenKindChirho::DefaultChirho),
        "deriving" => Some(RawTokenKindChirho::DerivingChirho),
        "do" => Some(RawTokenKindChirho::DoChirho),
        "else" => Some(RawTokenKindChirho::ElseChirho),
        "foreign" => Some(RawTokenKindChirho::ForeignChirho),
        "if" => Some(RawTokenKindChirho::IfChirho),
        "import" => Some(RawTokenKindChirho::ImportChirho),
        "in" => Some(RawTokenKindChirho::InChirho),
        "infix" => Some(RawTokenKindChirho::InfixChirho),
        "infixl" => Some(RawTokenKindChirho::InfixlChirho),
        "infixr" => Some(RawTokenKindChirho::InfixrChirho),
        "instance" => Some(RawTokenKindChirho::InstanceChirho),
        "let" => Some(RawTokenKindChirho::LetChirho),
        "module" => Some(RawTokenKindChirho::ModuleChirho),
        "newtype" => Some(RawTokenKindChirho::NewtypeChirho),
        "of" => Some(RawTokenKindChirho::OfChirho),
        "then" => Some(RawTokenKindChirho::ThenChirho),
        "type" => Some(RawTokenKindChirho::TypeChirho),
        "where" => Some(RawTokenKindChirho::WhereChirho),
        "forall" => Some(RawTokenKindChirho::ForallChirho),
        _ => None,
    }
}
