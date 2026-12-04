// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The preprocessor's state and its token loop, after clang's `Preprocessor::Lex`,
//! `HandleIdentifier` and `HandleEndOfFile`: a stack of file lexers and token lexers, where
//! the top one supplies the next token.
//!
//! The parts of that loop are its child modules, one for each part of clang's
//! `clang/lib/Lex` they follow: directives, conditionals, `#if` expressions and macro
//! expansion.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

mod conditional_chirho;
mod directive_chirho;
mod expand_chirho;
mod expression_chirho;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::lexer_chirho::{FileLexerChirho, FileRoleChirho, LexedChirho};
use crate::macro_chirho::{BUILTINS_CHIRHO, MacroChirho, TokenLexerChirho};
use crate::printer_chirho::FileChangeChirho;
use crate::token_chirho::{BuffersChirho, FaultChirho, KindChirho, PlaceChirho, TokenChirho};
use crate::{CppErrorChirho, CppErrorKindChirho, IncludeResolverChirho, LimitsChirho};

/// The name clang gives the file of its own definitions and the file that lists the forced
/// includes. A forced include is resolved with it as the including file.
pub const PREDEFINES_NAME_CHIRHO: &str = "<built-in>";

/// The name clang gives the file of the command line's `-D` and `-U` words, one line each.
pub const COMMAND_LINE_NAME_CHIRHO: &str = "<command line>";

/// The three texts clang reads before the main file (`InitializePreprocessor` in
/// `clang/lib/Frontend/InitPreprocessor.cpp`).
pub(crate) struct PredefinesChirho {
    /// One `#define` per macro clang defines by itself.
    pub(crate) builtin_chirho: String,
    /// One `#define` or `#undef` per `-D` or `-U` word.
    pub(crate) command_line_chirho: String,
    /// One `#include` per `-include` word.
    pub(crate) forced_includes_chirho: String,
}

/// clang's limit on nested `#include`s.
pub(crate) const MAX_INCLUDE_DEPTH_CHIRHO: usize = 200;

pub(crate) enum SourceChirho {
    FileChirho(Box<FileLexerChirho>),
    TokensChirho(TokenLexerChirho),
}

/// Something the printer must know before it sees the next token.
pub(crate) enum EventChirho {
    FileChirho(FileChangeChirho),
    /// clang's own definitions and the command line's are read: the forced includes begin,
    /// and after them the main file.
    PredefinesDoneChirho,
}

enum StepChirho {
    /// A token, and whether an identifier is to be looked up as a macro.
    TokenChirho(TokenChirho, bool),
    DirectiveChirho(TokenChirho),
    EndOfFileChirho(TokenChirho),
    EndOfTokensChirho {
        start_of_line_chirho: bool,
        leading_space_chirho: bool,
    },
}

pub(crate) struct PreprocessorChirho<'a> {
    pub(crate) buffers_chirho: BuffersChirho,
    /// Presumed file names. Tokens and faults refer to them by index.
    pub(crate) file_names_chirho: Vec<String>,
    file_indexes_chirho: HashMap<String, u32>,
    pub(crate) macros_chirho: HashMap<String, Rc<MacroChirho>>,
    /// The top entry supplies the next token. The bottom entry is the main file.
    pub(crate) stack_chirho: Vec<SourceChirho>,
    /// clang's `DisableMacroExpansion`.
    pub(crate) disable_expansion_chirho: bool,
    /// clang's `InMacroArgs`.
    pub(crate) in_macro_arguments_chirho: bool,
    pub(crate) events_chirho: Vec<EventChirho>,
    /// Files marked by `#pragma once`, by identity.
    pub(crate) once_chirho: HashSet<String>,
    /// The guard macro of each file whose whole text sits inside one `#ifndef`, by identity.
    pub(crate) guards_chirho: HashMap<String, String>,
    pub(crate) counter_chirho: u32,
    pub(crate) pre_expansion_depth_chirho: u32,
    pub(crate) resolver_chirho: &'a dyn IncludeResolverChirho,
    limits_chirho: LimitsChirho,
    /// Work done so far, in the units of [`LimitsChirho::max_work_chirho`].
    work_chirho: u64,
    /// Bytes of every text entered so far.
    file_bytes_chirho: u64,
    /// Where the latest token was, for a fault that has no place of its own.
    last_place_chirho: PlaceChirho,
}

impl<'a> PreprocessorChirho<'a> {
    /// Sets up the main file with clang's three texts on top of it, as clang's
    /// `EnterMainSourceFile` does: its own definitions are read first, then the command
    /// line's, then the forced includes, then the main file.
    pub(crate) fn new_chirho(
        main_name_chirho: &str,
        main_text_chirho: &str,
        predefines_chirho: PredefinesChirho,
        resolver_chirho: &'a dyn IncludeResolverChirho,
        limits_chirho: LimitsChirho,
    ) -> Self {
        let mut preprocessor_chirho = Self {
            buffers_chirho: BuffersChirho::default(),
            file_names_chirho: Vec::new(),
            file_indexes_chirho: HashMap::new(),
            macros_chirho: HashMap::new(),
            stack_chirho: Vec::new(),
            disable_expansion_chirho: false,
            in_macro_arguments_chirho: false,
            events_chirho: Vec::new(),
            once_chirho: HashSet::new(),
            guards_chirho: HashMap::new(),
            counter_chirho: 0,
            pre_expansion_depth_chirho: 0,
            resolver_chirho,
            limits_chirho,
            work_chirho: 0,
            file_bytes_chirho: 0,
            last_place_chirho: PlaceChirho::default(),
        };
        for (name_chirho, builtin_chirho) in BUILTINS_CHIRHO {
            preprocessor_chirho.macros_chirho.insert(
                (*name_chirho).to_owned(),
                Rc::new(MacroChirho::builtin_chirho(name_chirho, *builtin_chirho)),
            );
        }
        preprocessor_chirho.enter_file_chirho(
            main_name_chirho,
            main_name_chirho,
            Rc::from(main_text_chirho),
            0,
        );
        // The last one entered is read first.
        for (name_chirho, text_chirho, role_chirho) in [
            (
                PREDEFINES_NAME_CHIRHO,
                predefines_chirho.forced_includes_chirho,
                FileRoleChirho::OrdinaryChirho,
            ),
            (
                COMMAND_LINE_NAME_CHIRHO,
                predefines_chirho.command_line_chirho,
                FileRoleChirho::CommandLineChirho,
            ),
            (
                PREDEFINES_NAME_CHIRHO,
                predefines_chirho.builtin_chirho,
                FileRoleChirho::BuiltinChirho,
            ),
        ] {
            let lexer_chirho = preprocessor_chirho.enter_file_chirho(
                name_chirho,
                name_chirho,
                Rc::from(text_chirho),
                0,
            );
            lexer_chirho.role_chirho = role_chirho;
        }
        preprocessor_chirho
    }

    /// Counts work against the run's limit. One unit is one turn of the token loop, one
    /// token put into an expansion, or one byte of text a builtin macro writes.
    pub(crate) fn charge_work_chirho(&mut self, units_chirho: u64) -> Result<(), FaultChirho> {
        self.work_chirho = self.work_chirho.saturating_add(units_chirho);
        if self.work_chirho > self.limits_chirho.max_work_chirho {
            return Err(FaultChirho::at_chirho(
                self.last_place_chirho,
                format!(
                    "the work limit of {} steps was reached",
                    self.limits_chirho.max_work_chirho
                ),
            )
            .limit_chirho());
        }
        Ok(())
    }

    /// Counts the text of a file that is about to be entered against the run's limit.
    pub(crate) fn charge_file_chirho(
        &mut self,
        bytes_chirho: usize,
        place_chirho: PlaceChirho,
    ) -> Result<(), FaultChirho> {
        self.file_bytes_chirho = self.file_bytes_chirho.saturating_add(bytes_chirho as u64);
        if self.file_bytes_chirho > self.limits_chirho.max_file_bytes_chirho {
            return Err(FaultChirho::at_chirho(
                place_chirho,
                format!(
                    "the limit of {} bytes of source text was reached",
                    self.limits_chirho.max_file_bytes_chirho
                ),
            )
            .limit_chirho());
        }
        Ok(())
    }

    /// A fault as the error a caller sees, with the file named.
    pub(crate) fn error_chirho(&self, fault_chirho: FaultChirho) -> CppErrorChirho {
        CppErrorChirho {
            file_chirho: self.file_names_chirho[fault_chirho.file_chirho as usize].clone(),
            line_chirho: fault_chirho.line_chirho,
            kind_chirho: fault_chirho.kind_chirho,
            message_chirho: fault_chirho.message_chirho,
        }
    }

    /// A limit that the printed text reached, placed at the latest token.
    pub(crate) fn output_limit_chirho(&self) -> CppErrorChirho {
        self.error_chirho(
            FaultChirho::at_chirho(
                self.last_place_chirho,
                format!(
                    "the limit of {} bytes of output was reached",
                    self.limits_chirho.max_output_bytes_chirho
                ),
            )
            .limit_chirho(),
        )
    }

    /// Puts a lexer for a file on top of the stack and returns it.
    pub(crate) fn enter_file_chirho(
        &mut self,
        name_chirho: &str,
        identity_chirho: &str,
        text_chirho: Rc<str>,
        depth_chirho: u32,
    ) -> &mut FileLexerChirho {
        let file_chirho = self.file_index_chirho(name_chirho);
        let buffer_chirho = self.buffers_chirho.add_chirho(Rc::clone(&text_chirho));
        self.stack_chirho.push(SourceChirho::FileChirho(Box::new(
            FileLexerChirho::new_chirho(
                buffer_chirho,
                text_chirho,
                file_chirho,
                depth_chirho,
                name_chirho.to_owned(),
                identity_chirho.to_owned(),
            ),
        )));
        match self.stack_chirho.last_mut() {
            Some(SourceChirho::FileChirho(lexer_chirho)) => lexer_chirho,
            _ => unreachable!("a file lexer was just pushed"),
        }
    }

    pub(crate) fn file_index_chirho(&mut self, name_chirho: &str) -> u32 {
        if let Some(index_chirho) = self.file_indexes_chirho.get(name_chirho) {
            return *index_chirho;
        }
        let index_chirho = self.file_names_chirho.len() as u32;
        self.file_names_chirho.push(name_chirho.to_owned());
        self.file_indexes_chirho
            .insert(name_chirho.to_owned(), index_chirho);
        index_chirho
    }

    /// A failure of this crate's own bookkeeping, not of the source text.
    pub(crate) fn internal_fault_chirho(message_chirho: &str) -> FaultChirho {
        FaultChirho {
            file_chirho: 0,
            line_chirho: 0,
            kind_chirho: CppErrorKindChirho::InternalChirho,
            message_chirho: format!("internal preprocessor error: {message_chirho}"),
        }
    }

    /// The file lexer on top of the stack. Directives are only ever handled there.
    pub(crate) fn file_lexer_chirho(&mut self) -> Result<&mut FileLexerChirho, FaultChirho> {
        match self.stack_chirho.last_mut() {
            Some(SourceChirho::FileChirho(lexer_chirho)) => Ok(lexer_chirho),
            _ => Err(Self::internal_fault_chirho(
                "a file was expected on top of the lexer stack",
            )),
        }
    }

    /// The macro an identifier token names, if any.
    pub(crate) fn macro_of_chirho(&self, token_chirho: &TokenChirho) -> Option<Rc<MacroChirho>> {
        if !token_chirho.is_chirho(KindChirho::IdentifierChirho) {
            return None;
        }
        self.macros_chirho
            .get(self.buffers_chirho.spelling_chirho(token_chirho).as_ref())
            .cloned()
    }

    /// clang's `Preprocessor::Lex`: the next token after directives and macro expansion.
    pub(crate) fn lex_chirho(&mut self) -> Result<TokenChirho, FaultChirho> {
        loop {
            self.charge_work_chirho(1)?;
            let step_chirho = match self.stack_chirho.last_mut() {
                Some(SourceChirho::FileChirho(lexer_chirho)) => {
                    // A lexer that is skipping a conditional block hands out raw tokens.
                    let lookup_chirho = !lexer_chirho.raw_chirho;
                    match lexer_chirho.lex_chirho()? {
                        LexedChirho::TokenChirho(token_chirho) => {
                            StepChirho::TokenChirho(token_chirho, lookup_chirho)
                        }
                        LexedChirho::DirectiveChirho(hash_chirho) => {
                            StepChirho::DirectiveChirho(hash_chirho)
                        }
                        LexedChirho::EndOfFileChirho(token_chirho) => {
                            StepChirho::EndOfFileChirho(token_chirho)
                        }
                    }
                }
                Some(SourceChirho::TokensChirho(tokens_chirho)) => {
                    if tokens_chirho.at_end_chirho() {
                        if let Some(macro_chirho) = &tokens_chirho.macro_chirho {
                            macro_chirho.disabled_chirho.set(false);
                        }
                        StepChirho::EndOfTokensChirho {
                            start_of_line_chirho: tokens_chirho.at_start_of_line_chirho,
                            leading_space_chirho: tokens_chirho.has_leading_space_chirho
                                || tokens_chirho.next_gets_space_chirho,
                        }
                    } else {
                        StepChirho::TokenChirho(tokens_chirho.next_chirho(), true)
                    }
                }
                None => return Err(Self::internal_fault_chirho("the lexer stack is empty")),
            };
            match step_chirho {
                StepChirho::TokenChirho(token_chirho, lookup_chirho) => {
                    self.last_place_chirho = token_chirho.place_chirho;
                    if !lookup_chirho || !token_chirho.is_chirho(KindChirho::IdentifierChirho) {
                        return Ok(token_chirho);
                    }
                    if let Some(found_chirho) = self.handle_identifier_chirho(token_chirho)? {
                        return Ok(found_chirho);
                    }
                }
                StepChirho::DirectiveChirho(hash_chirho) => {
                    self.handle_directive_chirho(hash_chirho)?
                }
                StepChirho::EndOfFileChirho(token_chirho) => {
                    if let Some(end_chirho) = self.handle_end_of_file_chirho(token_chirho)? {
                        return Ok(end_chirho);
                    }
                }
                StepChirho::EndOfTokensChirho {
                    start_of_line_chirho,
                    leading_space_chirho,
                } => {
                    self.stack_chirho.pop();
                    self.propagate_chirho(start_of_line_chirho, leading_space_chirho);
                }
            }
        }
    }

    /// clang's `LexUnexpandedToken`.
    pub(crate) fn lex_unexpanded_chirho(&mut self) -> Result<TokenChirho, FaultChirho> {
        let saved_chirho = self.disable_expansion_chirho;
        self.disable_expansion_chirho = true;
        let token_chirho = self.lex_chirho();
        self.disable_expansion_chirho = saved_chirho;
        token_chirho
    }

    /// clang's `PropagateLineStartLeadingSpaceInfo`: the lexer now on top continues with the
    /// line flags of whatever just ended above it.
    pub(crate) fn propagate_chirho(
        &mut self,
        start_of_line_chirho: bool,
        leading_space_chirho: bool,
    ) {
        match self.stack_chirho.last_mut() {
            Some(SourceChirho::FileChirho(lexer_chirho)) => {
                lexer_chirho.at_start_of_line_chirho = start_of_line_chirho;
                lexer_chirho.has_leading_space_chirho = leading_space_chirho;
            }
            Some(SourceChirho::TokensChirho(tokens_chirho)) => {
                tokens_chirho.at_start_of_line_chirho = start_of_line_chirho;
                tokens_chirho.has_leading_space_chirho = leading_space_chirho;
            }
            None => {}
        }
    }

    /// clang's `HandleEndOfFile`. The main file yields its end token. An included file is
    /// left, its header guard is remembered, and lexing goes on in the file that included it.
    fn handle_end_of_file_chirho(
        &mut self,
        result_chirho: TokenChirho,
    ) -> Result<Option<TokenChirho>, FaultChirho> {
        if self.stack_chirho.len() == 1 {
            return Ok(Some(self.file_lexer_chirho()?.end_of_file_token_chirho()));
        }
        let Some(SourceChirho::FileChirho(ended_chirho)) = self.stack_chirho.pop() else {
            return Err(Self::internal_fault_chirho("a token list ended as a file"));
        };
        if let Some(guard_chirho) = ended_chirho.include_opt_chirho.controlling_macro_chirho() {
            self.guards_chirho.insert(
                ended_chirho.identity_chirho.clone(),
                guard_chirho.to_owned(),
            );
        }
        self.propagate_chirho(
            result_chirho.start_of_line_chirho,
            result_chirho.leading_space_chirho,
        );
        match ended_chirho.role_chirho {
            FileRoleChirho::BuiltinChirho => {}
            FileRoleChirho::CommandLineChirho => {
                self.events_chirho.push(EventChirho::PredefinesDoneChirho);
            }
            FileRoleChirho::OrdinaryChirho => {
                let place_chirho = self.file_lexer_chirho()?.current_place_chirho();
                self.events_chirho
                    .push(EventChirho::FileChirho(FileChangeChirho::ExitChirho {
                        file_chirho: place_chirho.file_chirho,
                        line_chirho: place_chirho.line_chirho,
                    }));
            }
        }
        Ok(None)
    }

    /// clang's `HandleIdentifier`. Returns nothing when the identifier was a macro whose
    /// expansion is now on the stack.
    fn handle_identifier_chirho(
        &mut self,
        mut identifier_chirho: TokenChirho,
    ) -> Result<Option<TokenChirho>, FaultChirho> {
        let Some(macro_chirho) = self.macro_of_chirho(&identifier_chirho) else {
            return Ok(Some(identifier_chirho));
        };
        if self.disable_expansion_chirho {
            return Ok(Some(identifier_chirho));
        }
        if identifier_chirho.disable_expand_chirho || macro_chirho.disabled_chirho.get() {
            // C99 6.10.3.4p2: a name met while its own macro is expanding never expands.
            identifier_chirho.disable_expand_chirho = true;
        } else if !macro_chirho.function_like_chirho || self.next_is_left_paren_chirho()? {
            return self.expand_macro_chirho(identifier_chirho, macro_chirho);
        }
        Ok(Some(identifier_chirho))
    }

    /// clang's `isNextPPTokenOneOf(tok::l_paren)`. A token list that has ended is looked
    /// past. The end of a file is not.
    fn next_is_left_paren_chirho(&mut self) -> Result<bool, FaultChirho> {
        for source_chirho in self.stack_chirho.iter_mut().rev() {
            let (peeked_chirho, file_chirho) = match source_chirho {
                SourceChirho::FileChirho(lexer_chirho) => (lexer_chirho.peek_chirho()?, true),
                SourceChirho::TokensChirho(tokens_chirho) => (tokens_chirho.peek_chirho(), false),
            };
            if let Some(token_chirho) = peeked_chirho {
                return Ok(token_chirho.is_chirho(KindChirho::LParenChirho));
            }
            if file_chirho {
                return Ok(false);
            }
        }
        Ok(false)
    }
}
