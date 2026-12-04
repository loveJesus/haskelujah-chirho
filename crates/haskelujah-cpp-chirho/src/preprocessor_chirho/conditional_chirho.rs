// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Conditional directives and the skipping of excluded blocks, after clang's
//! `HandleIfDirective`, `HandleIfdefDirective`, `HandleElifFamilyDirective`,
//! `HandleElseDirective`, `HandleEndifDirective` and `SkipExcludedConditionalBlock`
//! (`clang/lib/Lex/PPDirectives.cpp`).
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use crate::lexer_chirho::ConditionalChirho;
use crate::preprocessor_chirho::PreprocessorChirho;
use crate::token_chirho::{FaultChirho, KindChirho, TokenChirho};

impl PreprocessorChirho<'_> {
    /// Opens a conditional whose first branch is taken.
    fn enter_conditional_chirho(&mut self, line_chirho: u32) -> Result<(), FaultChirho> {
        self.file_lexer_chirho()?
            .conditionals_chirho
            .push(ConditionalChirho {
                was_skipping_chirho: false,
                found_non_skip_chirho: true,
                found_else_chirho: false,
                line_chirho,
            });
        Ok(())
    }

    /// Tells header guard detection about a conditional that opens outside any other.
    /// `guard_chirho` is the macro of an `#ifndef` that could be the file's guard.
    fn note_top_level_chirho(&mut self, guard_chirho: Option<String>) -> Result<(), FaultChirho> {
        let lexer_chirho = self.file_lexer_chirho()?;
        if lexer_chirho.conditionals_chirho.is_empty() {
            match guard_chirho {
                Some(macro_chirho) => lexer_chirho
                    .include_opt_chirho
                    .enter_top_level_ifndef_chirho(macro_chirho),
                None => lexer_chirho
                    .include_opt_chirho
                    .enter_top_level_conditional_chirho(),
            }
        }
        Ok(())
    }

    /// clang's `HandleIfDirective`.
    pub(crate) fn handle_if_chirho(
        &mut self,
        line_chirho: u32,
        read_before_chirho: bool,
    ) -> Result<(), FaultChirho> {
        let (true_chirho, not_defined_chirho) = self.evaluate_condition_chirho()?;
        // `#if !defined(X)` as the first thing in a file is a header guard, like `#ifndef X`.
        let guard_chirho = not_defined_chirho.filter(|_| !read_before_chirho && true_chirho);
        self.note_top_level_chirho(guard_chirho)?;
        if true_chirho {
            self.enter_conditional_chirho(line_chirho)
        } else {
            self.skip_block_chirho(line_chirho, false, false)
        }
    }

    /// clang's `HandleIfdefDirective`. `#ifdef` passes `read_before_chirho` as true, since
    /// it can never be a header guard.
    pub(crate) fn handle_ifdef_chirho(
        &mut self,
        line_chirho: u32,
        ifndef_chirho: bool,
        read_before_chirho: bool,
    ) -> Result<(), FaultChirho> {
        let (_, name_chirho) = self.read_macro_name_chirho(false)?;
        self.end_directive_chirho(false)?;
        let defined_chirho = self.macros_chirho.contains_key(&name_chirho);
        let guard_chirho = (!read_before_chirho && !defined_chirho).then_some(name_chirho);
        self.note_top_level_chirho(guard_chirho)?;
        if defined_chirho != ifndef_chirho {
            self.enter_conditional_chirho(line_chirho)
        } else {
            self.skip_block_chirho(line_chirho, false, false)
        }
    }

    /// Closes the innermost conditional for `#elif`, `#else` or `#endif`.
    fn leave_conditional_chirho(
        &mut self,
        directive_chirho: &TokenChirho,
        name_chirho: &str,
    ) -> Result<ConditionalChirho, FaultChirho> {
        self.file_lexer_chirho()?
            .conditionals_chirho
            .pop()
            .ok_or_else(|| {
                FaultChirho::at_chirho(
                    directive_chirho.place_chirho,
                    format!("#{name_chirho} without #if"),
                )
            })
    }

    /// clang's `HandleElifFamilyDirective`: the branch before it was taken, so this one and
    /// the rest of the conditional are skipped whatever the condition says.
    pub(crate) fn handle_elif_chirho(
        &mut self,
        directive_chirho: &TokenChirho,
    ) -> Result<(), FaultChirho> {
        self.discard_directive_chirho()?;
        let conditional_chirho = self.leave_conditional_chirho(directive_chirho, "elif")?;
        self.note_top_level_chirho(None)?;
        if conditional_chirho.found_else_chirho {
            return Err(FaultChirho::at_chirho(
                directive_chirho.place_chirho,
                "#elif after #else",
            ));
        }
        self.skip_block_chirho(conditional_chirho.line_chirho, true, false)
    }

    /// clang's `HandleElseDirective`.
    pub(crate) fn handle_else_chirho(
        &mut self,
        directive_chirho: &TokenChirho,
    ) -> Result<(), FaultChirho> {
        self.end_directive_chirho(false)?;
        let conditional_chirho = self.leave_conditional_chirho(directive_chirho, "else")?;
        self.note_top_level_chirho(None)?;
        if conditional_chirho.found_else_chirho {
            return Err(FaultChirho::at_chirho(
                directive_chirho.place_chirho,
                "#else after #else",
            ));
        }
        self.skip_block_chirho(conditional_chirho.line_chirho, true, true)
    }

    /// clang's `HandleEndifDirective`.
    pub(crate) fn handle_endif_chirho(
        &mut self,
        directive_chirho: &TokenChirho,
    ) -> Result<(), FaultChirho> {
        self.end_directive_chirho(false)?;
        self.leave_conditional_chirho(directive_chirho, "endif")?;
        let lexer_chirho = self.file_lexer_chirho()?;
        if lexer_chirho.conditionals_chirho.is_empty() {
            lexer_chirho
                .include_opt_chirho
                .exit_top_level_conditional_chirho();
        }
        Ok(())
    }

    /// The innermost open conditional of the file being skipped.
    fn innermost_chirho(&mut self) -> Result<&mut ConditionalChirho, FaultChirho> {
        self.file_lexer_chirho()?
            .conditionals_chirho
            .last_mut()
            .ok_or_else(|| Self::internal_fault_chirho("skipping outside a conditional"))
    }

    fn set_raw_chirho(&mut self, raw_chirho: bool) -> Result<(), FaultChirho> {
        self.file_lexer_chirho()?.raw_chirho = raw_chirho;
        Ok(())
    }

    /// clang's `SkipExcludedConditionalBlock`: reads raw tokens until the directive that
    /// ends the skipped region, watching only `#if`, `#elif`, `#else` and `#endif` lines.
    /// `found_non_skip_chirho` says a branch of this conditional was already taken.
    fn skip_block_chirho(
        &mut self,
        line_chirho: u32,
        found_non_skip_chirho: bool,
        found_else_chirho: bool,
    ) -> Result<(), FaultChirho> {
        let lexer_chirho = self.file_lexer_chirho()?;
        lexer_chirho.conditionals_chirho.push(ConditionalChirho {
            was_skipping_chirho: false,
            found_non_skip_chirho,
            found_else_chirho,
            line_chirho,
        });
        lexer_chirho.raw_chirho = true;
        loop {
            let token_chirho = self.file_lexer_chirho()?.lex_raw_chirho()?;
            if token_chirho.is_chirho(KindChirho::EofChirho) {
                // The next ordinary read reports the conditional as unterminated.
                break;
            }
            if !token_chirho.is_chirho(KindChirho::HashChirho) || !token_chirho.start_of_line_chirho
            {
                continue;
            }
            let lexer_chirho = self.file_lexer_chirho()?;
            lexer_chirho.parsing_directive_chirho = true;
            lexer_chirho.keep_whitespace_chirho = false;
            let directive_chirho = self.lex_unexpanded_chirho()?;
            let name_chirho = if directive_chirho.is_chirho(KindChirho::IdentifierChirho) {
                self.buffers_chirho
                    .spelling_chirho(&directive_chirho)
                    .into_owned()
            } else {
                String::new()
            };
            let place_chirho = directive_chirho.place_chirho;
            match name_chirho.as_str() {
                "if" | "ifdef" | "ifndef" => {
                    // A conditional nested in a skipped region is skipped whole.
                    self.discard_directive_chirho()?;
                    self.file_lexer_chirho()?
                        .conditionals_chirho
                        .push(ConditionalChirho {
                            was_skipping_chirho: true,
                            found_non_skip_chirho: false,
                            found_else_chirho: false,
                            line_chirho: place_chirho.line_chirho,
                        });
                }
                "endif" => {
                    let conditional_chirho =
                        self.leave_conditional_chirho(&directive_chirho, "endif")?;
                    if !conditional_chirho.was_skipping_chirho {
                        self.set_raw_chirho(false)?;
                        self.end_directive_chirho(false)?;
                        self.set_raw_chirho(true)?;
                        break;
                    }
                    self.discard_directive_chirho()?;
                }
                "else" => {
                    let conditional_chirho = self.innermost_chirho()?;
                    if conditional_chirho.found_else_chirho {
                        return Err(FaultChirho::at_chirho(place_chirho, "#else after #else"));
                    }
                    conditional_chirho.found_else_chirho = true;
                    if !conditional_chirho.was_skipping_chirho
                        && !conditional_chirho.found_non_skip_chirho
                    {
                        conditional_chirho.found_non_skip_chirho = true;
                        self.set_raw_chirho(false)?;
                        self.end_directive_chirho(false)?;
                        self.set_raw_chirho(true)?;
                        break;
                    }
                    self.discard_directive_chirho()?;
                }
                "elif" | "elifdef" | "elifndef" => {
                    let conditional_chirho = *self.innermost_chirho()?;
                    if conditional_chirho.found_else_chirho {
                        return Err(FaultChirho::at_chirho(place_chirho, "#elif after #else"));
                    }
                    if conditional_chirho.was_skipping_chirho
                        || conditional_chirho.found_non_skip_chirho
                    {
                        self.discard_directive_chirho()?;
                    } else {
                        // No branch was taken yet, so this condition decides.
                        self.set_raw_chirho(false)?;
                        let taken_chirho = if name_chirho == "elif" {
                            let (true_chirho, _) = self.evaluate_condition_chirho()?;
                            self.set_raw_chirho(true)?;
                            true_chirho
                        } else {
                            let (_, macro_chirho) = self.read_macro_name_chirho(false)?;
                            self.set_raw_chirho(true)?;
                            self.end_directive_chirho(false)?;
                            self.macros_chirho.contains_key(&macro_chirho)
                                == (name_chirho == "elifdef")
                        };
                        if taken_chirho {
                            self.innermost_chirho()?.found_non_skip_chirho = true;
                            break;
                        }
                    }
                }
                // Any other line, directive or not, is skipped text.
                _ => {}
            }
            let lexer_chirho = self.file_lexer_chirho()?;
            lexer_chirho.parsing_directive_chirho = false;
            lexer_chirho.reset_extended_mode_chirho();
        }
        self.set_raw_chirho(false)
    }
}
