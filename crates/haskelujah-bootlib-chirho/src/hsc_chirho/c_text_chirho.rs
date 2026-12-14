// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The little of C that typing mode reads itself, where hsc2hs leaves the text to its C
//! compiler: comments, the arguments of a macro call, the names in a condition, the `#`
//! operator, and the two text functions hsc2hs and its template apply to names
//! (`showCString` in `C.hs`, `hsc_haskellize` in `template-hsc.h`).
//!
//! Every text here holds one character per byte of the `.hsc` file, as hsc2hs reads it.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

/// The end of a string or character literal that starts at `start_chirho`: the index
/// after its closing quote, or the end of the line or text when it has none.
fn literal_end_chirho(characters_chirho: &[char], start_chirho: usize) -> usize {
    let quote_chirho = characters_chirho[start_chirho];
    let mut index_chirho = start_chirho + 1;
    while let Some(&character_chirho) = characters_chirho.get(index_chirho) {
        match character_chirho {
            '\n' => return index_chirho,
            '\\' => index_chirho += 2,
            _ if character_chirho == quote_chirho => return index_chirho + 1,
            _ => index_chirho += 1,
        }
    }
    characters_chirho.len()
}

/// The text with every comment replaced by one space, as the third phase of C
/// translation does. A `//` comment ends before its line break, and one that is never
/// closed runs to the end. Literals are kept whole, so nothing in them is a comment.
pub(crate) fn without_comments_chirho(text_chirho: &str) -> String {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let mut output_chirho = String::with_capacity(text_chirho.len());
    let mut index_chirho = 0;
    while let Some(&character_chirho) = characters_chirho.get(index_chirho) {
        let next_chirho = characters_chirho.get(index_chirho + 1).copied();
        match (character_chirho, next_chirho) {
            ('"' | '\'', _) => {
                let end_chirho = literal_end_chirho(&characters_chirho, index_chirho);
                output_chirho.extend(&characters_chirho[index_chirho..end_chirho]);
                index_chirho = end_chirho;
            }
            ('/', Some('*')) => {
                index_chirho += 2;
                while index_chirho < characters_chirho.len()
                    && !(characters_chirho[index_chirho] == '*'
                        && characters_chirho.get(index_chirho + 1) == Some(&'/'))
                {
                    index_chirho += 1;
                }
                index_chirho = (index_chirho + 2).min(characters_chirho.len());
                output_chirho.push(' ');
            }
            ('/', Some('/')) => {
                while index_chirho < characters_chirho.len()
                    && characters_chirho[index_chirho] != '\n'
                {
                    index_chirho += 1;
                }
                output_chirho.push(' ');
            }
            _ => {
                output_chirho.push(character_chirho);
                index_chirho += 1;
            }
        }
    }
    output_chirho
}

/// Whether a character is white space to C.
fn is_c_space_chirho(character_chirho: char) -> bool {
    matches!(
        character_chirho,
        ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r'
    )
}

/// Whether a text is only white space to C, or empty.
pub(crate) fn is_blank_chirho(text_chirho: &str) -> bool {
    text_chirho.chars().all(is_c_space_chirho)
}

/// Whether parentheses outside literals pair up in a text without comments.
pub(crate) fn parentheses_balance_chirho(text_chirho: &str) -> bool {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let mut depth_chirho = 0_usize;
    let mut index_chirho = 0;
    while let Some(&character_chirho) = characters_chirho.get(index_chirho) {
        match character_chirho {
            '"' | '\'' => {
                index_chirho = literal_end_chirho(&characters_chirho, index_chirho);
                continue;
            }
            '(' => depth_chirho += 1,
            ')' => match depth_chirho.checked_sub(1) {
                Some(outer_chirho) => depth_chirho = outer_chirho,
                None => return false,
            },
            _ => {}
        }
        index_chirho += 1;
    }
    depth_chirho == 0
}

/// The arguments of a call of a function-like macro whose parentheses hold this text,
/// which has no comments: the text cut at each comma outside parentheses and literals.
/// Brackets and braces do not group, in C as here. An empty text is one empty argument.
pub(crate) fn macro_arguments_chirho(text_chirho: &str) -> Vec<String> {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let mut arguments_chirho = vec![String::new()];
    let mut depth_chirho = 0_usize;
    let mut index_chirho = 0;
    while let Some(&character_chirho) = characters_chirho.get(index_chirho) {
        let current_chirho = arguments_chirho
            .last_mut()
            .expect("there is always a current argument");
        match character_chirho {
            '"' | '\'' => {
                let end_chirho = literal_end_chirho(&characters_chirho, index_chirho);
                current_chirho.extend(&characters_chirho[index_chirho..end_chirho]);
                index_chirho = end_chirho;
                continue;
            }
            ',' if depth_chirho == 0 => arguments_chirho.push(String::new()),
            '(' => {
                depth_chirho += 1;
                current_chirho.push(character_chirho);
            }
            ')' => {
                depth_chirho = depth_chirho.saturating_sub(1);
                current_chirho.push(character_chirho);
            }
            _ => current_chirho.push(character_chirho),
        }
        index_chirho += 1;
    }
    arguments_chirho
}

/// Whether a character can stand in an identifier after its first one. clang accepts a
/// dollar sign by default.
fn is_identifier_rest_chirho(character_chirho: char) -> bool {
    character_chirho.is_ascii_alphanumeric() || character_chirho == '_' || character_chirho == '$'
}

/// The identifiers of a preprocessor expression without comments, in order, outside
/// literals and numbers. `defined` is one of them.
pub(crate) fn identifiers_chirho(text_chirho: &str) -> Vec<String> {
    let characters_chirho: Vec<char> = text_chirho.chars().collect();
    let mut names_chirho = Vec::new();
    let mut index_chirho = 0;
    while let Some(&character_chirho) = characters_chirho.get(index_chirho) {
        let starts_number_chirho = character_chirho.is_ascii_digit()
            || (character_chirho == '.'
                && characters_chirho
                    .get(index_chirho + 1)
                    .is_some_and(char::is_ascii_digit));
        if character_chirho == '"' || character_chirho == '\'' {
            index_chirho = literal_end_chirho(&characters_chirho, index_chirho);
        } else if starts_number_chirho {
            // A preprocessing number: digits, letters, dots, and a sign after an exponent.
            index_chirho += 1;
            while let Some(&rest_chirho) = characters_chirho.get(index_chirho) {
                let exponent_sign_chirho = matches!(rest_chirho, '+' | '-')
                    && matches!(characters_chirho[index_chirho - 1], 'e' | 'E' | 'p' | 'P');
                if is_identifier_rest_chirho(rest_chirho)
                    || rest_chirho == '.'
                    || exponent_sign_chirho
                {
                    index_chirho += 1;
                } else {
                    break;
                }
            }
        } else if character_chirho.is_ascii_alphabetic()
            || character_chirho == '_'
            || character_chirho == '$'
        {
            let start_chirho = index_chirho;
            while characters_chirho
                .get(index_chirho)
                .is_some_and(|rest_chirho| is_identifier_rest_chirho(*rest_chirho))
            {
                index_chirho += 1;
            }
            names_chirho.push(
                characters_chirho[start_chirho..index_chirho]
                    .iter()
                    .collect(),
            );
        } else {
            index_chirho += 1;
        }
    }
    names_chirho
}

/// The `#` operator on a macro argument that has no literal in it: the spelling with the
/// white space at either end dropped and each run inside it made one space. Comments are
/// white space.
pub(crate) fn stringized_chirho(text_chirho: &str) -> String {
    without_comments_chirho(text_chirho)
        .split(is_c_space_chirho)
        .filter(|word_chirho| !word_chirho.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// hsc2hs's `showCString`: the text as the inside of a C string literal. A line break
/// ends the literal and starts the next one on a new line, which C joins again.
pub(crate) fn show_c_string_chirho(text_chirho: &str) -> String {
    let mut output_chirho = String::with_capacity(text_chirho.len());
    for character_chirho in text_chirho.chars() {
        match character_chirho {
            '"' => output_chirho.push_str("\\\""),
            '\'' => output_chirho.push_str("\\'"),
            '?' => output_chirho.push_str("\\?"),
            '\\' => output_chirho.push_str("\\\\"),
            ' '..='~' => output_chirho.push(character_chirho),
            '\u{7}' => output_chirho.push_str("\\a"),
            '\u{8}' => output_chirho.push_str("\\b"),
            '\u{c}' => output_chirho.push_str("\\f"),
            '\n' => output_chirho.push_str("\\n\"\n           \""),
            '\r' => output_chirho.push_str("\\r"),
            '\t' => output_chirho.push_str("\\t"),
            '\u{b}' => output_chirho.push_str("\\v"),
            _ => {
                // Three octal digits. Every character here is one byte of the file, so
                // the first digit is at most 3.
                let code_chirho = u32::from(character_chirho);
                output_chirho.push('\\');
                for shift_chirho in [6, 3, 0] {
                    let digit_chirho = (code_chirho >> shift_chirho) & 7;
                    output_chirho.push(char::from_digit(digit_chirho, 8).unwrap_or('?'));
                }
            }
        }
    }
    output_chirho
}

/// `hsc_haskellize` of `template-hsc.h`: the first character in lower case, then each
/// underscore dropped and the character after it in upper case, every other character in
/// lower case. Case changes only ASCII letters, as C's `tolower` and `toupper` do in the
/// C locale.
pub(crate) fn haskellized_chirho(text_chirho: &str) -> String {
    let mut output_chirho = String::with_capacity(text_chirho.len());
    let mut characters_chirho = text_chirho.chars();
    if let Some(first_chirho) = characters_chirho.next() {
        output_chirho.push(first_chirho.to_ascii_lowercase());
    }
    let mut upper_chirho = false;
    for character_chirho in characters_chirho {
        if character_chirho == '_' {
            upper_chirho = true;
        } else {
            output_chirho.push(if upper_chirho {
                character_chirho.to_ascii_uppercase()
            } else {
                character_chirho.to_ascii_lowercase()
            });
            upper_chirho = false;
        }
    }
    output_chirho
}
