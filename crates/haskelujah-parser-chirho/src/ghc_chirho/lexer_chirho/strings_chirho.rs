// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! String and character literals: the rules of `Lexer.x` for them, with
//! `compiler/GHC/Parser/String.hs`, which resolves gaps and escapes and strips the
//! indentation of a multi-line string.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (literals)

use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;

use super::actions_chirho::ActionResultChirho;
use crate::ghc_chirho::character_chirho::{
    is_ascii_space_chirho, is_double_smart_quote_chirho, is_graphic_chirho, is_smart_quote_chirho,
    is_space_chirho, is_uni_graphic_chirho, is_white_chirho,
};
use crate::ghc_chirho::message_chirho::{PResultChirho, PsErrorChirho};
use crate::ghc_chirho::state_chirho::PStateChirho;
use crate::ghc_chirho::token_chirho::TokenChirho;

/// `longEscapeCodes`, in GHC's order: `SOH` before `SO`.
const LONG_ESCAPES_CHIRHO: [(&str, u32); 34] = [
    ("NUL", 0x00),
    ("SOH", 0x01),
    ("STX", 0x02),
    ("ETX", 0x03),
    ("EOT", 0x04),
    ("ENQ", 0x05),
    ("ACK", 0x06),
    ("BEL", 0x07),
    ("BS", 0x08),
    ("HT", 0x09),
    ("LF", 0x0a),
    ("VT", 0x0b),
    ("FF", 0x0c),
    ("CR", 0x0d),
    ("SO", 0x0e),
    ("SI", 0x0f),
    ("DLE", 0x10),
    ("DC1", 0x11),
    ("DC2", 0x12),
    ("DC3", 0x13),
    ("DC4", 0x14),
    ("NAK", 0x15),
    ("SYN", 0x16),
    ("ETB", 0x17),
    ("CAN", 0x18),
    ("EM", 0x19),
    ("SUB", 0x1a),
    ("ESC", 0x1b),
    ("FS", 0x1c),
    ("GS", 0x1d),
    ("RS", 0x1e),
    ("US", 0x1f),
    ("SP", 0x20),
    ("DEL", 0x7f),
];

/// Where a string stopped being one.
pub(super) struct StoppedChirho {
    /// The character that no string has there.
    pub(super) stuck_chirho: usize,
    /// How far a typographic quotation mark is looked for.
    pub(super) quote_limit_chirho: usize,
}

/// An escape for a number above the last character.
struct EscapeRangeChirho;

impl PStateChirho<'_> {
    /// `@char` between quotes: where the literal that starts here ends.
    pub(super) fn character_end_chirho(&self, start_chirho: usize) -> Option<usize> {
        let first_chirho = self.char_at_chirho(start_chirho + 1)?;
        let closed_chirho = |end_chirho: usize| {
            (self.char_at_chirho(end_chirho) == Some('\'')).then_some(end_chirho + 1)
        };
        if first_chirho != '\\' {
            return (first_chirho != '\''
                && (is_graphic_chirho(first_chirho) || is_space_chirho(first_chirho)))
            .then(|| closed_chirho(start_chirho + 1 + first_chirho.len_utf8()))?;
        }
        self.whole_escape_chirho(start_chirho + 2, closed_chirho)
    }

    /// `@escape` after its backslash: the first of its ends that will do.
    fn whole_escape_chirho(
        &self,
        escape_chirho: usize,
        wanted_chirho: impl Fn(usize) -> Option<usize>,
    ) -> Option<usize> {
        match self.char_at_chirho(escape_chirho)? {
            'a' | 'b' | 'f' | 'n' | 'r' | 't' | 'v' | '\\' | '"' | '\'' => {
                wanted_chirho(escape_chirho + 1)
            }
            '^' if self.is_control_chirho(escape_chirho + 1) => wanted_chirho(escape_chirho + 2),
            '0'..='9' => wanted_chirho(self.digits_chirho(escape_chirho, 10)?),
            'o' => wanted_chirho(self.digits_chirho(escape_chirho + 1, 8)?),
            'x' => wanted_chirho(self.digits_chirho(escape_chirho + 1, 16)?),
            _ => LONG_ESCAPES_CHIRHO.iter().find_map(|(name_chirho, _)| {
                self.starts_with_chirho(escape_chirho, name_chirho)
                    .then(|| wanted_chirho(escape_chirho + name_chirho.len()))?
            }),
        }
    }

    /// The character at which the literal that starts here is found not to be one.
    pub(super) fn literal_stuck_chirho(&self, start_chirho: usize) -> usize {
        match self.char_at_chirho(start_chirho) {
            Some('"') => match self.string_end_chirho(start_chirho) {
                Ok(end_chirho) => end_chirho,
                Err(stopped_chirho) => stopped_chirho.stuck_chirho,
            },
            Some('\'') if self.char_at_chirho(start_chirho + 1) == Some('\\') => self
                .whole_escape_chirho(start_chirho + 2, Some)
                .unwrap_or_else(|| self.escape_stuck_chirho(start_chirho + 1)),
            Some('\'') => start_chirho + 1,
            _ => start_chirho,
        }
    }

    /// The character at which what a backslash begins is found to be no escape.
    fn escape_stuck_chirho(&self, backslash_chirho: usize) -> usize {
        let escape_chirho = backslash_chirho + 1;
        match self.char_at_chirho(escape_chirho) {
            Some('^' | 'o' | 'x') => escape_chirho + 1,
            Some(c_chirho) if is_white_chirho(c_chirho) => {
                self.run_chirho(escape_chirho, is_white_chirho)
            }
            // The rule for typographic quotation marks takes one of these.
            Some(c_chirho) if is_uni_graphic_chirho(c_chirho) => {
                escape_chirho + c_chirho.len_utf8()
            }
            _ => LONG_ESCAPES_CHIRHO
                .iter()
                .map(|(name_chirho, _)| {
                    let same_chirho = name_chirho
                        .bytes()
                        .zip(self.source_chirho[escape_chirho..].bytes())
                        .take_while(|(name_chirho, read_chirho)| name_chirho == read_chirho);
                    escape_chirho + same_chirho.count()
                })
                .max()
                .unwrap_or(escape_chirho),
        }
    }

    /// `@cntrl`.
    fn is_control_chirho(&self, offset_chirho: usize) -> bool {
        matches!(
            self.char_at_chirho(offset_chirho),
            Some('A'..='Z' | '@' | '[' | '\\' | ']' | '^' | '_')
        )
    }

    /// `@stringchar* \"`: where the string that starts here ends.
    pub(super) fn string_end_chirho(&self, start_chirho: usize) -> Result<usize, StoppedChirho> {
        let mut offset_chirho = start_chirho + 1;
        loop {
            match self.char_at_chirho(offset_chirho) {
                Some('"') => return Ok(offset_chirho + 1),
                Some('\\') => match self.escape_end_chirho(offset_chirho) {
                    Some(end_chirho) => offset_chirho = end_chirho,
                    None => {
                        let quote_chirho = self
                            .char_at_chirho(offset_chirho + 1)
                            .filter(|c_chirho| is_smart_quote_chirho(*c_chirho));
                        return Err(StoppedChirho {
                            stuck_chirho: self.escape_stuck_chirho(offset_chirho),
                            quote_limit_chirho: match quote_chirho {
                                Some(quote_chirho) => offset_chirho + 1 + quote_chirho.len_utf8(),
                                None => offset_chirho,
                            },
                        });
                    }
                },
                Some(c_chirho) if is_graphic_chirho(c_chirho) || is_space_chirho(c_chirho) => {
                    offset_chirho += c_chirho.len_utf8();
                }
                _ => {
                    return Err(StoppedChirho {
                        stuck_chirho: offset_chirho,
                        quote_limit_chirho: offset_chirho,
                    });
                }
            }
        }
    }

    /// `@escape` or `@gap`: an offset inside or after the escape from which plain
    /// characters go on. Digits after the first are plain characters for this purpose.
    fn escape_end_chirho(&self, backslash_chirho: usize) -> Option<usize> {
        let escape_chirho = backslash_chirho + 1;
        match self.char_at_chirho(escape_chirho)? {
            'a' | 'b' | 'f' | 'n' | 'r' | 't' | 'v' | '\\' | '"' | '\'' | '&' | '0'..='9' => {
                Some(escape_chirho + 1)
            }
            '^' => self
                .is_control_chirho(escape_chirho + 1)
                .then_some(escape_chirho + 2),
            'o' => self
                .digits_chirho(escape_chirho + 1, 8)
                .map(|_| escape_chirho + 2),
            'x' => self
                .digits_chirho(escape_chirho + 1, 16)
                .map(|_| escape_chirho + 2),
            c_chirho if is_white_chirho(c_chirho) => {
                let end_chirho = self.run_chirho(escape_chirho, is_white_chirho);
                (self.char_at_chirho(end_chirho) == Some('\\')).then_some(end_chirho + 1)
            }
            _ => LONG_ESCAPES_CHIRHO
                .iter()
                .filter(|(name_chirho, _)| self.starts_with_chirho(escape_chirho, name_chirho))
                .map(|(name_chirho, _)| escape_chirho + name_chirho.len())
                .min(),
        }
    }

    /// `lexString`: the characters a text between quotes stands for.
    pub(super) fn string_codes_chirho(
        &mut self,
        start_chirho: usize,
        text_chirho: &str,
    ) -> PResultChirho<Vec<u32>> {
        let characters_chirho: Vec<char> = text_chirho.chars().collect();
        self.resolved_chirho(
            start_chirho,
            text_chirho,
            &collapse_gaps_chirho(&characters_chirho),
        )
    }

    fn resolved_chirho(
        &mut self,
        start_chirho: usize,
        text_chirho: &str,
        characters_chirho: &[char],
    ) -> PResultChirho<Vec<u32>> {
        resolve_escapes_chirho(characters_chirho).or_else(|EscapeRangeChirho| {
            let digit_chirho = self.overflow_chirho(start_chirho, start_chirho + text_chirho.len());
            self.report_chirho(digit_chirho, digit_chirho, "numeric escape out of range")
        })
    }

    /// The digit with which the first escape for a number goes above the last character.
    fn overflow_chirho(&self, start_chirho: usize, end_chirho: usize) -> usize {
        let mut offset_chirho = start_chirho;
        while offset_chirho < end_chirho
            && let Some(c_chirho) = self.char_at_chirho(offset_chirho)
        {
            offset_chirho += c_chirho.len_utf8();
            if c_chirho != '\\' {
                continue;
            }
            let radix_chirho = match self.char_at_chirho(offset_chirho) {
                Some('x') => 16,
                Some('o') => 8,
                Some('0'..='9') => 10,
                Some(white_chirho) if is_white_chirho(white_chirho) => {
                    offset_chirho = self.run_chirho(offset_chirho, is_white_chirho) + 1;
                    continue;
                }
                Some(other_chirho) => {
                    offset_chirho += other_chirho.len_utf8();
                    continue;
                }
                None => break,
            };
            offset_chirho += usize::from(radix_chirho != 10);
            let mut value_chirho = 0;
            while let Some(digit_chirho) = self
                .char_at_chirho(offset_chirho)
                .and_then(|c_chirho| c_chirho.to_digit(radix_chirho))
            {
                value_chirho = value_chirho * radix_chirho + digit_chirho;
                if value_chirho > 0x10_ffff {
                    return offset_chirho;
                }
                offset_chirho += 1;
            }
        }
        start_chirho
    }

    /// `tok_string`.
    pub(super) fn string_chirho(
        &mut self,
        text_chirho: &str,
        span_chirho: SpanChirho,
    ) -> PResultChirho<TokenChirho> {
        let (literal_chirho, primitive_chirho) = match text_chirho.strip_suffix('#') {
            Some(literal_chirho) => (literal_chirho, true),
            None => (text_chirho, false),
        };
        let codes_chirho = self.string_codes_chirho(
            self.last_start_chirho.offset_chirho + 1,
            &literal_chirho[1..literal_chirho.len() - 1],
        )?;
        if !primitive_chirho {
            return Ok(TokenChirho::ITstringChirho(codes_chirho.into()));
        }
        let bytes_chirho: Rc<[u8]> = codes_chirho
            .iter()
            .filter_map(|code_chirho| u8::try_from(*code_chirho).ok())
            .collect();
        if bytes_chirho.len() != codes_chirho.len() {
            self.error_chirho(span_chirho, PsErrorChirho::PsErrPrimStringInvalidCharChirho);
        }
        Ok(TokenChirho::ITprimstringChirho(bytes_chirho))
    }

    /// `tok_char`.
    pub(super) fn character_chirho(
        &mut self,
        text_chirho: &str,
        span_chirho: SpanChirho,
    ) -> PResultChirho<TokenChirho> {
        let (literal_chirho, primitive_chirho) = match text_chirho.strip_suffix('#') {
            Some(literal_chirho) => (literal_chirho, true),
            None => (text_chirho, false),
        };
        let codes_chirho = self.string_codes_chirho(
            self.last_start_chirho.offset_chirho + 1,
            &literal_chirho[1..literal_chirho.len() - 1],
        )?;
        match codes_chirho.as_slice() {
            [code_chirho] if primitive_chirho => Ok(TokenChirho::ITprimcharChirho(*code_chirho)),
            [code_chirho] => Ok(TokenChirho::ITcharChirho(*code_chirho)),
            // `'\1_2'`, which the rule takes and no character is.
            _ => self.lexical_error_chirho(span_chirho, "in a character literal"),
        }
    }

    /// `tok_string_multi`. The opening quotes have been read.
    pub(super) fn multiline_string_chirho(&mut self) -> ActionResultChirho {
        let start_chirho = self.last_start_chirho.offset_chirho;
        let content_chirho = self.last_end_chirho.offset_chirho;
        let mut offset_chirho = content_chirho;
        // Tabs may stand at the start of a line only.
        let mut line_start_chirho = false;
        loop {
            if self.starts_with_chirho(offset_chirho, "\"\"\"") {
                break;
            }
            let Some(c_chirho) = self.char_at_chirho(offset_chirho) else {
                return match self.double_smart_quote_chirho(content_chirho) {
                    Some(quote_chirho) => self.fatal_chirho(
                        self.span_chirho(quote_chirho, quote_chirho),
                        PsErrorChirho::PsErrUnicodeCharLooksLikeChirho,
                    ),
                    None => self.report_chirho(offset_chirho, offset_chirho, "lexical error"),
                };
            };
            let next_chirho = match c_chirho {
                '\n' | '\r' | '\x0c' => {
                    line_start_chirho = true;
                    offset_chirho += 1;
                    continue;
                }
                '\t' if line_start_chirho => {
                    offset_chirho += 1;
                    continue;
                }
                '\\' => self.escape_end_chirho(offset_chirho),
                _ if is_graphic_chirho(c_chirho) || is_space_chirho(c_chirho) => {
                    Some(offset_chirho + c_chirho.len_utf8())
                }
                _ => None,
            };
            let Some(next_chirho) = next_chirho else {
                return self.report_chirho(offset_chirho, offset_chirho, "lexical error");
            };
            line_start_chirho &=
                c_chirho == ' ' || (c_chirho == '\\' && self.is_gap_chirho(offset_chirho));
            offset_chirho = next_chirho;
        }
        let text_chirho = &self.source_chirho[content_chirho..offset_chirho];
        self.advance_to_chirho(offset_chirho + 3);
        let codes_chirho =
            self.resolved_chirho(content_chirho, text_chirho, &multiline_chirho(text_chirho))?;
        Ok(Some((
            self.span_chirho(start_chirho, offset_chirho + 3),
            TokenChirho::ITstringMultiChirho(codes_chirho.into()),
        )))
    }

    /// `findSmartQuote`: the mark that was meant to end the string, if there is one.
    fn double_smart_quote_chirho(&self, start_chirho: usize) -> Option<usize> {
        let mut characters_chirho = self.source_chirho[start_chirho..].char_indices();
        while let Some((index_chirho, c_chirho)) = characters_chirho.next() {
            if c_chirho == '\\' {
                characters_chirho.next();
            } else if is_double_smart_quote_chirho(c_chirho) {
                return Some(start_chirho + index_chirho);
            }
        }
        None
    }

    fn is_gap_chirho(&self, backslash_chirho: usize) -> bool {
        self.char_at_chirho(backslash_chirho + 1)
            .is_some_and(is_white_chirho)
    }
}

/// `collapseGaps`: a gap becomes `\&`, which stands for nothing.
fn collapse_gaps_chirho(characters_chirho: &[char]) -> Vec<char> {
    let mut result_chirho = Vec::with_capacity(characters_chirho.len());
    let mut rest_chirho = characters_chirho;
    loop {
        rest_chirho = match rest_chirho {
            [] => return result_chirho,
            ['\\', space_chirho, after_chirho @ ..] if is_ascii_space_chirho(*space_chirho) => {
                result_chirho.extend(['\\', '&']);
                let end_chirho = after_chirho
                    .iter()
                    .position(|c_chirho| *c_chirho == '\\')
                    .map_or(after_chirho.len(), |index_chirho| index_chirho + 1);
                &after_chirho[end_chirho..]
            }
            ['\\', '\\', after_chirho @ ..] => {
                result_chirho.extend(['\\', '\\']);
                after_chirho
            }
            ['\\', '^', '\\', after_chirho @ ..] => {
                result_chirho.extend(['\\', '^', '\\']);
                after_chirho
            }
            [c_chirho, after_chirho @ ..] => {
                result_chirho.push(*c_chirho);
                after_chirho
            }
        };
    }
}

/// `resolveEscapes`.
fn resolve_escapes_chirho(characters_chirho: &[char]) -> Result<Vec<u32>, EscapeRangeChirho> {
    let mut result_chirho = Vec::with_capacity(characters_chirho.len());
    let mut rest_chirho = characters_chirho;
    while let [first_chirho, after_chirho @ ..] = rest_chirho {
        if *first_chirho != '\\' {
            result_chirho.push(u32::from(*first_chirho));
            rest_chirho = after_chirho;
            continue;
        }
        let (code_chirho, next_chirho) = match after_chirho {
            ['&', next_chirho @ ..] => {
                rest_chirho = next_chirho;
                continue;
            }
            ['a', next_chirho @ ..] => (0x07, next_chirho),
            ['b', next_chirho @ ..] => (0x08, next_chirho),
            ['f', next_chirho @ ..] => (0x0c, next_chirho),
            ['n', next_chirho @ ..] => (0x0a, next_chirho),
            ['r', next_chirho @ ..] => (0x0d, next_chirho),
            ['t', next_chirho @ ..] => (0x09, next_chirho),
            ['v', next_chirho @ ..] => (0x0b, next_chirho),
            [c_chirho @ ('\\' | '"' | '\''), next_chirho @ ..] => {
                (u32::from(*c_chirho), next_chirho)
            }
            ['x', next_chirho @ ..] => escape_number_chirho(next_chirho, 16)?,
            ['o', next_chirho @ ..] => escape_number_chirho(next_chirho, 8)?,
            ['0'..='9', ..] => escape_number_chirho(after_chirho, 10)?,
            ['^', c_chirho, next_chirho @ ..] => (
                u32::from(*c_chirho).wrapping_sub(u32::from('@')),
                next_chirho,
            ),
            _ => LONG_ESCAPES_CHIRHO
                .iter()
                .find(|(name_chirho, _)| {
                    name_chirho.len() <= after_chirho.len()
                        && name_chirho
                            .chars()
                            .eq(after_chirho[..name_chirho.len()].iter().copied())
                })
                .map_or(
                    (u32::from('\\'), after_chirho),
                    |(name_chirho, code_chirho)| (*code_chirho, &after_chirho[name_chirho.len()..]),
                ),
        };
        result_chirho.push(code_chirho);
        rest_chirho = next_chirho;
    }
    Ok(result_chirho)
}

/// `parseNum`.
fn escape_number_chirho(
    characters_chirho: &[char],
    radix_chirho: u32,
) -> Result<(u32, &[char]), EscapeRangeChirho> {
    let mut value_chirho = 0;
    let mut rest_chirho = characters_chirho;
    while let [first_chirho, after_chirho @ ..] = rest_chirho
        && let Some(digit_chirho) = first_chirho.to_digit(radix_chirho)
    {
        value_chirho = value_chirho * radix_chirho + digit_chirho;
        if value_chirho > 0x10_ffff {
            return Err(EscapeRangeChirho);
        }
        rest_chirho = after_chirho;
    }
    Ok((value_chirho, rest_chirho))
}

/// `lexMultilineString`, up to its escapes.
fn multiline_chirho(text_chirho: &str) -> Vec<char> {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let text_chirho: String = collapse_gaps_chirho(&characters_chirho)
        .into_iter()
        .collect();
    // `normalizeEOL`.
    let text_chirho = text_chirho
        .replace("\r\n", "\n")
        .replace(['\r', '\x0c'], "\n");
    // `expandLeadingTabs`.
    let mut expanded_chirho = String::with_capacity(text_chirho.len());
    let mut column_chirho = 0;
    for c_chirho in text_chirho.chars() {
        match c_chirho {
            '\t' => {
                let fill_chirho = 8 - column_chirho % 8;
                expanded_chirho.extend(std::iter::repeat_n(' ', fill_chirho));
                column_chirho += fill_chirho;
            }
            _ => {
                expanded_chirho.push(c_chirho);
                column_chirho = if c_chirho == '\n' {
                    0
                } else {
                    column_chirho + 1
                };
            }
        }
    }
    let blank_chirho = |line_chirho: &str| line_chirho.chars().all(is_ascii_space_chirho);
    // `getCommonWsPrefix`.
    let indentation_chirho = expanded_chirho
        .split('\n')
        .skip(1)
        .filter(|line_chirho| !blank_chirho(line_chirho))
        .map(|line_chirho| {
            line_chirho
                .chars()
                .take_while(|c_chirho| is_ascii_space_chirho(*c_chirho))
                .count()
        })
        .min()
        .unwrap_or(0);
    // `rmCommonWhitespacePrefix` and `collapseOnlyWsLines`, neither of which touches the
    // first line.
    let lines_chirho: Vec<String> = expanded_chirho
        .split('\n')
        .enumerate()
        .map(|(index_chirho, line_chirho)| {
            if index_chirho == 0 {
                line_chirho.to_owned()
            } else if blank_chirho(line_chirho) {
                String::new()
            } else {
                line_chirho.chars().skip(indentation_chirho).collect()
            }
        })
        .collect();
    let joined_chirho = lines_chirho.join("\n");
    // `rmFirstNewline` and `rmLastNewline`.
    let joined_chirho = joined_chirho.strip_prefix('\n').unwrap_or(&joined_chirho);
    joined_chirho
        .strip_suffix('\n')
        .unwrap_or(joined_chirho)
        .chars()
        .collect()
}
