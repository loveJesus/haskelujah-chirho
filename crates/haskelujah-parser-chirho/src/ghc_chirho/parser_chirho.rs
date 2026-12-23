// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Runs the tables that the build script makes of the grammar, as Happy's parsers run
//! theirs: a token is read as soon as the one before it is shifted, before any reduction
//! that needs no look at it, because the layout algorithm sees the difference; and where a
//! token cannot stand, `error` is tried in its place, which is how a block ends where what
//! follows cannot belong to it.
//!
//! The trees nest as deep as their source does, and are read and dropped by functions that
//! call themselves, so a caller with sources it does not know gives this a large stack.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (making the parser)

mod generated_chirho;

use std::sync::LazyLock;

use haskelujah_span_chirho::{FileIdChirho, SpanChirho};
use haskelujah_syntax_chirho::hs_chirho::{LImportDeclChirho, PsChirho, cover_chirho};

use generated_chirho::{
    ACCEPT_CHIRHO, ERROR_TERMINAL_CHIRHO, NOTHING_CHIRHO, REDUCE_CHIRHO, RULES_CHIRHO,
    TABLE_CHIRHO, ValueChirho, terminal_chirho,
};

use super::ambiguous_chirho::{
    LDeclChirho, LExprChirho, LNameChirho, LPatternChirho, LStatementChirho, LTypeChirho,
};
pub use super::builders_chirho::LModuleChirho;
use super::message_chirho::{PResultChirho, PsMessageChirho};
use super::post_process_chirho::expressions_chirho::expression_chirho;
use super::state_chirho::{PStateChirho, ParserOptionsChirho};

/// What the parser has read and not yet put into something larger.
type StackChirho = Vec<EntryChirho>;

struct EntryChirho {
    /// The state in which the parser is with this on top.
    state_chirho: u16,
    span_chirho: SpanChirho,
    value_chirho: ValueChirho,
}

/// What a state does: with each token, without looking at it, and after a nonterminal.
struct StateChirho {
    default_chirho: Option<u16>,
    actions_chirho: Box<[(u16, u16)]>,
    gotos_chirho: Box<[(u16, u16)]>,
}

impl StateChirho {
    fn action_chirho(&self, terminal_chirho: u16) -> Option<u16> {
        find_chirho(&self.actions_chirho, terminal_chirho)
    }
}

fn find_chirho(entries_chirho: &[(u16, u16)], key_chirho: u16) -> Option<u16> {
    let index_chirho = entries_chirho
        .binary_search_by_key(&key_chirho, |entry_chirho| entry_chirho.0)
        .ok()?;
    Some(entries_chirho[index_chirho].1)
}

static STATES_CHIRHO: LazyLock<Box<[StateChirho]>> = LazyLock::new(|| {
    let mut numbers_chirho = TABLE_CHIRHO
        .chunks_exact(2)
        .map(|bytes_chirho| u16::from_le_bytes([bytes_chirho[0], bytes_chirho[1]]));
    let mut next_chirho = || numbers_chirho.next().unwrap_or(NOTHING_CHIRHO);
    (0..next_chirho())
        .map(|_| {
            let default_chirho = next_chirho();
            let (actions_chirho, gotos_chirho) = (next_chirho(), next_chirho());
            let mut pairs_chirho = |count_chirho| {
                (0..count_chirho)
                    .map(|_| (next_chirho(), next_chirho()))
                    .collect()
            };
            StateChirho {
                default_chirho: (default_chirho != NOTHING_CHIRHO).then_some(default_chirho),
                actions_chirho: pairs_chirho(actions_chirho),
                gotos_chirho: pairs_chirho(gotos_chirho),
            }
        })
        .collect()
});

/// Reads a phrase of the kind that `start_chirho` begins.
fn run_chirho(p_chirho: &mut PStateChirho<'_>, start_chirho: u16) -> PResultChirho<ValueChirho> {
    let states_chirho = &*STATES_CHIRHO;
    let mut stack_chirho: StackChirho = Vec::new();
    let mut at_state_chirho = start_chirho;
    let mut token_chirho = p_chirho.lex_token_chirho()?;
    loop {
        let state_chirho = &states_chirho[usize::from(at_state_chirho)];
        let action_chirho = state_chirho
            .action_chirho(terminal_chirho(&token_chirho.1))
            .or_else(|| {
                state_chirho
                    .default_chirho
                    .map(|rule_chirho| REDUCE_CHIRHO | rule_chirho)
            });
        let Some(action_chirho) = action_chirho else {
            match state_chirho.action_chirho(ERROR_TERMINAL_CHIRHO) {
                Some(ACCEPT_CHIRHO) => break,
                Some(target_chirho) if target_chirho < REDUCE_CHIRHO => {
                    at_state_chirho = target_chirho;
                    stack_chirho.push(EntryChirho {
                        state_chirho: target_chirho,
                        span_chirho: SpanChirho::DUMMY_CHIRHO,
                        value_chirho: ValueChirho::EmptyChirho,
                    });
                    continue;
                }
                _ => return p_chirho.parse_fail_chirho(),
            }
        };
        if action_chirho == ACCEPT_CHIRHO {
            break;
        }
        if action_chirho < REDUCE_CHIRHO {
            let (span_chirho, shifted_chirho) =
                std::mem::replace(&mut token_chirho, p_chirho.lex_token_chirho()?);
            at_state_chirho = action_chirho;
            stack_chirho.push(EntryChirho {
                state_chirho: action_chirho,
                span_chirho: visible_chirho(span_chirho),
                value_chirho: ValueChirho::TokenChirho(shifted_chirho),
            });
            continue;
        }
        let rule_chirho = &RULES_CHIRHO[usize::from(action_chirho - REDUCE_CHIRHO)];
        let below_chirho = stack_chirho.len() - usize::from(rule_chirho.length_chirho);
        let span_chirho = stack_chirho[below_chirho..]
            .iter()
            .fold(SpanChirho::DUMMY_CHIRHO, |span_chirho, entry_chirho| {
                cover_chirho(span_chirho, entry_chirho.span_chirho)
            });
        let value_chirho = (rule_chirho.run_chirho)(p_chirho, &mut stack_chirho, span_chirho)?;
        let from_chirho = stack_chirho
            .last()
            .map_or(start_chirho, |entry_chirho| entry_chirho.state_chirho);
        let gotos_chirho = &states_chirho[usize::from(from_chirho)].gotos_chirho;
        let Some(target_chirho) = find_chirho(gotos_chirho, rule_chirho.left_chirho) else {
            return p_chirho.parse_fail_chirho();
        };
        at_state_chirho = target_chirho;
        stack_chirho.push(EntryChirho {
            state_chirho: target_chirho,
            span_chirho,
            value_chirho,
        });
    }
    Ok(stack_chirho
        .pop()
        .map_or(ValueChirho::EmptyChirho, |entry_chirho| {
            entry_chirho.value_chirho
        }))
}

/// A brace or semicolon that layout put in stands before what follows it, which is no part
/// of the phrase, so its place counts for nothing.
fn visible_chirho(span_chirho: SpanChirho) -> SpanChirho {
    if span_chirho.start_chirho() == span_chirho.end_chirho() {
        SpanChirho::DUMMY_CHIRHO
    } else {
        span_chirho
    }
}

/// Reads one phrase, and refuses the source when any error was found in it.
fn phrase_chirho<T>(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    options_chirho: ParserOptionsChirho,
    start_chirho: u16,
    phrase_of_chirho: impl FnOnce(&mut PStateChirho<'_>, ValueChirho) -> Option<T>,
) -> Result<T, Vec<PsMessageChirho>> {
    let mut p_chirho = PStateChirho::new_chirho(source_chirho, file_chirho, options_chirho);
    let read_chirho = run_chirho(&mut p_chirho, start_chirho)
        .ok()
        .and_then(|value_chirho| phrase_of_chirho(&mut p_chirho, value_chirho));
    let errors_chirho = p_chirho.into_errors_chirho();
    match read_chirho {
        Some(phrase_chirho) if errors_chirho.is_empty() => Ok(phrase_chirho),
        _ => Err(errors_chirho),
    }
}

/// The kinds of phrase that can be read alone, as GHC's `Parser.y` names them. GHCi reads
/// all of them.
macro_rules! entry_points_chirho {
    ($($(#[$text_chirho:meta])* $name_chirho:ident = $start_chirho:ident, $value_chirho:ident => $type_chirho:ty;)*) => {$(
        $(#[$text_chirho])*
        pub fn $name_chirho(
            source_chirho: &str,
            file_chirho: FileIdChirho,
            options_chirho: ParserOptionsChirho,
        ) -> Result<$type_chirho, Vec<PsMessageChirho>> {
            phrase_chirho(
                source_chirho,
                file_chirho,
                options_chirho,
                generated_chirho::$start_chirho,
                |_, value_chirho| generated_chirho::$value_chirho(value_chirho),
            )
        }
    )*};
}

entry_points_chirho! {
    /// `parseModule`.
    parse_module_chirho = START_MODULE_CHIRHO, value_module_chirho => LModuleChirho;
    /// `parseSignature`: an `.hsig` file.
    parse_signature_chirho = START_SIGNATURE_CHIRHO, value_signature_chirho => LModuleChirho;
    /// `parseHeader`: a module's name, exports and imports, whatever follows them.
    parse_header_chirho = START_HEADER_CHIRHO, value_header_chirho => LModuleChirho;
    /// `parseImport`.
    parse_import_chirho = START_IMPORTDECL_CHIRHO, value_importdecl_chirho => LImportDeclChirho<PsChirho>;
    /// `parseDeclaration`.
    parse_declaration_chirho = START_TOPDECL_CHIRHO, value_topdecl_chirho => LDeclChirho;
    /// `parseTypeSignature`.
    parse_type_signature_chirho = START_SIGDECL_CHIRHO, value_sigdecl_chirho => LDeclChirho;
    /// `parsePattern`.
    parse_pattern_chirho = START_PAT_CHIRHO, value_pat_chirho => LPatternChirho;
    /// `parseStatement`.
    parse_statement_chirho = START_E_STMT_CHIRHO, value_e_stmt_chirho => LStatementChirho<LExprChirho>;
    /// `parseStmt`: a statement, or nothing.
    parse_stmt_chirho = START_MAYBE_STMT_CHIRHO, value_maybe_stmt_chirho => Option<LStatementChirho<LExprChirho>>;
    /// `parseIdentifier`.
    parse_identifier_chirho = START_IDENTIFIER_CHIRHO, value_identifier_chirho => LNameChirho;
    /// `parseType`.
    parse_type_chirho = START_KTYPE_CHIRHO, value_ktype_chirho => LTypeChirho;
}

/// `parseExpression`, and what of it can only be an expression.
pub fn parse_expression_chirho(
    source_chirho: &str,
    file_chirho: FileIdChirho,
    options_chirho: ParserOptionsChirho,
) -> Result<LExprChirho, Vec<PsMessageChirho>> {
    phrase_chirho(
        source_chirho,
        file_chirho,
        options_chirho,
        generated_chirho::START_EXP_CHIRHO,
        |p_chirho, value_chirho| {
            let read_chirho = generated_chirho::value_exp_chirho(value_chirho)?;
            expression_chirho(p_chirho, read_chirho).ok()
        },
    )
}
