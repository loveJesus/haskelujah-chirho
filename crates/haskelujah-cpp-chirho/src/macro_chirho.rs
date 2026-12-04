// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Macro definitions and the lexer that replays a list of tokens, after clang's `MacroInfo`
//! and `TokenLexer` (`clang/lib/Lex/TokenLexer.cpp`).
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::cell::Cell;
use std::rc::Rc;

use crate::token_chirho::{PlaceChirho, TokenChirho};

/// A macro clang defines itself. Each one is object-like: naming it expands it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuiltinChirho {
    LineChirho,
    FileChirho,
    CounterChirho,
    IncludeLevelChirho,
    /// Defined, so `defined(NAME)` is true, but expanding it is refused.
    UnsupportedChirho,
}

/// Every builtin macro clang registers for the dialect GHC selects
/// (`Preprocessor::RegisterBuiltinMacros`).
pub(crate) const BUILTINS_CHIRHO: &[(&str, BuiltinChirho)] = &[
    ("__LINE__", BuiltinChirho::LineChirho),
    ("__FILE__", BuiltinChirho::FileChirho),
    ("__COUNTER__", BuiltinChirho::CounterChirho),
    ("__INCLUDE_LEVEL__", BuiltinChirho::IncludeLevelChirho),
    ("__DATE__", BuiltinChirho::UnsupportedChirho),
    ("__TIME__", BuiltinChirho::UnsupportedChirho),
    ("__TIMESTAMP__", BuiltinChirho::UnsupportedChirho),
    ("__BASE_FILE__", BuiltinChirho::UnsupportedChirho),
    ("__FILE_NAME__", BuiltinChirho::UnsupportedChirho),
    ("__FLT_EVAL_METHOD__", BuiltinChirho::UnsupportedChirho),
    ("_Pragma", BuiltinChirho::UnsupportedChirho),
    ("__has_feature", BuiltinChirho::UnsupportedChirho),
    ("__has_extension", BuiltinChirho::UnsupportedChirho),
    ("__has_builtin", BuiltinChirho::UnsupportedChirho),
    ("__has_constexpr_builtin", BuiltinChirho::UnsupportedChirho),
    ("__has_attribute", BuiltinChirho::UnsupportedChirho),
    ("__has_c_attribute", BuiltinChirho::UnsupportedChirho),
    ("__has_declspec_attribute", BuiltinChirho::UnsupportedChirho),
    ("__has_embed", BuiltinChirho::UnsupportedChirho),
    ("__has_include", BuiltinChirho::UnsupportedChirho),
    ("__has_include_next", BuiltinChirho::UnsupportedChirho),
    ("__has_warning", BuiltinChirho::UnsupportedChirho),
    ("__is_identifier", BuiltinChirho::UnsupportedChirho),
    ("__is_target_arch", BuiltinChirho::UnsupportedChirho),
    ("__is_target_vendor", BuiltinChirho::UnsupportedChirho),
    ("__is_target_os", BuiltinChirho::UnsupportedChirho),
    ("__is_target_environment", BuiltinChirho::UnsupportedChirho),
    ("__is_target_variant_os", BuiltinChirho::UnsupportedChirho),
    (
        "__is_target_variant_environment",
        BuiltinChirho::UnsupportedChirho,
    ),
    ("__building_module", BuiltinChirho::UnsupportedChirho),
];

pub(crate) struct MacroChirho {
    pub(crate) name_chirho: String,
    pub(crate) function_like_chirho: bool,
    pub(crate) parameters_chirho: Vec<String>,
    pub(crate) body_chirho: Vec<TokenChirho>,
    /// For each body token, the index of the parameter it names.
    pub(crate) body_parameters_chirho: Vec<Option<usize>>,
    pub(crate) builtin_chirho: Option<BuiltinChirho>,
    /// Set while the macro is being expanded, so that it cannot expand inside itself.
    pub(crate) disabled_chirho: Cell<bool>,
}

impl MacroChirho {
    pub(crate) fn builtin_chirho(name_chirho: &str, builtin_chirho: BuiltinChirho) -> Self {
        Self {
            name_chirho: name_chirho.to_owned(),
            function_like_chirho: false,
            parameters_chirho: Vec::new(),
            body_chirho: Vec::new(),
            body_parameters_chirho: Vec::new(),
            builtin_chirho: Some(builtin_chirho),
            disabled_chirho: Cell::new(false),
        }
    }
}

/// Replays tokens: one macro expansion, or a plain stream such as a macro argument.
pub(crate) struct TokenLexerChirho {
    pub(crate) tokens_chirho: Vec<TokenChirho>,
    pub(crate) position_chirho: usize,
    /// The macro being expanded. It is enabled again when this lexer is done.
    pub(crate) macro_chirho: Option<Rc<MacroChirho>>,
    /// Where the expansion happens. Every token of a macro expansion is placed there.
    pub(crate) place_chirho: Option<PlaceChirho>,
    pub(crate) at_start_of_line_chirho: bool,
    pub(crate) has_leading_space_chirho: bool,
    pub(crate) next_gets_space_chirho: bool,
}

impl TokenLexerChirho {
    /// clang's `TokenLexer::Init` for a macro: the first token takes the line flags of
    /// the identifier that named the macro.
    pub(crate) fn for_macro_chirho(
        identifier_chirho: &TokenChirho,
        place_chirho: PlaceChirho,
        macro_chirho: Rc<MacroChirho>,
        tokens_chirho: Vec<TokenChirho>,
        next_gets_space_chirho: bool,
    ) -> Self {
        Self {
            tokens_chirho,
            position_chirho: 0,
            macro_chirho: Some(macro_chirho),
            place_chirho: Some(place_chirho),
            at_start_of_line_chirho: identifier_chirho.start_of_line_chirho,
            has_leading_space_chirho: identifier_chirho.leading_space_chirho,
            next_gets_space_chirho,
        }
    }

    /// clang's `TokenLexer::Init` for a token stream: the first token is returned as it is.
    pub(crate) fn for_stream_chirho(tokens_chirho: Vec<TokenChirho>) -> Self {
        let first_chirho = tokens_chirho.first().copied();
        Self {
            tokens_chirho,
            position_chirho: 0,
            macro_chirho: None,
            place_chirho: None,
            at_start_of_line_chirho: first_chirho
                .is_some_and(|token_chirho| token_chirho.start_of_line_chirho),
            has_leading_space_chirho: first_chirho
                .is_some_and(|token_chirho| token_chirho.leading_space_chirho),
            next_gets_space_chirho: false,
        }
    }

    pub(crate) fn at_end_chirho(&self) -> bool {
        self.position_chirho >= self.tokens_chirho.len()
    }

    /// clang's `TokenLexer::peekNextPPToken`: the next token, or nothing at the end.
    pub(crate) fn peek_chirho(&self) -> Option<TokenChirho> {
        self.tokens_chirho.get(self.position_chirho).copied()
    }

    /// clang's `TokenLexer::Lex` up to macro lookup: the next token with its place and line
    /// flags. Must not be called at the end.
    pub(crate) fn next_chirho(&mut self) -> TokenChirho {
        let first_chirho = self.position_chirho == 0;
        let mut token_chirho = self.tokens_chirho[self.position_chirho];
        self.position_chirho += 1;
        if let Some(place_chirho) = self.place_chirho {
            token_chirho.place_chirho = place_chirho;
        }
        if first_chirho {
            token_chirho.start_of_line_chirho = self.at_start_of_line_chirho;
            token_chirho.leading_space_chirho = self.has_leading_space_chirho;
        } else {
            token_chirho.start_of_line_chirho |= self.at_start_of_line_chirho;
            token_chirho.leading_space_chirho |= self.has_leading_space_chirho;
        }
        self.at_start_of_line_chirho = false;
        self.has_leading_space_chirho = false;
        token_chirho
    }
}
