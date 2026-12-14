// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The Haskell that hsc2hs's C program prints, with a placeholder for every value.
//!
//! hsc2hs decides most of the output when it writes the C program (`outHeaderHs`,
//! `outTokenHs` and `outTextHs` in `C.hs`), and the program's conditionals only choose
//! among those pieces. So each token's piece is worked out here over the whole file in
//! order, as hsc2hs does, and the pieces of the chosen tokens are put together. A value
//! hsc2hs would compute in C is written in the form its template prints, with 0 as the
//! number (`template-hsc.h`).
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

use super::c_text_chirho::{
    haskellized_chirho, is_blank_chirho, macro_arguments_chirho, parentheses_balance_chirho,
    show_c_string_chirho, stringized_chirho, without_comments_chirho,
};
use super::select_chirho::SelectionChirho;
use super::token_chirho::{TokenChirho, is_space_chirho};
use super::{
    FormChirho, HscErrorChirho, HscErrorKindChirho, PlaceholderChirho, PlaceholderKindChirho,
    error_at_chirho,
};

/// `goodForOptD` of `C.hs`: a `#define` that is not function-like, whose name is not
/// followed by a parenthesis before any white space.
pub(super) fn good_for_opt_d_chirho(argument_chirho: &str) -> bool {
    for character_chirho in argument_chirho.chars() {
        if is_space_chirho(character_chirho) {
            return true;
        }
        if character_chirho == '(' {
            return false;
        }
    }
    true
}

/// `toOptD` of `C.hs`: `NAME` or `NAME=VALUE`, with the white space before the value
/// dropped and the rest kept as written.
fn opt_d_chirho(argument_chirho: &str) -> String {
    match argument_chirho.find(is_space_chirho) {
        None => argument_chirho.to_owned(),
        Some(space_chirho) => {
            let space_length_chirho = argument_chirho[space_chirho..]
                .chars()
                .next()
                .map_or(1, char::len_utf8);
            let value_chirho = argument_chirho[space_chirho + space_length_chirho..]
                .trim_start_matches(is_space_chirho);
            format!("{}={value_chirho}", &argument_chirho[..space_chirho])
        }
    }
}

/// The `LINE` pragma hsc2hs's `hsc_line` prints for a line of a file.
fn line_pragma_chirho(line_chirho: i64, name_chirho: &str) -> String {
    format!(
        "{{-# LINE {line_chirho} \"{}\" #-}}\n",
        show_c_string_chirho(name_chirho)
    )
}

/// What hsc2hs prints for each text token, worked out over all tokens in order: the text,
/// and after its first line break a `LINE` pragma when the output has lost step with the
/// file. Every special that writes C into the program's body loses the step; only
/// `#include`, `#define` and `#undef` write nothing there. Column pragmas are off, as
/// Hadrian leaves them.
fn text_pieces_chirho(tokens_chirho: &[TokenChirho], forms_chirho: &[FormChirho]) -> Vec<String> {
    let mut in_step_chirho = true;
    let mut pieces_chirho = Vec::with_capacity(tokens_chirho.len());
    for (token_chirho, form_chirho) in tokens_chirho.iter().zip(forms_chirho) {
        let TokenChirho::TextChirho {
            position_chirho,
            text_chirho,
        } = token_chirho
        else {
            in_step_chirho &= matches!(form_chirho, FormChirho::FileScopeChirho { .. });
            pieces_chirho.push(String::new());
            continue;
        };
        let piece_chirho = match text_chirho.find('\n') {
            Some(break_chirho) if !in_step_chirho => {
                let (first_chirho, rest_chirho) = text_chirho.split_at(break_chirho + 1);
                format!(
                    "{first_chirho}{}{rest_chirho}",
                    line_pragma_chirho(
                        position_chirho.line_chirho + 1,
                        &position_chirho.name_chirho
                    )
                )
            }
            _ => text_chirho.clone(),
        };
        if text_chirho.contains('\n') {
            in_step_chirho = true;
        }
        pieces_chirho.push(piece_chirho);
    }
    pieces_chirho
}

/// The output as bytes, one per character, with the places of its placeholders.
struct OutputChirho {
    bytes_chirho: Vec<u8>,
    placeholders_chirho: Vec<PlaceholderChirho>,
    limit_chirho: u64,
}

impl OutputChirho {
    fn push_chirho(&mut self, text_chirho: &str) -> Result<(), HscErrorChirho> {
        for character_chirho in text_chirho.chars() {
            let byte_chirho = u8::try_from(character_chirho).map_err(|_| HscErrorChirho {
                kind_chirho: HscErrorKindChirho::InternalChirho,
                file_chirho: String::new(),
                line_chirho: 0,
                message_chirho: format!("{character_chirho:?} is no byte of the file"),
            })?;
            self.bytes_chirho.push(byte_chirho);
        }
        if self.bytes_chirho.len() as u64 > self.limit_chirho {
            return Err(HscErrorChirho {
                kind_chirho: HscErrorKindChirho::LimitChirho,
                file_chirho: String::new(),
                line_chirho: 0,
                message_chirho: format!("the output is longer than {} bytes", self.limit_chirho),
            });
        }
        Ok(())
    }

    fn placeholder_chirho(
        &mut self,
        kind_chirho: PlaceholderKindChirho,
        line_chirho: i64,
    ) -> Result<(), HscErrorChirho> {
        let start_chirho = self.bytes_chirho.len();
        self.push_chirho(kind_chirho.text_chirho())?;
        self.placeholders_chirho.push(PlaceholderChirho {
            kind_chirho,
            range_chirho: start_chirho..self.bytes_chirho.len(),
            line_chirho,
        });
        Ok(())
    }
}

/// Checks a value's argument as the C preprocessor reads the macro call
/// `hsc_KEY (argument);` that hsc2hs writes for it.
fn check_value_chirho(
    token_chirho: &TokenChirho,
    kind_chirho: PlaceholderKindChirho,
    argument_chirho: &str,
) -> Result<(), HscErrorChirho> {
    let code_chirho = without_comments_chirho(argument_chirho);
    if !parentheses_balance_chirho(&code_chirho) {
        return Err(error_at_chirho(
            token_chirho,
            HscErrorKindChirho::SourceChirho,
            "the parentheses of the argument do not pair up",
        ));
    }
    let arguments_chirho = macro_arguments_chirho(&code_chirho);
    let two_chirho = matches!(
        kind_chirho,
        PlaceholderKindChirho::OffsetChirho
            | PlaceholderKindChirho::PeekChirho
            | PlaceholderKindChirho::PokeChirho
            | PlaceholderKindChirho::PtrChirho
    );
    let fits_chirho = if two_chirho {
        arguments_chirho.len() == 2
            && arguments_chirho
                .iter()
                .all(|argument_chirho| !is_blank_chirho(argument_chirho))
    } else {
        !is_blank_chirho(&code_chirho)
    };
    if fits_chirho {
        return Ok(());
    }
    let message_chirho = if two_chirho {
        format!("#{} takes a type and a field", kind_chirho.key_chirho())
    } else {
        format!("#{} needs an argument", kind_chirho.key_chirho())
    };
    Err(error_at_chirho(
        token_chirho,
        HscErrorKindChirho::SourceChirho,
        &message_chirho,
    ))
}

/// What is wrong with a part of `#enum` that goes into a C string literal as it is:
/// hsc2hs does not escape it.
fn literal_part_fault_chirho(part_chirho: &str) -> Option<(HscErrorKindChirho, &'static str)> {
    if part_chirho.contains(['"', '\\']) {
        return Some((
            HscErrorKindChirho::UnsupportedChirho,
            "an #enum name with a quote or a backslash is not read yet",
        ));
    }
    part_chirho.contains('\n').then_some((
        HscErrorKindChirho::SourceChirho,
        "an #enum name goes into a C string literal, which cannot hold a line break",
    ))
}

/// What is wrong with a part of `#enum` that becomes a macro argument of `hsc_enum`.
fn macro_part_fault_chirho(part_chirho: &str) -> Option<(HscErrorKindChirho, &'static str)> {
    (!parentheses_balance_chirho(&without_comments_chirho(part_chirho))).then_some((
        HscErrorKindChirho::SourceChirho,
        "the parentheses of an #enum part do not pair up",
    ))
}

/// The number of line breaks in a text, as a count of lines.
fn line_breaks_chirho(text_chirho: &str) -> i64 {
    i64::try_from(text_chirho.matches('\n').count()).unwrap_or(i64::MAX)
}

/// One entry of `#enum`: the Haskell name if it is given, and the C value.
struct EntryChirho<'a> {
    haskell_name_chirho: Option<&'a str>,
    value_chirho: &'a str,
}

/// `parseEnum` of `C.hs`: the type, the constructor, and the entries, each cut at every
/// comma. `None` when there is no comma at all, and then hsc2hs prints nothing.
fn enum_parts_chirho(argument_chirho: &str) -> Option<(&str, &str, Vec<EntryChirho<'_>>)> {
    let (type_chirho, after_type_chirho) = argument_chirho.split_once(',')?;
    let (constructor_chirho, entries_chirho) = after_type_chirho.split_once(',').map_or(
        (after_type_chirho, None),
        |(constructor_chirho, rest_chirho)| (constructor_chirho, Some(rest_chirho)),
    );
    let entries_chirho = entries_chirho
        .into_iter()
        .flat_map(|rest_chirho| rest_chirho.split(','))
        .map(|entry_chirho| {
            let entry_chirho = entry_chirho.trim_start_matches(is_space_chirho);
            match entry_chirho.split_once('=') {
                None => EntryChirho {
                    haskell_name_chirho: None,
                    value_chirho: entry_chirho,
                },
                Some((haskell_name_chirho, value_chirho)) => EntryChirho {
                    haskell_name_chirho: Some(haskell_name_chirho),
                    value_chirho,
                },
            }
        })
        .collect();
    Some((type_chirho, constructor_chirho, entries_chirho))
}

/// What `#enum` prints: per entry, a signature and a binding of the constructor applied
/// to the value (`outEnum` of `C.hs`, `hsc_enum` of the template). The C program has one
/// `hsc_enum` per entry after a `#line` of the special's line, and the C compiler names
/// the line an entry's invocation starts on, which the line breaks of the entries before
/// it move down. Without an entry there is no invocation, and nothing to reject.
fn write_enum_chirho(
    output_chirho: &mut OutputChirho,
    token_chirho: &TokenChirho,
    argument_chirho: &str,
    line_chirho: i64,
) -> Result<(), HscErrorChirho> {
    let Some((type_chirho, constructor_chirho, entries_chirho)) =
        enum_parts_chirho(argument_chirho)
    else {
        return Ok(());
    };
    let type_text_chirho = stringized_chirho(type_chirho);
    let constructor_text_chirho = stringized_chirho(constructor_chirho);
    let mut entry_line_chirho = line_chirho;
    for (index_chirho, entry_chirho) in entries_chirho.into_iter().enumerate() {
        let mut faults_chirho = Vec::new();
        if index_chirho == 0 {
            for part_chirho in [type_chirho, constructor_chirho] {
                if part_chirho.contains(['"', '\'', '\\']) {
                    faults_chirho.push(Some((
                        HscErrorKindChirho::UnsupportedChirho,
                        "an #enum type or constructor with a literal in it is not read yet",
                    )));
                }
                faults_chirho.push(macro_part_fault_chirho(part_chirho));
            }
        }
        if is_blank_chirho(&without_comments_chirho(entry_chirho.value_chirho)) {
            faults_chirho.push(Some((
                HscErrorKindChirho::SourceChirho,
                "an #enum entry has no value",
            )));
        }
        faults_chirho.push(macro_part_fault_chirho(entry_chirho.value_chirho));
        faults_chirho.push(literal_part_fault_chirho(
            entry_chirho
                .haskell_name_chirho
                .unwrap_or(entry_chirho.value_chirho),
        ));
        if let Some((kind_chirho, message_chirho)) = faults_chirho.into_iter().flatten().next() {
            return Err(HscErrorChirho {
                line_chirho: entry_line_chirho,
                ..error_at_chirho(token_chirho, kind_chirho, message_chirho)
            });
        }
        let name_chirho = match entry_chirho.haskell_name_chirho {
            Some(haskell_name_chirho) => haskell_name_chirho.to_owned(),
            None => haskellized_chirho(entry_chirho.value_chirho),
        };
        output_chirho.push_chirho(&format!("{name_chirho} :: {type_text_chirho}\n"))?;
        output_chirho.push_chirho(&format!("{name_chirho} = {constructor_text_chirho} "))?;
        output_chirho.placeholder_chirho(PlaceholderKindChirho::EnumChirho, line_chirho)?;
        output_chirho.push_chirho("\n")?;
        // The entry's invocation: its type, constructor and value, and the line break
        // after it. A name it writes into a string has none, or it was refused above.
        entry_line_chirho = entry_line_chirho
            .saturating_add(line_breaks_chirho(type_chirho))
            .saturating_add(line_breaks_chirho(constructor_chirho))
            .saturating_add(line_breaks_chirho(entry_chirho.value_chirho))
            .saturating_add(1);
    }
    Ok(())
}

/// The whole typing-mode output for the chosen tokens: the `OPTIONS_GHC` lines of the
/// chosen `#define`s, the first `LINE` pragma, then each chosen token's piece.
// workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho (writing the Haskell)
pub(super) fn output_chirho(
    file_name_chirho: &str,
    tokens_chirho: &[TokenChirho],
    forms_chirho: &[FormChirho],
    selection_chirho: &SelectionChirho,
    limit_chirho: u64,
) -> Result<(Vec<u8>, Vec<PlaceholderChirho>), HscErrorChirho> {
    let pieces_chirho = text_pieces_chirho(tokens_chirho, forms_chirho);
    let mut output_chirho = OutputChirho {
        bytes_chirho: Vec::new(),
        placeholders_chirho: Vec::new(),
        limit_chirho,
    };
    for &index_chirho in &selection_chirho.options_chirho {
        if let TokenChirho::SpecialChirho {
            argument_chirho, ..
        } = &tokens_chirho[index_chirho]
        {
            output_chirho.push_chirho(&format!(
                "{{-# OPTIONS_GHC -optc-D{} #-}}\n",
                opt_d_chirho(argument_chirho)
            ))?;
        }
    }
    output_chirho.push_chirho(&line_pragma_chirho(1, file_name_chirho))?;
    for &index_chirho in &selection_chirho.printed_chirho {
        let token_chirho = &tokens_chirho[index_chirho];
        match (token_chirho, &forms_chirho[index_chirho]) {
            (TokenChirho::TextChirho { .. }, _) => {
                output_chirho.push_chirho(&pieces_chirho[index_chirho])?;
            }
            (
                TokenChirho::SpecialChirho {
                    position_chirho,
                    argument_chirho,
                    ..
                },
                FormChirho::ValueChirho(kind_chirho),
            ) => {
                check_value_chirho(token_chirho, *kind_chirho, argument_chirho)?;
                output_chirho.placeholder_chirho(*kind_chirho, position_chirho.line_chirho)?;
            }
            (
                TokenChirho::SpecialChirho {
                    position_chirho,
                    argument_chirho,
                    ..
                },
                FormChirho::EnumChirho,
            ) => write_enum_chirho(
                &mut output_chirho,
                token_chirho,
                argument_chirho,
                position_chirho.line_chirho,
            )?,
            (TokenChirho::SpecialChirho { .. }, FormChirho::TypeChirho) => {
                return Err(error_at_chirho(
                    token_chirho,
                    HscErrorKindChirho::UnsupportedChirho,
                    "#type is not read in typing mode yet",
                ));
            }
            (TokenChirho::SpecialChirho { .. }, _) => {
                return Err(error_at_chirho(
                    token_chirho,
                    HscErrorKindChirho::InternalChirho,
                    "a directive was chosen to be printed",
                ));
            }
        }
    }
    Ok((
        output_chirho.bytes_chirho,
        output_chirho.placeholders_chirho,
    ))
}
