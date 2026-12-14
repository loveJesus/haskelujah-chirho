// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which pieces hsc2hs's C program prints, found by running the program's preprocessor
//! directives with every C statement replaced by a marker line.
//!
//! hsc2hs writes the specials three times (`outputDirect` in `DirectCodegen.hs`). At file
//! scope come the includes, definitions and conditionals in file order, so a condition
//! there sees the definitions above it. In `main` come the conditionals again, first
//! around the `OPTIONS_GHC` line of each `#define`, then around every token; those see
//! every definition of the file, since `main` defines nothing. The run below has the same
//! three parts, and the markers that come out of it are the pieces printed. An `#error`
//! met on the way, or a header that is not there, ends the run as it ends hsc2hs.
//! workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho

use std::cell::RefCell;

use haskelujah_cpp_chirho::{
    ConfigChirho, CppErrorChirho, CppErrorKindChirho, MacroOptionChirho, SearchPathChirho,
    preprocess_chirho,
};

use super::premise_chirho::ResolverChirho;
use super::token_chirho::{PositionChirho, TokenChirho};
use super::write_chirho::good_for_opt_d_chirho;
use super::{FormChirho, HscErrorChirho, HscErrorKindChirho, HscSetupChirho, MacroWordChirho};

/// The name the C program is run under.
const PROGRAM_NAME_CHIRHO: &str = "hsc2hs-program-chirho.c";

/// The marker part of the `OPTIONS_GHC` lines.
const OPTIONS_PART_CHIRHO: usize = 1;
/// The marker part of the tokens.
const BODY_PART_CHIRHO: usize = 2;

/// The pieces hsc2hs prints, by token index, each list in file order.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct SelectionChirho {
    /// The `#define`s whose `OPTIONS_GHC` line is printed.
    pub(super) options_chirho: Vec<usize>,
    /// The text tokens, values and enums printed.
    pub(super) printed_chirho: Vec<usize>,
}

/// The name a `#line` of the program gives the `k`th file name, in place of the name.
/// hsc2hs writes the last part of the file's name there (`outCLine` of `C.hs`), and it
/// only names the file in the C compiler's messages: an error under this name is put
/// back under the file's. So no name, whatever it holds, has to be escaped for the run.
fn line_name_chirho(index_chirho: usize) -> String {
    format!("hsc2hs-name-{index_chirho}-chirho")
}

/// The program as it is written, with the file names its `#line`s stand for.
struct ProgramChirho {
    text_chirho: String,
    names_chirho: Vec<String>,
}

impl ProgramChirho {
    /// The `#line` hsc2hs puts before what it writes for a special: its line, and the
    /// last part of the file's name.
    fn line_chirho(&mut self, position_chirho: &PositionChirho) {
        let base_chirho = position_chirho
            .name_chirho
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let index_chirho = self
            .names_chirho
            .iter()
            .position(|name_chirho| name_chirho == base_chirho)
            .unwrap_or_else(|| {
                self.names_chirho.push(base_chirho.to_owned());
                self.names_chirho.len() - 1
            });
        self.text_chirho.push_str(&format!(
            "#line {} \"{}\"\n",
            position_chirho.line_chirho,
            line_name_chirho(index_chirho)
        ));
    }

    /// A directive of the file, after its `#line`.
    fn directive_chirho(&mut self, token_chirho: &TokenChirho, form_chirho: &FormChirho) {
        if let (
            TokenChirho::SpecialChirho {
                position_chirho,
                key_chirho,
                ..
            },
            FormChirho::FileScopeChirho { code_chirho }
            | FormChirho::ConditionalChirho { code_chirho },
        ) = (token_chirho, form_chirho)
        {
            self.line_chirho(position_chirho);
            self.text_chirho
                .push_str(&format!("#{key_chirho} {code_chirho}\n"));
        }
    }

    fn marker_chirho(&mut self, part_chirho: usize, index_chirho: usize) {
        self.text_chirho
            .push_str(&format!("@@{part_chirho}.{index_chirho}@@\n"));
    }
}

/// The program: the three parts, with a marker wherever hsc2hs prints something.
fn program_chirho(tokens_chirho: &[TokenChirho], forms_chirho: &[FormChirho]) -> ProgramChirho {
    let mut program_chirho = ProgramChirho {
        text_chirho: String::new(),
        names_chirho: Vec::new(),
    };
    for (token_chirho, form_chirho) in tokens_chirho.iter().zip(forms_chirho) {
        program_chirho.directive_chirho(token_chirho, form_chirho);
    }
    for (index_chirho, (token_chirho, form_chirho)) in
        tokens_chirho.iter().zip(forms_chirho).enumerate()
    {
        match (token_chirho, form_chirho) {
            (
                TokenChirho::SpecialChirho {
                    key_chirho,
                    argument_chirho,
                    ..
                },
                FormChirho::FileScopeChirho { .. },
            ) if key_chirho == "define" && good_for_opt_d_chirho(argument_chirho) => {
                program_chirho.marker_chirho(OPTIONS_PART_CHIRHO, index_chirho);
            }
            (_, FormChirho::ConditionalChirho { .. }) => {
                program_chirho.directive_chirho(token_chirho, form_chirho);
            }
            _ => {}
        }
    }
    for (index_chirho, (token_chirho, form_chirho)) in
        tokens_chirho.iter().zip(forms_chirho).enumerate()
    {
        match (token_chirho, form_chirho) {
            (TokenChirho::TextChirho { .. }, _) => {
                program_chirho.marker_chirho(BODY_PART_CHIRHO, index_chirho);
            }
            (_, FormChirho::ConditionalChirho { .. }) => {
                program_chirho.directive_chirho(token_chirho, form_chirho);
            }
            (
                TokenChirho::SpecialChirho {
                    position_chirho, ..
                },
                FormChirho::ValueChirho(_) | FormChirho::EnumChirho | FormChirho::TypeChirho,
            ) => {
                program_chirho.line_chirho(position_chirho);
                program_chirho.marker_chirho(BODY_PART_CHIRHO, index_chirho);
            }
            _ => {}
        }
    }
    program_chirho
}

fn internal_chirho(message_chirho: String) -> HscErrorChirho {
    HscErrorChirho {
        kind_chirho: HscErrorKindChirho::InternalChirho,
        file_chirho: PROGRAM_NAME_CHIRHO.to_owned(),
        line_chirho: 0,
        message_chirho,
    }
}

/// The markers of the run's output, checked to be what the program can print: each part
/// in order, and every index one that has a marker in its part.
fn markers_chirho(
    output_chirho: &str,
    tokens_chirho: &[TokenChirho],
    forms_chirho: &[FormChirho],
) -> Result<SelectionChirho, HscErrorChirho> {
    let mut selection_chirho = SelectionChirho {
        options_chirho: Vec::new(),
        printed_chirho: Vec::new(),
    };
    for line_chirho in output_chirho.lines() {
        let Some(inner_chirho) = line_chirho
            .trim()
            .strip_prefix("@@")
            .and_then(|rest_chirho| rest_chirho.strip_suffix("@@"))
        else {
            continue;
        };
        let parsed_chirho = inner_chirho
            .split_once('.')
            .and_then(|(part_chirho, index_chirho)| {
                Some((
                    part_chirho.parse::<usize>().ok()?,
                    index_chirho.parse::<usize>().ok()?,
                ))
            });
        let fits_chirho = |index_chirho: usize, options_chirho: bool| match (
            tokens_chirho.get(index_chirho),
            forms_chirho.get(index_chirho),
        ) {
            (Some(TokenChirho::TextChirho { .. }), _) => !options_chirho,
            (
                Some(TokenChirho::SpecialChirho { key_chirho, .. }),
                Some(FormChirho::FileScopeChirho { .. }),
            ) => options_chirho && key_chirho == "define",
            (
                _,
                Some(FormChirho::ValueChirho(_) | FormChirho::EnumChirho | FormChirho::TypeChirho),
            ) => !options_chirho,
            _ => false,
        };
        let list_chirho = match parsed_chirho {
            Some((OPTIONS_PART_CHIRHO, index_chirho))
                if fits_chirho(index_chirho, true)
                    && selection_chirho.printed_chirho.is_empty() =>
            {
                (&mut selection_chirho.options_chirho, index_chirho)
            }
            Some((BODY_PART_CHIRHO, index_chirho)) if fits_chirho(index_chirho, false) => {
                (&mut selection_chirho.printed_chirho, index_chirho)
            }
            _ => {
                return Err(internal_chirho(format!(
                    "the run printed {line_chirho:?}, which is no marker of the program here"
                )));
            }
        };
        let (list_chirho, index_chirho) = list_chirho;
        if list_chirho
            .last()
            .is_some_and(|last_chirho| *last_chirho >= index_chirho)
        {
            return Err(internal_chirho(format!(
                "the marker {line_chirho:?} came out of order"
            )));
        }
        list_chirho.push(index_chirho);
    }
    Ok(selection_chirho)
}

/// The error of the run as an error of the `.hsc` file, under the file's own name. A
/// header that is neither embedded nor known to the premises is a gap of this reader, not
/// of the file.
fn run_error_chirho(
    error_chirho: CppErrorChirho,
    unknown_chirho: Option<String>,
    names_chirho: &[String],
) -> HscErrorChirho {
    let missing_chirho =
        unknown_chirho.filter(|_| error_chirho.message_chirho.ends_with("file not found"));
    let (kind_chirho, message_chirho) = match missing_chirho {
        Some(name_chirho) => (
            HscErrorKindChirho::UnsupportedChirho,
            format!(
                "the header {name_chirho} is neither embedded nor among the headers typing mode knows"
            ),
        ),
        None => (
            match error_chirho.kind_chirho {
                CppErrorKindChirho::SourceChirho => HscErrorKindChirho::SourceChirho,
                CppErrorKindChirho::UnsupportedChirho => HscErrorKindChirho::UnsupportedChirho,
                CppErrorKindChirho::LimitChirho => HscErrorKindChirho::LimitChirho,
                CppErrorKindChirho::InternalChirho => HscErrorKindChirho::InternalChirho,
            },
            error_chirho.message_chirho,
        ),
    };
    let file_chirho = (0..names_chirho.len())
        .find(|index_chirho| error_chirho.file_chirho == line_name_chirho(*index_chirho))
        .map_or(error_chirho.file_chirho, |index_chirho| {
            names_chirho[index_chirho].clone()
        });
    HscErrorChirho {
        kind_chirho,
        file_chirho,
        line_chirho: i64::from(error_chirho.line_chirho),
        message_chirho,
    }
}

/// Runs the C program's directives and reads which pieces it prints.
// workflow: next-pipeline-chirho/sources-chirho/hsc2hs-chirho (choosing the pieces)
pub(super) fn selection_chirho(
    tokens_chirho: &[TokenChirho],
    forms_chirho: &[FormChirho],
    words_chirho: &[MacroWordChirho],
    setup_chirho: &HscSetupChirho<'_>,
) -> Result<SelectionChirho, HscErrorChirho> {
    let program_chirho = program_chirho(tokens_chirho, forms_chirho);
    // The preprocessor defines `__ASSEMBLER__` for the Haskell sources it is made for; a
    // C compiler does not.
    let mut options_chirho = vec![MacroOptionChirho::UndefineChirho("__ASSEMBLER__")];
    options_chirho.extend(words_chirho.iter().map(|word_chirho| match word_chirho {
        MacroWordChirho::DefineChirho(text_chirho) => MacroOptionChirho::DefineChirho(text_chirho),
        MacroWordChirho::UndefineChirho(name_chirho) => {
            MacroOptionChirho::UndefineChirho(name_chirho)
        }
    }));
    let resolver_chirho = ResolverChirho {
        search_chirho: SearchPathChirho {
            include_directories_chirho: setup_chirho.include_directories_chirho,
            reader_chirho: setup_chirho.reader_chirho,
        },
        program_name_chirho: PROGRAM_NAME_CHIRHO,
        premises_chirho: setup_chirho.premises_chirho,
        unknown_chirho: RefCell::new(None),
    };
    let output_chirho = preprocess_chirho(
        PROGRAM_NAME_CHIRHO,
        &program_chirho.text_chirho,
        &ConfigChirho {
            macro_options_chirho: &options_chirho,
            forced_includes_chirho: &[],
            resolver_chirho: &resolver_chirho,
            limits_chirho: setup_chirho.limits_chirho,
        },
    )
    .map_err(|error_chirho| {
        run_error_chirho(
            error_chirho,
            resolver_chirho.unknown_chirho.take(),
            &program_chirho.names_chirho,
        )
    })?;
    markers_chirho(&output_chirho, tokens_chirho, forms_chirho)
}
