// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The value of an `#if` or `#elif` line, after clang's `EvaluateDirectiveExpression`
//! (`clang/lib/Lex/PPExpressions.cpp`): 64-bit arithmetic where each value is signed or
//! unsigned, operator precedence climbing, and short-circuit operands that are parsed but
//! not "live". Everything clang reports as an error is an error here.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use crate::preprocessor_chirho::PreprocessorChirho;
use crate::token_chirho::{FaultChirho, KindChirho, TokenChirho};

/// How deeply parentheses and unary operators may nest. clang has no limit; this one keeps
/// the recursion here bounded.
const MAX_NESTING_CHIRHO: u32 = 256;

#[derive(Clone, Copy, Debug)]
struct ValueChirho {
    bits_chirho: u64,
    unsigned_chirho: bool,
}

impl ValueChirho {
    fn signed_chirho(value_chirho: bool) -> Self {
        Self {
            bits_chirho: u64::from(value_chirho),
            unsigned_chirho: false,
        }
    }
}

/// clang's `DefinedTracker`: whether a value is exactly `defined(X)` or `!defined(X)`.
#[derive(Clone, Debug)]
enum TrackerChirho {
    UnknownChirho,
    DefinedChirho(String),
    NotDefinedChirho(String),
}

/// clang's `getPrecedence`. The end of the directive and `)` end an expression.
fn precedence_chirho(kind_chirho: KindChirho) -> Option<u32> {
    use KindChirho::*;
    Some(match kind_chirho {
        PercentChirho | SlashChirho | StarChirho => 14,
        PlusChirho | MinusChirho => 13,
        LessLessChirho | GreaterGreaterChirho => 12,
        LessEqualChirho | LessChirho | GreaterEqualChirho | GreaterChirho => 11,
        ExclaimEqualChirho | EqualEqualChirho => 10,
        AmpChirho => 9,
        CaretChirho => 8,
        PipeChirho => 7,
        AmpAmpChirho => 6,
        PipePipeChirho => 5,
        QuestionChirho => QUESTION_PRECEDENCE_CHIRHO,
        CommaChirho => COMMA_PRECEDENCE_CHIRHO,
        ColonChirho => 2,
        RParenChirho | EodChirho => 0,
        _ => return None,
    })
}

const QUESTION_PRECEDENCE_CHIRHO: u32 = 4;
const COMMA_PRECEDENCE_CHIRHO: u32 = 3;

struct EvaluatorChirho<'p, 'a> {
    preprocessor_chirho: &'p mut PreprocessorChirho<'a>,
    /// clang's `PeekTok`: the token after the part already evaluated.
    peek_chirho: TokenChirho,
    nesting_chirho: u32,
}

impl PreprocessorChirho<'_> {
    /// Evaluates the rest of the directive line. Also returns `X` when the line is exactly
    /// `!defined(X)`, the form of a header guard. Macros expand even when the directive
    /// sits inside macro arguments, where expansion is otherwise off.
    pub(crate) fn evaluate_condition_chirho(
        &mut self,
    ) -> Result<(bool, Option<String>), FaultChirho> {
        let saved_chirho = self.disable_expansion_chirho;
        self.disable_expansion_chirho = false;
        let outcome_chirho = self.evaluate_line_chirho();
        self.disable_expansion_chirho = saved_chirho;
        outcome_chirho
    }

    fn evaluate_line_chirho(&mut self) -> Result<(bool, Option<String>), FaultChirho> {
        let peek_chirho = self.lex_chirho()?;
        let mut evaluator_chirho = EvaluatorChirho {
            preprocessor_chirho: self,
            peek_chirho,
            nesting_chirho: 0,
        };
        let (mut value_chirho, tracker_chirho) = evaluator_chirho.value_chirho(true)?;
        if evaluator_chirho
            .peek_chirho
            .is_chirho(KindChirho::EodChirho)
        {
            // A single value, with no binary operator after it.
            let guard_chirho = match tracker_chirho {
                TrackerChirho::NotDefinedChirho(name_chirho) => Some(name_chirho),
                _ => None,
            };
            return Ok((value_chirho.bits_chirho != 0, guard_chirho));
        }
        evaluator_chirho.operators_chirho(&mut value_chirho, QUESTION_PRECEDENCE_CHIRHO, true)?;
        if !evaluator_chirho
            .peek_chirho
            .is_chirho(KindChirho::EodChirho)
        {
            return Err(
                evaluator_chirho.fault_chirho("expected end of line in preprocessor expression")
            );
        }
        Ok((value_chirho.bits_chirho != 0, None))
    }
}

impl EvaluatorChirho<'_, '_> {
    fn fault_chirho(&self, message_chirho: &str) -> FaultChirho {
        FaultChirho::at_chirho(self.peek_chirho.place_chirho, message_chirho)
    }

    /// clang's `LexNonComment`. A directive line holds no comment tokens.
    fn advance_chirho(&mut self) -> Result<(), FaultChirho> {
        self.peek_chirho = self.preprocessor_chirho.lex_chirho()?;
        Ok(())
    }

    fn peek_precedence_chirho(&self) -> Result<u32, FaultChirho> {
        precedence_chirho(self.peek_chirho.kind_chirho).ok_or_else(|| {
            self.fault_chirho(
                "token is not a valid binary operator in a preprocessor subexpression",
            )
        })
    }

    /// clang's `EvaluateValue`: one operand with its unary operators.
    fn value_chirho(
        &mut self,
        live_chirho: bool,
    ) -> Result<(ValueChirho, TrackerChirho), FaultChirho> {
        if self.nesting_chirho >= MAX_NESTING_CHIRHO {
            return Err(self
                .fault_chirho("preprocessor expression is nested too deeply")
                .limit_chirho());
        }
        self.nesting_chirho += 1;
        let outcome_chirho = self.operand_chirho(live_chirho);
        self.nesting_chirho -= 1;
        outcome_chirho
    }

    fn operand_chirho(
        &mut self,
        live_chirho: bool,
    ) -> Result<(ValueChirho, TrackerChirho), FaultChirho> {
        match self.peek_chirho.kind_chirho {
            KindChirho::IdentifierChirho => {
                let name_chirho = self
                    .preprocessor_chirho
                    .buffers_chirho
                    .spelling_chirho(&self.peek_chirho);
                if name_chirho == "defined" {
                    return self.defined_chirho();
                }
                // A name that is still here after macro expansion is zero.
                self.advance_chirho()?;
                Ok((
                    ValueChirho::signed_chirho(false),
                    TrackerChirho::UnknownChirho,
                ))
            }
            KindChirho::EodChirho | KindChirho::RParenChirho => {
                Err(self.fault_chirho("expected value in expression"))
            }
            KindChirho::NumberChirho => {
                let value_chirho = self.number_chirho()?;
                self.advance_chirho()?;
                Ok((value_chirho, TrackerChirho::UnknownChirho))
            }
            KindChirho::CharChirho | KindChirho::WideCharChirho => Err(self
                .fault_chirho("a character constant in a preprocessor expression is not supported")
                .unsupported_chirho()),
            KindChirho::LParenChirho => {
                self.advance_chirho()?;
                let (mut value_chirho, mut tracker_chirho) = self.value_chirho(live_chirho)?;
                // `(defined X)` keeps its meaning for header guards. Anything larger does not.
                if !self.peek_chirho.is_chirho(KindChirho::RParenChirho) {
                    self.operators_chirho(&mut value_chirho, 1, live_chirho)?;
                    if !self.peek_chirho.is_chirho(KindChirho::RParenChirho) {
                        return Err(self.fault_chirho("expected ')' in preprocessor expression"));
                    }
                    tracker_chirho = TrackerChirho::UnknownChirho;
                }
                self.advance_chirho()?;
                Ok((value_chirho, tracker_chirho))
            }
            KindChirho::PlusChirho => {
                self.advance_chirho()?;
                self.value_chirho(live_chirho)
            }
            KindChirho::MinusChirho => {
                self.advance_chirho()?;
                let (mut value_chirho, _) = self.value_chirho(live_chirho)?;
                value_chirho.bits_chirho = value_chirho.bits_chirho.wrapping_neg();
                Ok((value_chirho, TrackerChirho::UnknownChirho))
            }
            KindChirho::TildeChirho => {
                self.advance_chirho()?;
                let (mut value_chirho, _) = self.value_chirho(live_chirho)?;
                value_chirho.bits_chirho = !value_chirho.bits_chirho;
                Ok((value_chirho, TrackerChirho::UnknownChirho))
            }
            KindChirho::ExclaimChirho => {
                self.advance_chirho()?;
                let (value_chirho, tracker_chirho) = self.value_chirho(live_chirho)?;
                let tracker_chirho = match tracker_chirho {
                    TrackerChirho::DefinedChirho(name_chirho) => {
                        TrackerChirho::NotDefinedChirho(name_chirho)
                    }
                    TrackerChirho::NotDefinedChirho(name_chirho) => {
                        TrackerChirho::DefinedChirho(name_chirho)
                    }
                    TrackerChirho::UnknownChirho => TrackerChirho::UnknownChirho,
                };
                Ok((
                    ValueChirho::signed_chirho(value_chirho.bits_chirho == 0),
                    tracker_chirho,
                ))
            }
            _ => Err(self.fault_chirho("invalid token at start of a preprocessor expression")),
        }
    }

    /// clang's `EvaluateDefined`: `defined X` or `defined(X)`, where `X` is not expanded.
    fn defined_chirho(&mut self) -> Result<(ValueChirho, TrackerChirho), FaultChirho> {
        let mut token_chirho = self.preprocessor_chirho.lex_unexpanded_chirho()?;
        let parenthesized_chirho = token_chirho.is_chirho(KindChirho::LParenChirho);
        if parenthesized_chirho {
            token_chirho = self.preprocessor_chirho.lex_unexpanded_chirho()?;
        }
        if !token_chirho.is_chirho(KindChirho::IdentifierChirho) {
            let message_chirho = if token_chirho.is_chirho(KindChirho::EodChirho) {
                "macro name missing"
            } else {
                "macro name must be an identifier"
            };
            return Err(FaultChirho::at_chirho(
                token_chirho.place_chirho,
                message_chirho,
            ));
        }
        let name_chirho = self
            .preprocessor_chirho
            .buffers_chirho
            .spelling_chirho(&token_chirho)
            .into_owned();
        let defined_chirho = self
            .preprocessor_chirho
            .macros_chirho
            .contains_key(&name_chirho);
        if parenthesized_chirho {
            let close_chirho = self.preprocessor_chirho.lex_unexpanded_chirho()?;
            if !close_chirho.is_chirho(KindChirho::RParenChirho) {
                return Err(FaultChirho::at_chirho(
                    close_chirho.place_chirho,
                    "missing ')' after 'defined'",
                ));
            }
        }
        self.advance_chirho()?;
        Ok((
            ValueChirho::signed_chirho(defined_chirho),
            TrackerChirho::DefinedChirho(name_chirho),
        ))
    }

    /// An integer literal: decimal, octal, hexadecimal or binary, with `u`, `l` and `ll`
    /// suffixes. A value too large for a signed 64-bit integer is unsigned, and one too
    /// large for 64 bits is an error even where the value is not used.
    fn number_chirho(&self) -> Result<ValueChirho, FaultChirho> {
        let spelling_chirho = self
            .preprocessor_chirho
            .buffers_chirho
            .spelling_chirho(&self.peek_chirho);
        let text_chirho = spelling_chirho.as_ref();
        let lower_chirho = text_chirho.to_ascii_lowercase();
        let (radix_chirho, digits_chirho) =
            if let Some(rest_chirho) = lower_chirho.strip_prefix("0x") {
                (16, rest_chirho)
            } else if let Some(rest_chirho) = lower_chirho.strip_prefix("0b") {
                (2, rest_chirho)
            } else if lower_chirho.len() > 1 && lower_chirho.starts_with('0') {
                (8, &lower_chirho[1..])
            } else {
                (10, lower_chirho.as_str())
            };
        let digit_count_chirho = digits_chirho
            .bytes()
            .take_while(|byte_chirho| (*byte_chirho as char).is_digit(radix_chirho))
            .count();
        let (digits_chirho, suffix_chirho) = digits_chirho.split_at(digit_count_chirho);
        // The suffix is checked in its written case: `lL` is not `ll`.
        let written_suffix_chirho = &text_chirho[text_chirho.len() - suffix_chirho.len()..];
        // C23's bit-precise suffix, which clang takes here and this crate does not.
        if matches!(suffix_chirho, "wb" | "uwb" | "wbu") {
            return Err(self
                .fault_chirho("the 'wb' suffix in a preprocessor expression is not supported")
                .unsupported_chirho());
        }
        let long_chirho = written_suffix_chirho.trim_matches(['u', 'U']);
        let unsigned_suffix_chirho = match suffix_chirho.trim_matches('l') {
            "" => false,
            "u" => true,
            _ => {
                return Err(self.fault_chirho("invalid integer literal in preprocessor expression"));
            }
        };
        let valid_chirho = matches!(long_chirho, "" | "l" | "L" | "ll" | "LL")
            && written_suffix_chirho.len()
                == long_chirho.len() + usize::from(unsigned_suffix_chirho)
            && (!digits_chirho.is_empty() || radix_chirho == 8);
        if !valid_chirho {
            return Err(self.fault_chirho("invalid integer literal in preprocessor expression"));
        }
        let mut bits_chirho = 0u64;
        let mut overflow_chirho = false;
        for digit_chirho in digits_chirho
            .chars()
            .filter_map(|digit_chirho| digit_chirho.to_digit(radix_chirho))
        {
            let (scaled_chirho, scale_overflow_chirho) =
                bits_chirho.overflowing_mul(u64::from(radix_chirho));
            let (added_chirho, add_overflow_chirho) =
                scaled_chirho.overflowing_add(u64::from(digit_chirho));
            overflow_chirho |= scale_overflow_chirho || add_overflow_chirho;
            bits_chirho = added_chirho;
        }
        if overflow_chirho {
            return Err(self.fault_chirho(
                "integer literal is too large to be represented in any integer type",
            ));
        }
        Ok(ValueChirho {
            bits_chirho,
            unsigned_chirho: unsigned_suffix_chirho || (bits_chirho as i64) < 0,
        })
    }

    /// clang's `EvaluateDirectiveSubExpr`: folds binary operators of at least
    /// `minimum_chirho` precedence into `left_chirho`.
    fn operators_chirho(
        &mut self,
        left_chirho: &mut ValueChirho,
        minimum_chirho: u32,
        live_chirho: bool,
    ) -> Result<(), FaultChirho> {
        let mut peek_precedence_chirho = self.peek_precedence_chirho()?;
        loop {
            if peek_precedence_chirho < minimum_chirho {
                return Ok(());
            }
            let operator_chirho = self.peek_chirho.kind_chirho;
            let operator_place_chirho = self.peek_chirho.place_chirho;
            // The right side of `0 && x`, `1 || x` and `0 ? x : y` is parsed but not live.
            let right_live_chirho = match operator_chirho {
                KindChirho::AmpAmpChirho | KindChirho::QuestionChirho
                    if left_chirho.bits_chirho == 0 =>
                {
                    false
                }
                KindChirho::PipePipeChirho if left_chirho.bits_chirho != 0 => false,
                _ => live_chirho,
            };
            self.advance_chirho()?;
            let (mut right_chirho, _) = self.value_chirho(right_live_chirho)?;
            let this_precedence_chirho = peek_precedence_chirho;
            peek_precedence_chirho = self.peek_precedence_chirho()?;
            // The middle of `?:` is a whole expression. Every other operator takes only
            // operators that bind tighter.
            let right_minimum_chirho = if operator_chirho == KindChirho::QuestionChirho {
                COMMA_PRECEDENCE_CHIRHO
            } else {
                this_precedence_chirho + 1
            };
            if peek_precedence_chirho >= right_minimum_chirho {
                self.operators_chirho(&mut right_chirho, right_minimum_chirho, right_live_chirho)?;
                peek_precedence_chirho = self.peek_precedence_chirho()?;
            }
            // Usual arithmetic conversions: unsigned if either side is. Shifts, the logical
            // operators, the comma and `?:` keep each side as it is.
            let converts_chirho = !matches!(
                operator_chirho,
                KindChirho::QuestionChirho
                    | KindChirho::LessLessChirho
                    | KindChirho::GreaterGreaterChirho
                    | KindChirho::CommaChirho
                    | KindChirho::PipePipeChirho
                    | KindChirho::AmpAmpChirho
            );
            if converts_chirho {
                let unsigned_chirho = left_chirho.unsigned_chirho || right_chirho.unsigned_chirho;
                left_chirho.unsigned_chirho = unsigned_chirho;
                right_chirho.unsigned_chirho = unsigned_chirho;
            }
            let unsigned_chirho = left_chirho.unsigned_chirho;
            let (left_bits_chirho, right_bits_chirho) =
                (left_chirho.bits_chirho, right_chirho.bits_chirho);
            let (left_signed_chirho, right_signed_chirho) =
                (left_bits_chirho as i64, right_bits_chirho as i64);
            let arithmetic_chirho = |bits_chirho: u64| ValueChirho {
                bits_chirho,
                unsigned_chirho,
            };
            let compared_chirho = |unsigned_result_chirho: bool, signed_result_chirho: bool| {
                ValueChirho::signed_chirho(if unsigned_chirho {
                    unsigned_result_chirho
                } else {
                    signed_result_chirho
                })
            };
            *left_chirho = match operator_chirho {
                KindChirho::PercentChirho | KindChirho::SlashChirho if right_bits_chirho == 0 => {
                    if live_chirho {
                        let message_chirho = if operator_chirho == KindChirho::SlashChirho {
                            "division by zero in preprocessor expression"
                        } else {
                            "remainder by zero in preprocessor expression"
                        };
                        return Err(FaultChirho::at_chirho(
                            operator_place_chirho,
                            message_chirho,
                        ));
                    }
                    arithmetic_chirho(0)
                }
                KindChirho::PercentChirho if unsigned_chirho => {
                    arithmetic_chirho(left_bits_chirho % right_bits_chirho)
                }
                KindChirho::PercentChirho => {
                    arithmetic_chirho(left_signed_chirho.wrapping_rem(right_signed_chirho) as u64)
                }
                KindChirho::SlashChirho if unsigned_chirho => {
                    arithmetic_chirho(left_bits_chirho / right_bits_chirho)
                }
                KindChirho::SlashChirho => {
                    arithmetic_chirho(left_signed_chirho.wrapping_div(right_signed_chirho) as u64)
                }
                KindChirho::StarChirho => {
                    arithmetic_chirho(left_bits_chirho.wrapping_mul(right_bits_chirho))
                }
                KindChirho::PlusChirho => {
                    arithmetic_chirho(left_bits_chirho.wrapping_add(right_bits_chirho))
                }
                KindChirho::MinusChirho => {
                    arithmetic_chirho(left_bits_chirho.wrapping_sub(right_bits_chirho))
                }
                KindChirho::AmpChirho => arithmetic_chirho(left_bits_chirho & right_bits_chirho),
                KindChirho::CaretChirho => arithmetic_chirho(left_bits_chirho ^ right_bits_chirho),
                KindChirho::PipeChirho => arithmetic_chirho(left_bits_chirho | right_bits_chirho),
                // A count of 64 or more, which a negative count also is, shifts everything out.
                KindChirho::LessLessChirho => arithmetic_chirho(
                    left_bits_chirho
                        .checked_shl(right_bits_chirho.min(64) as u32)
                        .unwrap_or(0),
                ),
                KindChirho::GreaterGreaterChirho => {
                    // clang reads the count as a 32-bit number and clamps it to 63.
                    let count_chirho = (right_bits_chirho as u32).min(63);
                    arithmetic_chirho(if unsigned_chirho {
                        left_bits_chirho >> count_chirho
                    } else {
                        (left_signed_chirho >> count_chirho) as u64
                    })
                }
                KindChirho::LessEqualChirho => compared_chirho(
                    left_bits_chirho <= right_bits_chirho,
                    left_signed_chirho <= right_signed_chirho,
                ),
                KindChirho::LessChirho => compared_chirho(
                    left_bits_chirho < right_bits_chirho,
                    left_signed_chirho < right_signed_chirho,
                ),
                KindChirho::GreaterEqualChirho => compared_chirho(
                    left_bits_chirho >= right_bits_chirho,
                    left_signed_chirho >= right_signed_chirho,
                ),
                KindChirho::GreaterChirho => compared_chirho(
                    left_bits_chirho > right_bits_chirho,
                    left_signed_chirho > right_signed_chirho,
                ),
                KindChirho::ExclaimEqualChirho => {
                    ValueChirho::signed_chirho(left_bits_chirho != right_bits_chirho)
                }
                KindChirho::EqualEqualChirho => {
                    ValueChirho::signed_chirho(left_bits_chirho == right_bits_chirho)
                }
                KindChirho::AmpAmpChirho => {
                    ValueChirho::signed_chirho(left_bits_chirho != 0 && right_bits_chirho != 0)
                }
                KindChirho::PipePipeChirho => {
                    ValueChirho::signed_chirho(left_bits_chirho != 0 || right_bits_chirho != 0)
                }
                KindChirho::CommaChirho => right_chirho,
                KindChirho::QuestionChirho => {
                    if !self.peek_chirho.is_chirho(KindChirho::ColonChirho) {
                        return Err(self.fault_chirho("expected ':' in preprocessor expression"));
                    }
                    self.advance_chirho()?;
                    let else_live_chirho = live_chirho && left_bits_chirho == 0;
                    let (mut else_chirho, _) = self.value_chirho(else_live_chirho)?;
                    // `?:` associates to the right, so the same precedence continues here.
                    self.operators_chirho(
                        &mut else_chirho,
                        this_precedence_chirho,
                        else_live_chirho,
                    )?;
                    peek_precedence_chirho = self.peek_precedence_chirho()?;
                    ValueChirho {
                        bits_chirho: if left_bits_chirho != 0 {
                            right_bits_chirho
                        } else {
                            else_chirho.bits_chirho
                        },
                        unsigned_chirho: right_chirho.unsigned_chirho
                            || else_chirho.unsigned_chirho,
                    }
                }
                KindChirho::ColonChirho => {
                    return Err(FaultChirho::at_chirho(
                        operator_place_chirho,
                        "':' without preceding '?'",
                    ));
                }
                _ => return Err(Self::unreachable_operator_chirho()),
            };
        }
    }

    fn unreachable_operator_chirho() -> FaultChirho {
        PreprocessorChirho::internal_fault_chirho("an operator has a precedence but no meaning")
    }
}
