// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Directives other than conditionals, after clang's `HandleDirective` and its handlers
//! (`clang/lib/Lex/PPDirectives.cpp`, `Pragma.cpp`) in assembler mode: a `#` line that is no
//! known directive is ordinary text, which is what lets Haskell lines such as `#-}` through.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::rc::Rc;

use crate::macro_chirho::{MacroChirho, TokenLexerChirho};
use crate::preprocessor_chirho::{
    EventChirho, MAX_INCLUDE_DEPTH_CHIRHO, PreprocessorChirho, SourceChirho,
};
use crate::printer_chirho::FileChangeChirho;
use crate::token_chirho::{FaultChirho, KindChirho, TokenChirho};

impl PreprocessorChirho<'_> {
    /// clang's `HandleDirective`. `hash_chirho` is the `#` that began the line.
    pub(crate) fn handle_directive_chirho(
        &mut self,
        hash_chirho: TokenChirho,
    ) -> Result<(), FaultChirho> {
        let lexer_chirho = self.file_lexer_chirho()?;
        lexer_chirho.parsing_directive_chirho = true;
        lexer_chirho.keep_whitespace_chirho = false;
        // Whether anything but this directive was read so far, for header guard detection.
        let read_before_chirho = lexer_chirho.include_opt_chirho.has_read_any_tokens_chirho();
        let name_token_chirho = self.lex_unexpanded_chirho()?;
        if name_token_chirho.is_chirho(KindChirho::EodChirho) {
            // The null directive does not count as text outside a header guard.
            self.file_lexer_chirho()?
                .include_opt_chirho
                .set_read_token_chirho(read_before_chirho);
            return Ok(());
        }
        if name_token_chirho.is_chirho(KindChirho::IdentifierChirho) {
            let name_chirho = self
                .buffers_chirho
                .spelling_chirho(&name_token_chirho)
                .into_owned();
            let place_chirho = name_token_chirho.place_chirho;
            if self.in_macro_arguments_chirho
                && matches!(
                    name_chirho.as_str(),
                    "include" | "import" | "include_next" | "__include_macros" | "pragma" | "embed"
                )
            {
                return Err(FaultChirho::at_chirho(
                    place_chirho,
                    format!(
                        "embedding a #{name_chirho} directive within macro arguments is not supported"
                    ),
                ));
            }
            match name_chirho.as_str() {
                "if" => return self.handle_if_chirho(place_chirho.line_chirho, read_before_chirho),
                "ifdef" => return self.handle_ifdef_chirho(place_chirho.line_chirho, false, true),
                "ifndef" => {
                    return self.handle_ifdef_chirho(
                        place_chirho.line_chirho,
                        true,
                        read_before_chirho,
                    );
                }
                "elif" | "elifdef" | "elifndef" => {
                    return self.handle_elif_chirho(&name_token_chirho);
                }
                "else" => return self.handle_else_chirho(&name_token_chirho),
                "endif" => return self.handle_endif_chirho(&name_token_chirho),
                "include" => return self.handle_include_chirho(),
                "define" => return self.handle_define_chirho(),
                "undef" => return self.handle_undef_chirho(),
                "line" => return self.handle_line_chirho(),
                "pragma" => return self.handle_pragma_chirho(),
                "error" | "warning" => {
                    let message_chirho = self.file_lexer_chirho()?.read_to_end_of_line_chirho()?;
                    if name_chirho == "warning" {
                        return Ok(());
                    }
                    return Err(FaultChirho::at_chirho(
                        place_chirho,
                        format!("#error {message_chirho}"),
                    ));
                }
                "__include_macros" | "import" | "include_next" | "ident" | "sccs" | "embed" => {
                    return Err(FaultChirho::at_chirho(
                        place_chirho,
                        format!("the #{name_chirho} directive is not supported"),
                    )
                    .unsupported_chirho());
                }
                _ => {}
            }
        }
        // Not a directive: hand back the `#` and the token after it. The rest of the line
        // is still read as a directive line, so macros in it expand and its whitespace
        // collapses.
        let mut second_chirho = name_token_chirho;
        if second_chirho.is_chirho(KindChirho::HashHashChirho) {
            second_chirho.kind_chirho = KindChirho::UnknownChirho;
        }
        self.stack_chirho.push(SourceChirho::TokensChirho(
            TokenLexerChirho::for_stream_chirho(vec![hash_chirho, second_chirho]),
        ));
        Ok(())
    }

    /// clang's `DiscardUntilEndOfDirective`.
    pub(crate) fn discard_directive_chirho(&mut self) -> Result<(), FaultChirho> {
        loop {
            let token_chirho = self.lex_unexpanded_chirho()?;
            match token_chirho.kind_chirho {
                KindChirho::EodChirho => return Ok(()),
                KindChirho::EofChirho => {
                    return Err(Self::internal_fault_chirho(
                        "a directive ran past the end of its file",
                    ));
                }
                _ => {}
            }
        }
    }

    /// clang's `CheckEndOfDirective`: extra tokens after a directive are only a warning
    /// there, so they are dropped here.
    pub(crate) fn end_directive_chirho(&mut self, expand_chirho: bool) -> Result<(), FaultChirho> {
        let token_chirho = if expand_chirho {
            self.lex_chirho()?
        } else {
            self.lex_unexpanded_chirho()?
        };
        if token_chirho.is_chirho(KindChirho::EodChirho) {
            return Ok(());
        }
        self.discard_directive_chirho()
    }

    /// clang's `ReadMacroName` with `CheckMacroName`. `defining_chirho` is set for
    /// `#define` and `#undef`, which may not name `defined`.
    pub(crate) fn read_macro_name_chirho(
        &mut self,
        defining_chirho: bool,
    ) -> Result<(TokenChirho, String), FaultChirho> {
        let token_chirho = self.lex_unexpanded_chirho()?;
        let fault_chirho = |message_chirho: &str| {
            Err(FaultChirho::at_chirho(
                token_chirho.place_chirho,
                message_chirho,
            ))
        };
        if token_chirho.is_chirho(KindChirho::EodChirho) {
            return fault_chirho("macro name missing");
        }
        if !token_chirho.is_chirho(KindChirho::IdentifierChirho) {
            return fault_chirho("macro name must be an identifier");
        }
        let name_chirho = self
            .buffers_chirho
            .spelling_chirho(&token_chirho)
            .into_owned();
        if defining_chirho && name_chirho == "defined" {
            return fault_chirho("'defined' cannot be used as a macro name");
        }
        Ok((token_chirho, name_chirho))
    }

    /// clang's `HandleDefineDirective` and `ReadOptionalMacroParameterListAndBody`.
    fn handle_define_chirho(&mut self) -> Result<(), FaultChirho> {
        let (_, name_chirho) = self.read_macro_name_chirho(true)?;
        let mut token_chirho = self.lex_unexpanded_chirho()?;
        let mut function_like_chirho = false;
        let mut parameters_chirho = Vec::new();
        if token_chirho.is_chirho(KindChirho::EodChirho) {
            // No body.
        } else if token_chirho.leading_space_chirho {
            token_chirho.leading_space_chirho = false;
        } else if token_chirho.is_chirho(KindChirho::LParenChirho) {
            // A `(` right after the name starts a parameter list.
            function_like_chirho = true;
            parameters_chirho = self.read_parameters_chirho()?;
            token_chirho = self.lex_unexpanded_chirho()?;
        }
        let mut body_chirho = Vec::new();
        while !token_chirho.is_chirho(KindChirho::EodChirho) {
            if function_like_chirho {
                // Traditional mode neither stringifies nor pastes in a function-like body.
                if matches!(
                    token_chirho.kind_chirho,
                    KindChirho::HashChirho | KindChirho::HashHashChirho
                ) {
                    token_chirho.kind_chirho = KindChirho::UnknownChirho;
                }
            } else if token_chirho.is_chirho(KindChirho::HashHashChirho) {
                // clang refuses a `##` at either end of the body and pastes one inside it.
                let at_start_chirho = body_chirho.is_empty();
                let next_chirho = self.lex_unexpanded_chirho()?;
                if at_start_chirho || next_chirho.is_chirho(KindChirho::EodChirho) {
                    return Err(FaultChirho::at_chirho(
                        token_chirho.place_chirho,
                        "'##' cannot appear at either end of a macro expansion",
                    ));
                }
                return Err(FaultChirho::at_chirho(
                    token_chirho.place_chirho,
                    "token pasting with '##' in an object-like macro is not supported",
                )
                .unsupported_chirho());
            }
            body_chirho.push(token_chirho);
            token_chirho = self.lex_unexpanded_chirho()?;
        }
        let body_parameters_chirho = body_chirho
            .iter()
            .map(|body_token_chirho| {
                if !body_token_chirho.is_chirho(KindChirho::IdentifierChirho) {
                    return None;
                }
                let spelling_chirho = self.buffers_chirho.spelling_chirho(body_token_chirho);
                parameters_chirho
                    .iter()
                    .position(|parameter_chirho| parameter_chirho == spelling_chirho.as_ref())
            })
            .collect();
        // A second definition replaces the first, which clang only warns about.
        self.macros_chirho.insert(
            name_chirho.clone(),
            Rc::new(MacroChirho {
                name_chirho,
                function_like_chirho,
                parameters_chirho,
                body_chirho,
                body_parameters_chirho,
                builtin_chirho: None,
                disabled_chirho: std::cell::Cell::new(false),
            }),
        );
        Ok(())
    }

    /// clang's `ReadMacroParameterList`, after the opening parenthesis.
    fn read_parameters_chirho(&mut self) -> Result<Vec<String>, FaultChirho> {
        let mut parameters_chirho: Vec<String> = Vec::new();
        loop {
            let token_chirho = self.lex_unexpanded_chirho()?;
            let fault_chirho = |message_chirho: &str| {
                Err(FaultChirho::at_chirho(
                    token_chirho.place_chirho,
                    message_chirho,
                ))
            };
            match token_chirho.kind_chirho {
                KindChirho::RParenChirho if parameters_chirho.is_empty() => {
                    return Ok(parameters_chirho);
                }
                KindChirho::RParenChirho => {
                    return fault_chirho("expected identifier in macro parameter list");
                }
                KindChirho::EllipsisChirho => {
                    return Err(FaultChirho::at_chirho(
                        token_chirho.place_chirho,
                        "variadic macros are not supported",
                    )
                    .unsupported_chirho());
                }
                KindChirho::EodChirho => {
                    return fault_chirho("missing ')' in macro parameter list");
                }
                KindChirho::IdentifierChirho => {}
                _ => return fault_chirho("invalid token in macro parameter list"),
            }
            let parameter_chirho = self
                .buffers_chirho
                .spelling_chirho(&token_chirho)
                .into_owned();
            if parameters_chirho.contains(&parameter_chirho) {
                return fault_chirho("duplicate macro parameter name");
            }
            parameters_chirho.push(parameter_chirho);
            let next_chirho = self.lex_unexpanded_chirho()?;
            match next_chirho.kind_chirho {
                KindChirho::RParenChirho => return Ok(parameters_chirho),
                KindChirho::CommaChirho => {}
                KindChirho::EllipsisChirho => {
                    return Err(FaultChirho::at_chirho(
                        next_chirho.place_chirho,
                        "variadic macros are not supported",
                    )
                    .unsupported_chirho());
                }
                _ => {
                    return Err(FaultChirho::at_chirho(
                        next_chirho.place_chirho,
                        "expected comma in macro parameter list",
                    ));
                }
            }
        }
    }

    /// clang's `HandleUndefDirective`.
    fn handle_undef_chirho(&mut self) -> Result<(), FaultChirho> {
        let (_, name_chirho) = self.read_macro_name_chirho(true)?;
        self.end_directive_chirho(false)?;
        self.macros_chirho.remove(&name_chirho);
        Ok(())
    }

    /// clang's `HandleIncludeDirective` with `HeaderSearch::ShouldEnterIncludeFile`.
    fn handle_include_chirho(&mut self) -> Result<(), FaultChirho> {
        self.file_lexer_chirho()?.parsing_filename_chirho = true;
        let name_token_chirho = self.lex_chirho()?;
        let place_chirho = name_token_chirho.place_chirho;
        // A name that a macro expands to is not a header name token, and its expansion may
        // still be on the stack. Every error ends the run, so the flag is only cleared on
        // the path that goes on.
        if !name_token_chirho.is_chirho(KindChirho::HeaderNameChirho) {
            // clang goes on to build the name from what a macro left here: a string, or the
            // tokens from a `<` to the next `>` of the line. This crate does not.
            let mut built_chirho = name_token_chirho.is_chirho(KindChirho::StringChirho);
            if name_token_chirho.is_chirho(KindChirho::LessChirho) {
                loop {
                    let token_chirho = self.lex_chirho()?;
                    if token_chirho.is_chirho(KindChirho::GreaterChirho) {
                        built_chirho = true;
                        break;
                    }
                    if matches!(
                        token_chirho.kind_chirho,
                        KindChirho::EodChirho | KindChirho::EofChirho
                    ) {
                        break;
                    }
                }
            }
            if built_chirho {
                return Err(FaultChirho::at_chirho(
                    place_chirho,
                    "an include name built by macros is not supported",
                )
                .unsupported_chirho());
            }
            return Err(FaultChirho::at_chirho(
                place_chirho,
                "expected \"FILENAME\" or <FILENAME>",
            ));
        }
        self.file_lexer_chirho()?.parsing_filename_chirho = false;
        let spelling_chirho = self
            .buffers_chirho
            .spelling_chirho(&name_token_chirho)
            .into_owned();
        let angled_chirho = spelling_chirho.starts_with('<');
        let name_chirho = &spelling_chirho[1..spelling_chirho.len() - 1];
        if name_chirho.is_empty() {
            return Err(FaultChirho::at_chirho(place_chirho, "empty filename"));
        }
        self.end_directive_chirho(true)?;
        let includer_chirho = self.file_lexer_chirho()?;
        let depth_chirho = includer_chirho.depth_chirho + 1;
        let includer_name_chirho = includer_chirho.resolved_name_chirho.clone();
        let Some(found_chirho) =
            self.resolver_chirho
                .resolve_chirho(name_chirho, angled_chirho, &includer_name_chirho)
        else {
            return Err(FaultChirho::at_chirho(
                place_chirho,
                format!("'{name_chirho}' file not found"),
            ));
        };
        // A file marked `#pragma once`, or one whose guard macro is defined, is not entered
        // again, and then no line markers are written for it either.
        if self.once_chirho.contains(&found_chirho.identity_chirho) {
            return Ok(());
        }
        if let Some(guard_chirho) = self.guards_chirho.get(&found_chirho.identity_chirho)
            && self.macros_chirho.contains_key(guard_chirho)
        {
            return Ok(());
        }
        if self.stack_chirho.len() >= MAX_INCLUDE_DEPTH_CHIRHO {
            return Err(FaultChirho::at_chirho(
                place_chirho,
                "#include nested too deeply",
            ));
        }
        self.charge_file_chirho(found_chirho.text_chirho.len(), place_chirho)?;
        let entered_chirho = self.enter_file_chirho(
            &found_chirho.name_chirho,
            &found_chirho.identity_chirho,
            Rc::from(found_chirho.text_chirho),
            depth_chirho,
        );
        let file_chirho = entered_chirho.file_chirho;
        self.events_chirho
            .push(EventChirho::FileChirho(FileChangeChirho::EnterChirho {
                include_line_chirho: place_chirho.line_chirho,
                file_chirho,
            }));
        Ok(())
    }

    /// clang's `HandleLineDirective`, for a decimal line number and an optional file name
    /// without escapes.
    fn handle_line_chirho(&mut self) -> Result<(), FaultChirho> {
        let number_chirho = self.lex_chirho()?;
        let place_chirho = number_chirho.place_chirho;
        let digits_chirho = self
            .buffers_chirho
            .spelling_chirho(&number_chirho)
            .into_owned();
        let line_chirho = digits_chirho
            .bytes()
            .all(|byte_chirho| byte_chirho.is_ascii_digit())
            .then(|| digits_chirho.parse::<u32>().ok())
            .flatten();
        let Some(line_chirho) =
            line_chirho.filter(|_| number_chirho.is_chirho(KindChirho::NumberChirho))
        else {
            return Err(FaultChirho::at_chirho(
                place_chirho,
                "#line directive requires a positive integer argument",
            ));
        };
        let name_token_chirho = self.lex_chirho()?;
        let mut renamed_chirho = None;
        if name_token_chirho.is_chirho(KindChirho::StringChirho) {
            let literal_chirho = self
                .buffers_chirho
                .spelling_chirho(&name_token_chirho)
                .into_owned();
            let name_chirho = &literal_chirho[1..literal_chirho.len() - 1];
            if name_chirho.contains('\\') {
                return Err(FaultChirho::at_chirho(
                    name_token_chirho.place_chirho,
                    "an escape in the file name of a #line directive is not supported",
                )
                .unsupported_chirho());
            }
            renamed_chirho = Some(self.file_index_chirho(name_chirho));
            self.end_directive_chirho(true)?;
        } else if !name_token_chirho.is_chirho(KindChirho::EodChirho) {
            return Err(FaultChirho::at_chirho(
                name_token_chirho.place_chirho,
                "invalid filename for #line directive",
            ));
        }
        let lexer_chirho = self.file_lexer_chirho()?;
        // The line after the one that holds the number is `line_chirho`.
        let marker_line_chirho =
            i64::from(place_chirho.line_chirho) - lexer_chirho.line_delta_chirho;
        lexer_chirho.line_delta_chirho = i64::from(line_chirho) - marker_line_chirho - 1;
        if let Some(file_chirho) = renamed_chirho {
            lexer_chirho.file_chirho = file_chirho;
        }
        let now_chirho = lexer_chirho.current_place_chirho();
        self.events_chirho
            .push(EventChirho::FileChirho(FileChangeChirho::RenameChirho {
                file_chirho: now_chirho.file_chirho,
                line_chirho: now_chirho.line_chirho,
            }));
        Ok(())
    }

    /// clang's `HandlePragmaDirective` for `#pragma once`. Any other pragma would be
    /// printed by clang in a form this crate does not reproduce.
    fn handle_pragma_chirho(&mut self) -> Result<(), FaultChirho> {
        let token_chirho = self.lex_unexpanded_chirho()?;
        let once_chirho = token_chirho.is_chirho(KindChirho::IdentifierChirho)
            && self.buffers_chirho.spelling_chirho(&token_chirho) == "once";
        if !once_chirho {
            return Err(FaultChirho::at_chirho(
                token_chirho.place_chirho,
                "only '#pragma once' is supported",
            )
            .unsupported_chirho());
        }
        self.end_directive_chirho(false)?;
        // In the main file clang ignores it with a warning.
        if self.stack_chirho.len() > 1 {
            let identity_chirho = self.file_lexer_chirho()?.identity_chirho.clone();
            self.once_chirho.insert(identity_chirho);
        }
        Ok(())
    }
}
