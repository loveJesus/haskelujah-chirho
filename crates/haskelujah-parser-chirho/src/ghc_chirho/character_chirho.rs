// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! How GHC's lexer sorts characters: the character sets at the top of `Lexer.x`, and
//! `adjustChar` (`compiler/GHC/Parser/Lexer/Interface.hs`) for what lies outside ASCII.
//! The classes of the latter are GHC 9.14.1's own answer, printed by
//! `reference-chirho/CharacterClassesChirho.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (reading characters)

use std::sync::LazyLock;

/// What a character outside ASCII is to the lexer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ClassChirho {
    UpperChirho,
    LowerChirho,
    /// A modifier letter: part of a name, never its beginning.
    ModifierChirho,
    /// A mark that takes no room: part of a name, and not alphanumeric.
    MarkChirho,
    DigitChirho,
    SymbolChirho,
    /// Allowed in strings, comments and as one of the lexer's own Unicode brackets.
    GraphicChirho,
    SpaceChirho,
    NothingChirho,
}

/// The runs of the table: where each starts, and its class.
static RUNS_CHIRHO: LazyLock<Vec<(u32, ClassChirho)>> = LazyLock::new(|| {
    include_str!("../../reference-chirho/character-classes-9.14.1-chirho.txt")
        .lines()
        .filter_map(|line_chirho| {
            let class_chirho = match line_chirho.chars().next()? {
                'u' => ClassChirho::UpperChirho,
                'l' => ClassChirho::LowerChirho,
                'm' => ClassChirho::ModifierChirho,
                'a' => ClassChirho::MarkChirho,
                'd' => ClassChirho::DigitChirho,
                's' => ClassChirho::SymbolChirho,
                'g' => ClassChirho::GraphicChirho,
                'w' => ClassChirho::SpaceChirho,
                _ => ClassChirho::NothingChirho,
            };
            let start_chirho = u32::from_str_radix(line_chirho.get(1..)?, 16).ok()?;
            Some((start_chirho, class_chirho))
        })
        .collect()
});

fn class_chirho(character_chirho: char) -> ClassChirho {
    let code_chirho = u32::from(character_chirho);
    let after_chirho =
        RUNS_CHIRHO.partition_point(|(start_chirho, _)| *start_chirho <= code_chirho);
    match after_chirho.checked_sub(1) {
        Some(index_chirho) => RUNS_CHIRHO[index_chirho].1,
        None => ClassChirho::NothingChirho,
    }
}

/// `$small`: what a variable starts with, the underscore included.
pub fn is_small_chirho(c_chirho: char) -> bool {
    match c_chirho {
        'a'..='z' | '_' => true,
        '\0'..='\x7f' => false,
        _ => class_chirho(c_chirho) == ClassChirho::LowerChirho,
    }
}

/// `$large`: what a constructor or a module name starts with.
pub fn is_large_chirho(c_chirho: char) -> bool {
    match c_chirho {
        'A'..='Z' => true,
        '\0'..='\x7f' => false,
        _ => class_chirho(c_chirho) == ClassChirho::UpperChirho,
    }
}

/// `$idchar`.
pub fn is_id_char_chirho(c_chirho: char) -> bool {
    match c_chirho {
        '\'' => true,
        _ => is_pragma_char_chirho(c_chirho),
    }
}

/// `$pragmachar`.
pub fn is_pragma_char_chirho(c_chirho: char) -> bool {
    match c_chirho {
        'a'..='z' | 'A'..='Z' | '0'..='9' | '_' => true,
        '\0'..='\x7f' => false,
        _ => matches!(
            class_chirho(c_chirho),
            ClassChirho::UpperChirho
                | ClassChirho::LowerChirho
                | ClassChirho::ModifierChirho
                | ClassChirho::MarkChirho
                | ClassChirho::DigitChirho
        ),
    }
}

/// `$symbol`: what an operator is made of.
pub fn is_symbol_char_chirho(c_chirho: char) -> bool {
    match c_chirho {
        '!' | '#' | '$' | '%' | '&' | '*' | '+' | '.' | '/' | '<' | '=' | '>' | '?' | '@'
        | '\\' | '^' | '|' | '-' | '~' | ':' => true,
        '\0'..='\x7f' => false,
        _ => class_chirho(c_chirho) == ClassChirho::SymbolChirho,
    }
}

/// `$unigraphic`: graphic, and nothing else.
pub fn is_uni_graphic_chirho(c_chirho: char) -> bool {
    !c_chirho.is_ascii() && class_chirho(c_chirho) == ClassChirho::GraphicChirho
}

/// `$graphic`.
pub fn is_graphic_chirho(c_chirho: char) -> bool {
    match c_chirho {
        '!'..='~' => true,
        '\0'..='\x7f' => false,
        _ => !matches!(
            class_chirho(c_chirho),
            ClassChirho::SpaceChirho | ClassChirho::NothingChirho
        ),
    }
}

/// `$space`.
pub fn is_space_chirho(c_chirho: char) -> bool {
    c_chirho == ' ' || (!c_chirho.is_ascii() && class_chirho(c_chirho) == ClassChirho::SpaceChirho)
}

/// `$whitechar`.
pub fn is_white_chirho(c_chirho: char) -> bool {
    is_ascii_space_chirho(c_chirho) || is_space_chirho(c_chirho)
}

/// `is_space` of `GHC.Parser.CharClass`, which knows ASCII only.
pub fn is_ascii_space_chirho(c_chirho: char) -> bool {
    matches!(c_chirho, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ')
}

/// `Data.Char.isAlphaNum`.
pub fn is_alphanumeric_chirho(c_chirho: char) -> bool {
    match c_chirho {
        'a'..='z' | 'A'..='Z' | '0'..='9' => true,
        '\0'..='\x7f' => false,
        _ => matches!(
            class_chirho(c_chirho),
            ClassChirho::UpperChirho
                | ClassChirho::LowerChirho
                | ClassChirho::ModifierChirho
                | ClassChirho::DigitChirho
        ),
    }
}

/// `isDoubleSmartQuote`.
pub fn is_double_smart_quote_chirho(c_chirho: char) -> bool {
    matches!(c_chirho, '\u{201c}' | '\u{201d}')
}

/// `isSingleSmartQuote` or `isDoubleSmartQuote`.
pub fn is_smart_quote_chirho(c_chirho: char) -> bool {
    matches!(c_chirho, '\u{2018}' | '\u{2019}') || is_double_smart_quote_chirho(c_chirho)
}
