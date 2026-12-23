// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Number literals: the number rules of `Lexer.x` and their actions (`tok_num`,
//! `tok_primint`, `tok_prim_num_ext`, `tok_frac` and their relatives).
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (literals)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho as E;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    FractionalBaseChirho, FractionalLitChirho, IntegralLitChirho,
};
use num_bigint::BigInt;

use super::{BestChirho, RuleChirho};
use crate::ghc_chirho::character_chirho::is_id_char_chirho;
use crate::ghc_chirho::message_chirho::{PResultChirho, PsErrorChirho};
use crate::ghc_chirho::state_chirho::PStateChirho;
use crate::ghc_chirho::token_chirho::TokenChirho;

/// What follows the digits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SuffixChirho {
    NoneChirho,
    /// `1#`.
    HashChirho,
    /// `1##`.
    TwoHashesChirho,
    /// `1#Int8`.
    TypeChirho,
}

/// A number the rules have matched.
#[derive(Clone, Copy, Debug)]
pub(in crate::ghc_chirho) struct NumberChirho {
    radix_chirho: u32,
    fractional_chirho: bool,
    /// How many bytes stand before the suffix, the sign included.
    length_chirho: usize,
    suffix_chirho: SuffixChirho,
}

impl PStateChirho<'_> {
    /// `d(_*d)*`: where digits that start here end.
    pub(super) fn digits_chirho(&self, start_chirho: usize, radix_chirho: u32) -> Option<usize> {
        let digit_chirho = |offset_chirho: usize| {
            self.char_at_chirho(offset_chirho)
                .is_some_and(|c_chirho| c_chirho.is_digit(radix_chirho))
        };
        if !digit_chirho(start_chirho) {
            return None;
        }
        let mut end_chirho = start_chirho + 1;
        loop {
            let next_chirho = self.after_underscores_chirho(end_chirho);
            if !digit_chirho(next_chirho) {
                return Some(end_chirho);
            }
            end_chirho = next_chirho + 1;
        }
    }

    /// `@numspc`.
    fn after_underscores_chirho(&self, start_chirho: usize) -> usize {
        self.run_chirho(start_chirho, |c_chirho| c_chirho == '_')
    }

    /// `@exponent` and `@bin_exponent`.
    fn exponent_chirho(&self, start_chirho: usize, radix_chirho: u32) -> Option<usize> {
        let marks_chirho = if radix_chirho == 16 {
            ['p', 'P']
        } else {
            ['e', 'E']
        };
        let mark_chirho = self.after_underscores_chirho(start_chirho);
        if !marks_chirho.contains(&self.char_at_chirho(mark_chirho)?) {
            return None;
        }
        let sign_chirho = matches!(self.char_at_chirho(mark_chirho + 1), Some('-' | '+'));
        self.digits_chirho(mark_chirho + 1 + usize::from(sign_chirho), 10)
    }

    /// `@floating_point` and `@hex_floating_point`.
    fn fraction_chirho(&self, start_chirho: usize, radix_chirho: u32) -> Option<usize> {
        let whole_chirho =
            self.digits_chirho(self.after_underscores_chirho(start_chirho), radix_chirho)?;
        if self.char_at_chirho(whole_chirho) == Some('.')
            && let Some(end_chirho) = self.digits_chirho(whole_chirho + 1, radix_chirho)
        {
            return Some(
                self.exponent_chirho(end_chirho, radix_chirho)
                    .unwrap_or(end_chirho),
            );
        }
        self.exponent_chirho(whole_chirho, radix_chirho)
    }

    /// Every number rule, for digits or for a minus sign and digits.
    pub(super) fn rules_number_chirho(&self, best_chirho: &mut BestChirho, start_chirho: usize) {
        let negative_chirho = self.char_at_chirho(start_chirho) == Some('-');
        // `prefix_minus` of `negLitPred` and `negHashLitPred`.
        if negative_chirho && self.preceded_by_closing_chirho(start_chirho) {
            return;
        }
        let first_chirho = start_chirho + usize::from(negative_chirho);
        let plain_chirho = !negative_chirho
            || self.on_chirho(E::NegativeLiteralsChirho)
            || self.on_chirho(E::LexicalNegationChirho);
        let mut offer_chirho =
            |end_chirho: Option<usize>, radix_chirho: u32, fractional_chirho: bool| {
                let Some(end_chirho) = end_chirho else {
                    return;
                };
                let mut suffixed_chirho = |suffix_chirho, end_of_token_chirho| {
                    best_chirho.offer_chirho(
                        end_of_token_chirho,
                        RuleChirho::NumberChirho(NumberChirho {
                            radix_chirho,
                            fractional_chirho,
                            length_chirho: end_chirho - start_chirho,
                            suffix_chirho,
                        }),
                    );
                };
                if plain_chirho {
                    suffixed_chirho(SuffixChirho::NoneChirho, end_chirho);
                }
                if self.char_at_chirho(end_chirho) != Some('#') {
                    return;
                }
                if self.on_chirho(E::MagicHashChirho) {
                    suffixed_chirho(SuffixChirho::HashChirho, end_chirho + 1);
                    // A word is never negative.
                    if self.char_at_chirho(end_chirho + 1) == Some('#')
                        && (fractional_chirho || !negative_chirho)
                    {
                        suffixed_chirho(SuffixChirho::TwoHashesChirho, end_chirho + 2);
                    }
                }
                if self.on_chirho(E::ExtendedLiteralsChirho) && !fractional_chirho {
                    let type_end_chirho = self.run_chirho(end_chirho + 1, is_id_char_chirho);
                    if type_end_chirho > end_chirho + 1 {
                        suffixed_chirho(SuffixChirho::TypeChirho, type_end_chirho);
                    }
                }
            };
        offer_chirho(self.digits_chirho(first_chirho, 10), 10, false);
        offer_chirho(self.fraction_chirho(first_chirho, 10), 10, true);
        if self.char_at_chirho(first_chirho) != Some('0') {
            return;
        }
        let digits_chirho = first_chirho + 2;
        let after_chirho = self.after_underscores_chirho(digits_chirho);
        match self.char_at_chirho(first_chirho + 1) {
            Some('b' | 'B') if self.on_chirho(E::BinaryLiteralsChirho) => {
                offer_chirho(self.digits_chirho(after_chirho, 2), 2, false);
            }
            Some('o' | 'O') => offer_chirho(self.digits_chirho(after_chirho, 8), 8, false),
            Some('x' | 'X') => {
                offer_chirho(self.digits_chirho(after_chirho, 16), 16, false);
                if self.on_chirho(E::HexFloatLiteralsChirho) {
                    offer_chirho(self.fraction_chirho(digits_chirho, 16), 16, true);
                }
            }
            _ => {}
        }
    }

    pub(super) fn number_chirho(
        &mut self,
        number_chirho: NumberChirho,
        text_chirho: &str,
        span_chirho: SpanChirho,
    ) -> PResultChirho<TokenChirho> {
        use TokenChirho::*;
        let (digits_chirho, suffix_chirho) = text_chirho.split_at(number_chirho.length_chirho);
        if digits_chirho.contains('_') && !self.on_chirho(E::NumericUnderscoresChirho) {
            self.error_chirho(span_chirho, PsErrorChirho::PsErrNumUnderscoresChirho);
        }
        let digits_chirho = digits_chirho.replace('_', "");
        let (negative_chirho, digits_chirho) = match digits_chirho.strip_prefix('-') {
            Some(rest_chirho) => (true, rest_chirho),
            None => (false, digits_chirho.as_str()),
        };
        let digits_chirho = if number_chirho.radix_chirho == 10 {
            digits_chirho
        } else {
            &digits_chirho[2..]
        };
        if number_chirho.fractional_chirho {
            let literal_chirho =
                fractional_chirho(negative_chirho, digits_chirho, number_chirho.radix_chirho);
            return Ok(match number_chirho.suffix_chirho {
                SuffixChirho::HashChirho => ITprimfloatChirho(literal_chirho),
                SuffixChirho::TwoHashesChirho => ITprimdoubleChirho(literal_chirho),
                SuffixChirho::NoneChirho | SuffixChirho::TypeChirho => {
                    ITrationalChirho(literal_chirho)
                }
            });
        }
        let value_chirho =
            integer_chirho(negative_chirho, digits_chirho, number_chirho.radix_chirho);
        Ok(match number_chirho.suffix_chirho {
            SuffixChirho::NoneChirho => ITintegerChirho(IntegralLitChirho {
                negative_chirho,
                value_chirho,
            }),
            SuffixChirho::HashChirho => ITprimintChirho(value_chirho),
            SuffixChirho::TwoHashesChirho => ITprimwordChirho(value_chirho),
            SuffixChirho::TypeChirho => match suffix_chirho {
                "#Word" => ITprimwordChirho(value_chirho),
                "#Word8" => ITprimword8Chirho(value_chirho),
                "#Word16" => ITprimword16Chirho(value_chirho),
                "#Word32" => ITprimword32Chirho(value_chirho),
                "#Word64" => ITprimword64Chirho(value_chirho),
                "#Int" => ITprimintChirho(value_chirho),
                "#Int8" => ITprimint8Chirho(value_chirho),
                "#Int16" => ITprimint16Chirho(value_chirho),
                "#Int32" => ITprimint32Chirho(value_chirho),
                "#Int64" => ITprimint64Chirho(value_chirho),
                _ => return self.parse_fail_chirho(),
            },
        })
    }
}

fn integer_chirho(negative_chirho: bool, digits_chirho: &str, radix_chirho: u32) -> BigInt {
    let value_chirho =
        BigInt::parse_bytes(digits_chirho.as_bytes(), radix_chirho).unwrap_or_default();
    if negative_chirho {
        -value_chirho
    } else {
        value_chirho
    }
}

/// `readFractionalLit`: the digits with their point taken out, and how far it stood in.
fn fractional_chirho(
    negative_chirho: bool,
    text_chirho: &str,
    radix_chirho: u32,
) -> FractionalLitChirho {
    let mark_chirho = if radix_chirho == 16 {
        ['p', 'P']
    } else {
        ['e', 'E']
    };
    let (digits_chirho, exponent_chirho) = text_chirho
        .split_once(mark_chirho)
        .unwrap_or((text_chirho, "0"));
    let (whole_chirho, part_chirho) = digits_chirho.split_once('.').unwrap_or((digits_chirho, ""));
    FractionalLitChirho {
        negative_chirho,
        digits_chirho: integer_chirho(
            negative_chirho,
            &format!("{whole_chirho}{part_chirho}"),
            radix_chirho,
        ),
        places_chirho: u32::try_from(part_chirho.len()).unwrap_or(u32::MAX),
        exponent_chirho: match exponent_chirho.strip_prefix('-') {
            Some(exponent_chirho) => integer_chirho(true, exponent_chirho, 10),
            None => integer_chirho(
                false,
                exponent_chirho.strip_prefix('+').unwrap_or(exponent_chirho),
                10,
            ),
        },
        base_chirho: if radix_chirho == 16 {
            FractionalBaseChirho::TwoChirho
        } else {
            FractionalBaseChirho::TenChirho
        },
    }
}
