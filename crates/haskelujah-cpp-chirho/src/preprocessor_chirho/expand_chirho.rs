// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Macro expansion, after clang's `HandleMacroExpandedIdentifier`,
//! `ReadMacroCallArgumentList`, `ExpandBuiltinMacro` (`clang/lib/Lex/PPMacroExpansion.cpp`)
//! and `TokenLexer::ExpandFunctionArguments` in traditional mode, where a macro body is
//! never stringified or pasted.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::rc::Rc;

use crate::macro_chirho::{BuiltinChirho, MacroChirho, TokenLexerChirho};
use crate::preprocessor_chirho::{PreprocessorChirho, SourceChirho};
use crate::printer_chirho::stringify_chirho;
use crate::token_chirho::{FaultChirho, KindChirho, TokenChirho};

/// How deeply macro calls may nest inside macro arguments. clang has no limit; this one
/// keeps the recursion here bounded.
const MAX_PRE_EXPANSION_DEPTH_CHIRHO: u32 = 256;

impl PreprocessorChirho<'_> {
    /// clang's `HandleMacroExpandedIdentifier`. Returns the token that replaces the
    /// identifier, or nothing when the expansion is read from the stack instead.
    pub(crate) fn expand_macro_chirho(
        &mut self,
        identifier_chirho: TokenChirho,
        macro_chirho: Rc<MacroChirho>,
    ) -> Result<Option<TokenChirho>, FaultChirho> {
        // A macro used on an `#if !defined(X)` line means the line is no plain header guard.
        if let Some(SourceChirho::FileChirho(lexer_chirho)) = self.stack_chirho.last_mut() {
            lexer_chirho.include_opt_chirho.expanded_macro_chirho();
        }
        if let Some(builtin_chirho) = macro_chirho.builtin_chirho {
            return self
                .expand_builtin_chirho(
                    &identifier_chirho,
                    &macro_chirho.name_chirho,
                    builtin_chirho,
                )
                .map(Some);
        }
        // Every token of the expansion is placed at the identifier. `__LINE__` reads the
        // line where the invocation ends.
        let mut place_chirho = identifier_chirho.place_chirho;
        let mut arguments_chirho = Vec::new();
        if macro_chirho.function_like_chirho {
            self.in_macro_arguments_chirho = true;
            let read_chirho = self.read_arguments_chirho(&identifier_chirho, &macro_chirho);
            self.in_macro_arguments_chirho = false;
            let (found_chirho, close_chirho) = read_chirho?;
            arguments_chirho = found_chirho;
            place_chirho.end_line_chirho = close_chirho.place_chirho.end_line_chirho;
        }
        if macro_chirho.body_chirho.is_empty() {
            // As if an expansion had been entered and left at once.
            self.propagate_chirho(
                identifier_chirho.start_of_line_chirho,
                identifier_chirho.leading_space_chirho,
            );
            return Ok(None);
        }
        if macro_chirho.body_chirho.len() == 1 && self.expands_to_itself_chirho(&macro_chirho) {
            let mut token_chirho = macro_chirho.body_chirho[0];
            token_chirho.start_of_line_chirho = identifier_chirho.start_of_line_chirho;
            token_chirho.leading_space_chirho = identifier_chirho.leading_space_chirho;
            token_chirho.place_chirho = place_chirho;
            if let Some(named_chirho) = self.macro_of_chirho(&token_chirho)
                && (named_chirho.disabled_chirho.get() || Rc::ptr_eq(&named_chirho, &macro_chirho))
            {
                token_chirho.disable_expand_chirho = true;
            }
            return Ok(Some(token_chirho));
        }
        // The expansion is paid for before it is built, so that it cannot outgrow the
        // run's work limit unnoticed.
        self.charge_work_chirho(macro_chirho.body_chirho.len() as u64)?;
        // Arguments are expanded while the macro itself may still be named in them.
        let (tokens_chirho, next_gets_space_chirho) =
            if macro_chirho.function_like_chirho && !macro_chirho.parameters_chirho.is_empty() {
                self.substitute_arguments_chirho(&macro_chirho, &arguments_chirho)?
            } else {
                (macro_chirho.body_chirho.clone(), false)
            };
        macro_chirho.disabled_chirho.set(true);
        self.stack_chirho.push(SourceChirho::TokensChirho(
            TokenLexerChirho::for_macro_chirho(
                &identifier_chirho,
                place_chirho,
                macro_chirho,
                tokens_chirho,
                next_gets_space_chirho,
            ),
        ));
        Ok(None)
    }

    /// clang's `isTrivialSingleTokenExpansion`: the single body token is the whole result,
    /// with nothing left to substitute or expand.
    fn expands_to_itself_chirho(&self, macro_chirho: &MacroChirho) -> bool {
        let token_chirho = &macro_chirho.body_chirho[0];
        if !token_chirho.is_chirho(KindChirho::IdentifierChirho) {
            return true;
        }
        let name_chirho = self.buffers_chirho.spelling_chirho(token_chirho);
        if let Some(named_chirho) = self.macros_chirho.get(name_chirho.as_ref())
            && !named_chirho.disabled_chirho.get()
            && name_chirho != macro_chirho.name_chirho.as_str()
        {
            return false;
        }
        macro_chirho.body_parameters_chirho[0].is_none()
    }

    /// clang's `ReadMacroCallArgumentList`: the unexpanded tokens of each argument, and the
    /// closing parenthesis. The opening parenthesis is the next token.
    fn read_arguments_chirho(
        &mut self,
        name_chirho: &TokenChirho,
        macro_chirho: &MacroChirho,
    ) -> Result<(Vec<Vec<TokenChirho>>, TokenChirho), FaultChirho> {
        let fault_chirho =
            |message_chirho: &str| FaultChirho::at_chirho(name_chirho.place_chirho, message_chirho);
        let mut token_chirho = self.lex_unexpanded_chirho()?;
        if !token_chirho.is_chirho(KindChirho::LParenChirho) {
            return Err(Self::internal_fault_chirho(
                "a macro call does not start with '('",
            ));
        }
        let mut arguments_chirho: Vec<Vec<TokenChirho>> = Vec::new();
        while !token_chirho.is_chirho(KindChirho::RParenChirho) {
            let mut argument_chirho = Vec::new();
            let mut nesting_chirho = 0u32;
            loop {
                token_chirho = self.lex_unexpanded_chirho()?;
                match token_chirho.kind_chirho {
                    KindChirho::EofChirho | KindChirho::EodChirho => {
                        return Err(fault_chirho("unterminated function-like macro invocation"));
                    }
                    KindChirho::RParenChirho => {
                        if nesting_chirho == 0 {
                            break;
                        }
                        nesting_chirho -= 1;
                    }
                    KindChirho::LParenChirho => nesting_chirho += 1,
                    KindChirho::CommaChirho if nesting_chirho == 0 => break,
                    KindChirho::CommentChirho => continue,
                    KindChirho::IdentifierChirho => {
                        // Reading arguments can run past the end of an expansion and enable
                        // its macro again. A name that is disabled now must stay unexpanded.
                        if self
                            .macro_of_chirho(&token_chirho)
                            .is_some_and(|named_chirho| named_chirho.disabled_chirho.get())
                        {
                            token_chirho.disable_expand_chirho = true;
                        }
                    }
                    _ => {}
                }
                argument_chirho.push(token_chirho);
            }
            // `F()` has no arguments at all, not one empty argument.
            if arguments_chirho.is_empty()
                && argument_chirho.is_empty()
                && token_chirho.is_chirho(KindChirho::RParenChirho)
            {
                break;
            }
            arguments_chirho.push(argument_chirho);
        }
        let expected_chirho = macro_chirho.parameters_chirho.len();
        if arguments_chirho.len() > expected_chirho {
            return Err(fault_chirho(
                "too many arguments provided to function-like macro invocation",
            ));
        }
        if arguments_chirho.len() < expected_chirho {
            if !arguments_chirho.is_empty() || expected_chirho != 1 {
                return Err(fault_chirho(
                    "too few arguments provided to function-like macro invocation",
                ));
            }
            // `F()` for a macro of one parameter passes one empty argument.
            arguments_chirho.push(Vec::new());
        }
        Ok((arguments_chirho, token_chirho))
    }

    /// clang's `ExpandFunctionArguments` in traditional mode: the body with each parameter
    /// replaced by its fully expanded argument. Also returns whether the token that follows
    /// the expansion gets a leading space.
    fn substitute_arguments_chirho(
        &mut self,
        macro_chirho: &MacroChirho,
        arguments_chirho: &[Vec<TokenChirho>],
    ) -> Result<(Vec<TokenChirho>, bool), FaultChirho> {
        let mut expanded_chirho: Vec<Option<Vec<TokenChirho>>> = vec![None; arguments_chirho.len()];
        let mut result_chirho = Vec::new();
        let mut next_gets_space_chirho = false;
        for (index_chirho, body_token_chirho) in macro_chirho.body_chirho.iter().enumerate() {
            if index_chirho != 0 && body_token_chirho.leading_space_chirho {
                next_gets_space_chirho = true;
            }
            let Some(parameter_chirho) = macro_chirho.body_parameters_chirho[index_chirho] else {
                let mut token_chirho = *body_token_chirho;
                if next_gets_space_chirho {
                    token_chirho.leading_space_chirho = true;
                    next_gets_space_chirho = false;
                }
                result_chirho.push(token_chirho);
                continue;
            };
            if expanded_chirho[parameter_chirho].is_none() {
                let argument_chirho = &arguments_chirho[parameter_chirho];
                let names_macro_chirho = argument_chirho
                    .iter()
                    .any(|token_chirho| self.macro_of_chirho(token_chirho).is_some());
                expanded_chirho[parameter_chirho] = Some(if names_macro_chirho {
                    self.pre_expand_chirho(argument_chirho)?
                } else {
                    argument_chirho.clone()
                });
            }
            let tokens_chirho = expanded_chirho[parameter_chirho]
                .as_deref()
                .unwrap_or_default();
            if tokens_chirho.is_empty() {
                // An empty argument leaves the pending space for the token after it.
                continue;
            }
            self.charge_work_chirho(tokens_chirho.len() as u64)?;
            let first_chirho = result_chirho.len();
            result_chirho.extend(tokens_chirho.iter().map(|token_chirho| {
                let mut token_chirho = *token_chirho;
                if token_chirho.is_chirho(KindChirho::HashHashChirho) {
                    token_chirho.kind_chirho = KindChirho::UnknownChirho;
                }
                token_chirho
            }));
            // The first token stands where the parameter stood.
            result_chirho[first_chirho].leading_space_chirho = next_gets_space_chirho;
            result_chirho[first_chirho].start_of_line_chirho = false;
            next_gets_space_chirho = false;
        }
        Ok((result_chirho, next_gets_space_chirho))
    }

    /// clang's `MacroArgs::getPreExpArgument`: an argument with every macro in it expanded,
    /// read back through the token loop from a stream that ends in a marker.
    fn pre_expand_chirho(
        &mut self,
        argument_chirho: &[TokenChirho],
    ) -> Result<Vec<TokenChirho>, FaultChirho> {
        if self.pre_expansion_depth_chirho >= MAX_PRE_EXPANSION_DEPTH_CHIRHO {
            let place_chirho = argument_chirho
                .first()
                .map(|token_chirho| token_chirho.place_chirho);
            return Err(FaultChirho::at_chirho(
                place_chirho.unwrap_or_default(),
                "macro calls are nested too deeply inside macro arguments",
            )
            .limit_chirho());
        }
        self.charge_work_chirho(argument_chirho.len() as u64)?;
        let mut stream_chirho = argument_chirho.to_vec();
        let mut marker_chirho = TokenChirho::start_chirho();
        marker_chirho.kind_chirho = KindChirho::EofChirho;
        stream_chirho.push(marker_chirho);
        self.stack_chirho.push(SourceChirho::TokensChirho(
            TokenLexerChirho::for_stream_chirho(stream_chirho),
        ));
        self.pre_expansion_depth_chirho += 1;
        let mut expanded_chirho = Vec::new();
        let outcome_chirho = loop {
            match self.lex_chirho() {
                Ok(token_chirho) if token_chirho.is_chirho(KindChirho::EofChirho) => break Ok(()),
                Ok(token_chirho) => expanded_chirho.push(token_chirho),
                Err(fault_chirho) => break Err(fault_chirho),
            }
        };
        self.pre_expansion_depth_chirho -= 1;
        outcome_chirho?;
        // The marker was the stream's last token, so the stream is on top again.
        self.stack_chirho.pop();
        Ok(expanded_chirho)
    }

    /// clang's `ExpandBuiltinMacro`: the identifier becomes a freshly written token.
    fn expand_builtin_chirho(
        &mut self,
        identifier_chirho: &TokenChirho,
        name_chirho: &str,
        builtin_chirho: BuiltinChirho,
    ) -> Result<TokenChirho, FaultChirho> {
        let place_chirho = identifier_chirho.place_chirho;
        let (text_chirho, kind_chirho) = match builtin_chirho {
            BuiltinChirho::LineChirho => (
                place_chirho.end_line_chirho.to_string(),
                KindChirho::NumberChirho,
            ),
            BuiltinChirho::FileChirho => {
                let file_chirho = &self.file_names_chirho[place_chirho.file_chirho as usize];
                (
                    format!("\"{}\"", stringify_chirho(file_chirho)),
                    KindChirho::StringChirho,
                )
            }
            BuiltinChirho::CounterChirho => {
                let value_chirho = self.counter_chirho;
                self.counter_chirho += 1;
                (value_chirho.to_string(), KindChirho::NumberChirho)
            }
            BuiltinChirho::IncludeLevelChirho => (
                place_chirho.depth_chirho.to_string(),
                KindChirho::NumberChirho,
            ),
            BuiltinChirho::UnsupportedChirho => {
                return Err(FaultChirho::at_chirho(
                    place_chirho,
                    format!("the builtin macro '{name_chirho}' is not supported"),
                )
                .unsupported_chirho());
            }
        };
        // Each use writes a small text of its own, which stays until the run ends.
        self.charge_work_chirho(text_chirho.len() as u64)?;
        let mut token_chirho = TokenChirho::start_chirho();
        token_chirho.kind_chirho = kind_chirho;
        token_chirho.length_chirho = text_chirho.len() as u32;
        token_chirho.buffer_chirho = self.buffers_chirho.add_chirho(Rc::from(text_chirho));
        token_chirho.start_of_line_chirho = identifier_chirho.start_of_line_chirho;
        token_chirho.leading_space_chirho = identifier_chirho.leading_space_chirho;
        token_chirho.place_chirho = place_chirho;
        Ok(token_chirho)
    }
}
