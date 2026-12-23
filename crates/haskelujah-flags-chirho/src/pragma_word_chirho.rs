// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The name of a pragma as GHC 9.14.1's lexer tells it (`clean_pragma` and `known_pragma`
//! of `compiler/GHC/Parser/Lexer.x`), and the names it has rules for. A `{-#` with any
//! other name is a comment for GHC.
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

use crate::line_marker_chirho::{UnreadChirho, is_space_chirho, is_unsorted_chirho};

/// The lexer's `twoWordPrags`, spelled as `clean_pragma` leaves them.
pub const TWO_WORD_PRAGMAS_CHIRHO: &[(&str, &str)] = &[
    ("inline", "conlike"),
    ("notinline", "conlike"),
    ("specialize", "inline"),
    ("specialize", "notinline"),
];

/// The lexer's `oneWordPrags` without `column`: pragmas of declarations and expressions.
pub const DECLARATION_PRAGMAS_CHIRHO: &[&str] = &[
    "rules",
    "inline",
    "inlinable",
    "inlineable",
    "notinline",
    "opaque",
    "specialize",
    "source",
    "warning",
    "deprecated",
    "scc",
    "unpack",
    "nounpack",
    "ann",
    "minimal",
    "overlaps",
    "overlappable",
    "overlapping",
    "incoherent",
    "ctype",
    "complete",
];

/// The pragmas with rules of their own in a header: the lexer's `linePrags`,
/// `fileHeaderPrags` and `column`.
pub const HEADER_PRAGMAS_CHIRHO: &[&str] = &[
    "line",
    "column",
    "options",
    "options_ghc",
    "options_haddock",
    "language",
    "include",
];

pub(crate) fn is_pragma_name_byte_chirho(byte_chirho: u8) -> bool {
    byte_chirho.is_ascii_alphanumeric() || byte_chirho == b'_'
}

/// One word of a pragma's name from an offset on, behind any blank text, as
/// `clean_pragma` spells it, with the offset after it. `None` when no name is there.
pub fn pragma_name_chirho(
    text_chirho: &str,
    from_chirho: usize,
) -> Result<Option<(String, usize)>, UnreadChirho> {
    let after_chirho = text_chirho[from_chirho..].trim_start_matches(is_space_chirho);
    let start_chirho = text_chirho.len() - after_chirho.len();
    let length_chirho = after_chirho
        .bytes()
        .take_while(|byte_chirho| is_pragma_name_byte_chirho(*byte_chirho))
        .count();
    if length_chirho == 0 {
        return Ok(None);
    }
    let end_chirho = start_chirho + length_chirho;
    let lower_chirho = after_chirho[..length_chirho].to_ascii_lowercase();
    let name_chirho = match lower_chirho.as_str() {
        "noinline" => "notinline".to_owned(),
        "specialise" => "specialize".to_owned(),
        "constructorlike" => "conlike".to_owned(),
        _ => lower_chirho,
    };
    // A letter outside ASCII right after a known name would make it another name.
    let known_chirho = HEADER_PRAGMAS_CHIRHO.contains(&name_chirho.as_str())
        || DECLARATION_PRAGMAS_CHIRHO.contains(&name_chirho.as_str())
        || name_chirho == "conlike";
    if known_chirho
        && let Some(next_chirho) = after_chirho[length_chirho..].chars().next()
        && is_unsorted_chirho(next_chirho)
    {
        return Err(UnreadChirho {
            start_chirho,
            end_chirho: end_chirho + next_chirho.len_utf8(),
            reason_chirho: "a pragma name followed by a character outside ASCII is not read yet",
        });
    }
    Ok(Some((name_chirho, end_chirho)))
}
