// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Lines and pragmas that only say where the text came from, as GHC 9.14.1's lexer reads
//! them (`compiler/GHC/Parser/Lexer.x`, the states `bol`, `layout`, `line_prag1`,
//! `line_prag1a`, `line_prag2` and `line_prag2a`): `# 12 "file"` as a C preprocessor
//! writes it, `#line 12 "file"`, `{-# LINE 12 "file" #-}` as hsc2hs writes it, and the
//! `#pragma` and `#!` lines the lexer passes over.
//!
//! The header reader of this crate and the lexer of `haskelujah-parser` both read them
//! through these functions, so the header of a source and its body cannot come to
//! disagree about what such a line is.
//!
//! GHC sorts characters outside ASCII by their Unicode category, and its lexer passes
//! over a comment inside a marker. Neither is done here yet: both are
//! [`MarkerFaultChirho::UnreadChirho`], which says GHC reads the text and this does not,
//! and never a guess.
//! workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho

/// Haskell's `isSpace`, which is also the lexer's `$whitechar`.
pub(crate) fn is_space_chirho(character_chirho: char) -> bool {
    matches!(
        character_chirho,
        ' ' | '\t'..='\r'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
    )
}

/// A character whose Unicode category the lexer's rules would have to know.
pub(crate) fn is_unsorted_chirho(character_chirho: char) -> bool {
    !character_chirho.is_ascii() && !is_space_chirho(character_chirho)
}

/// Text GHC's lexer reads and nothing here reads yet: the bytes in the way, and what they
/// are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnreadChirho {
    pub start_chirho: usize,
    pub end_chirho: usize,
    pub reason_chirho: &'static str,
}

/// Why a line marker or a `LINE` pragma was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerFaultChirho {
    /// GHC's lexer cannot read it either: a lexical error there.
    BrokenChirho,
    UnreadChirho(UnreadChirho),
}

impl From<UnreadChirho> for MarkerFaultChirho {
    fn from(unread_chirho: UnreadChirho) -> Self {
        Self::UnreadChirho(unread_chirho)
    }
}

/// The line number and the file name a marker carries, as byte ranges of the text it
/// stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerChirho {
    /// The digits, with any underscores between them.
    pub number_chirho: (usize, usize),
    /// The name between its quotes, as written.
    pub name_chirho: (usize, usize),
    /// The byte after the marker: the end of its line, or the byte after a pragma's close.
    pub end_chirho: usize,
}

impl MarkerChirho {
    /// The number GHC gives the line that follows the marker. `None` when it is too large
    /// to count with.
    pub fn line_chirho(&self, text_chirho: &str) -> Option<u64> {
        text_chirho[self.number_chirho.0..self.number_chirho.1]
            .bytes()
            .filter(|byte_chirho| *byte_chirho != b'_')
            .try_fold(0u64, |number_chirho, digit_chirho| {
                number_chirho
                    .checked_mul(10)?
                    .checked_add(u64::from(digit_chirho - b'0'))
            })
    }

    /// The file name as GHC keeps it (`setLineAndFile`): a backslash gives the character
    /// after it, which is how a preprocessor on Windows writes the backslashes of a path.
    pub fn file_chirho(&self, text_chirho: &str) -> String {
        let mut name_chirho = String::new();
        let mut characters_chirho = text_chirho[self.name_chirho.0..self.name_chirho.1].chars();
        while let Some(character_chirho) = characters_chirho.next() {
            let kept_chirho = if character_chirho == '\\' {
                characters_chirho.next().unwrap_or(character_chirho)
            } else {
                character_chirho
            };
            name_chirho.push(kept_chirho);
        }
        name_chirho
    }
}

/// How much of the start of `text_chirho` is blank and on its line: the lexer's
/// `$white_no_nl`.
fn blank_length_chirho(text_chirho: &str) -> usize {
    text_chirho
        .chars()
        .take_while(|character_chirho| {
            *character_chirho != '\n' && is_space_chirho(*character_chirho)
        })
        .map(char::len_utf8)
        .sum()
}

/// The offset behind the blank text at `at_chirho`, inside a line or column pragma. The
/// lexer passes over a comment there as well, which is not read yet.
pub fn skip_blanks_chirho(text_chirho: &str, at_chirho: usize) -> Result<usize, UnreadChirho> {
    let after_chirho = at_chirho + blank_length_chirho(&text_chirho[at_chirho..]);
    let rest_chirho = &text_chirho[after_chirho..];
    if rest_chirho.starts_with("{-") || rest_chirho.starts_with("--") {
        return Err(UnreadChirho {
            start_chirho: after_chirho,
            end_chirho: after_chirho + 1,
            reason_chirho: "a comment inside a line pragma is not read yet",
        });
    }
    Ok(after_chirho)
}

/// The lexer's `@decimal` at an offset: digits with underscores between them. Gives the
/// offset after it.
pub fn decimal_chirho(text_chirho: &str, start_chirho: usize) -> Option<usize> {
    let bytes_chirho = text_chirho.as_bytes();
    let is_digit_chirho =
        |at_chirho: usize| bytes_chirho.get(at_chirho).is_some_and(u8::is_ascii_digit);
    if !is_digit_chirho(start_chirho) {
        return None;
    }
    let mut at_chirho = start_chirho + 1;
    loop {
        let mut ahead_chirho = at_chirho;
        while bytes_chirho.get(ahead_chirho) == Some(&b'_') {
            ahead_chirho += 1;
        }
        if !is_digit_chirho(ahead_chirho) {
            return Some(at_chirho);
        }
        at_chirho = ahead_chirho + 1;
    }
}

/// A line number and a file name in quotes from an offset on, behind any blank text: what
/// the states `line_prag1` and `line_prag2` read. The marker ends behind the closing quote.
fn number_and_name_chirho(
    text_chirho: &str,
    at_chirho: usize,
) -> Result<MarkerChirho, MarkerFaultChirho> {
    let number_start_chirho = skip_blanks_chirho(text_chirho, at_chirho)?;
    let Some(number_end_chirho) = decimal_chirho(text_chirho, number_start_chirho) else {
        return Err(MarkerFaultChirho::BrokenChirho);
    };
    let after_chirho = &text_chirho[number_end_chirho..];
    let blank_chirho = blank_length_chirho(after_chirho);
    let Some(name_chirho) = after_chirho[blank_chirho..].strip_prefix('"') else {
        return Err(MarkerFaultChirho::BrokenChirho);
    };
    if blank_chirho == 0 {
        return Err(MarkerFaultChirho::BrokenChirho);
    }
    let name_start_chirho = number_end_chirho + blank_chirho + 1;
    // The name runs to the last quote of the stretch of printable characters, so a quote
    // further along the line belongs to it.
    let mut stretch_chirho = 0;
    for character_chirho in name_chirho.chars() {
        if character_chirho == ' ' || character_chirho.is_ascii_graphic() {
            stretch_chirho += 1;
            continue;
        }
        // Whether a character outside ASCII is printable decides something only when a
        // quote stands further along the line.
        let line_chirho = &name_chirho[stretch_chirho..];
        let line_chirho = &line_chirho[..line_chirho.find('\n').unwrap_or(line_chirho.len())];
        if is_unsorted_chirho(character_chirho) && line_chirho.contains('"') {
            return Err(UnreadChirho {
                start_chirho: name_start_chirho + stretch_chirho,
                end_chirho: name_start_chirho + stretch_chirho + character_chirho.len_utf8(),
                reason_chirho: "a file name outside ASCII in a line pragma is not read yet",
            }
            .into());
        }
        break;
    }
    let Some(quote_chirho) = name_chirho[..stretch_chirho].rfind('"') else {
        return Err(MarkerFaultChirho::BrokenChirho);
    };
    Ok(MarkerChirho {
        number_chirho: (number_start_chirho, number_end_chirho),
        name_chirho: (name_start_chirho, name_start_chirho + quote_chirho),
        end_chirho: name_start_chirho + quote_chirho + 1,
    })
}

/// A line marker from the byte after its `#` or `#line` on: the states `line_prag1` and
/// `line_prag1a`. The rest of its line belongs to it.
fn marker_rest_chirho(
    text_chirho: &str,
    at_chirho: usize,
) -> Result<MarkerChirho, MarkerFaultChirho> {
    let mut marker_chirho = number_and_name_chirho(text_chirho, at_chirho)?;
    let rest_chirho = &text_chirho[marker_chirho.end_chirho..];
    let line_chirho = &rest_chirho[..rest_chirho.find('\n').unwrap_or(rest_chirho.len())];
    if line_chirho == "{-" {
        // The rule for comments comes first in the lexer and matches as much as the rule
        // for the rest of the line, so a comment opens here and runs on over other lines.
        return Err(UnreadChirho {
            start_chirho: marker_chirho.end_chirho,
            end_chirho: marker_chirho.end_chirho + 1,
            reason_chirho: "a comment that opens on a line marker",
        }
        .into());
    }
    marker_chirho.end_chirho += line_chirho.len();
    Ok(marker_chirho)
}

/// `{-# LINE` from the byte after its name on: the states `line_prag2` and `line_prag2a`.
/// The marker ends behind its `#-}`, or behind the `-}` older versions of GHC wrote and
/// GHC still takes.
pub fn line_pragma_chirho(
    text_chirho: &str,
    after_name_chirho: usize,
) -> Result<MarkerChirho, MarkerFaultChirho> {
    let mut marker_chirho = number_and_name_chirho(text_chirho, after_name_chirho)?;
    let close_chirho = skip_blanks_chirho(text_chirho, marker_chirho.end_chirho)?;
    let rest_chirho = &text_chirho[close_chirho..];
    let length_chirho = if rest_chirho.starts_with("#-}") {
        3
    } else if rest_chirho.starts_with("-}") {
        2
    } else {
        return Err(MarkerFaultChirho::BrokenChirho);
    };
    marker_chirho.end_chirho = close_chirho + length_chirho;
    Ok(marker_chirho)
}

/// What the start of a line holds for the lexer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStartChirho {
    /// `# 12 "file"` or `#line 12 "file"`, with the rest of its line.
    MarkerChirho(MarkerChirho),
    /// A line the lexer passes over with its line end: `#pragma`, `#!`, or `#!` behind one
    /// space. The byte after that line end.
    SkippedChirho { end_chirho: usize },
    /// Nothing the start of a line has a rule for.
    PlainChirho,
}

/// Reads the start of a line. `at_chirho` is the start of the text or the byte after a
/// line end: Alex's `^`.
///
/// `block_opens_chirho`: the last token was a word that opens a layout block (`where`,
/// `let`, `do`, `of`, `if` and their kin) and the block has no token yet. The lexer is in
/// another state there, in which every `#` in the first column begins a marker and no
/// line is passed over.
// workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho (the start of a line)
pub fn line_start_chirho(
    text_chirho: &str,
    at_chirho: usize,
    block_opens_chirho: bool,
) -> Result<LineStartChirho, MarkerFaultChirho> {
    let rest_chirho = &text_chirho[at_chirho..];
    // `followedByDigit`: one space may stand between the `#` and the digit.
    let digit_follows_chirho = rest_chirho.strip_prefix('#').is_some_and(|after_chirho| {
        after_chirho
            .strip_prefix(' ')
            .unwrap_or(after_chirho)
            .starts_with(|character_chirho: char| character_chirho.is_ascii_digit())
    });
    let marker_chirho = if rest_chirho.starts_with("#line") {
        Some(5)
    } else if digit_follows_chirho || (block_opens_chirho && rest_chirho.starts_with('#')) {
        Some(1)
    } else {
        None
    };
    if let Some(length_chirho) = marker_chirho {
        return marker_rest_chirho(text_chirho, at_chirho + length_chirho)
            .map(LineStartChirho::MarkerChirho);
    }
    let whole_line_chirho = !block_opens_chirho
        && ["#pragma", "#!", " #!"]
            .iter()
            .any(|start_chirho| rest_chirho.starts_with(start_chirho));
    if whole_line_chirho && let Some(end_chirho) = rest_chirho.find('\n') {
        return Ok(LineStartChirho::SkippedChirho {
            end_chirho: at_chirho + end_chirho + 1,
        });
    }
    Ok(LineStartChirho::PlainChirho)
}
