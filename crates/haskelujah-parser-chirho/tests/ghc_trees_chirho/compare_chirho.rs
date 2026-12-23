// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Our parser's answer for a source beside GHC's.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (comparing with GHC)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use haskelujah_flags_chirho::extension_chirho::{ExtensionChirho, ExtensionSetChirho};
use haskelujah_parser::ghc_chirho::message_chirho::PsMessageChirho;
use haskelujah_parser::ghc_chirho::parser_chirho::{LModuleChirho, parse_module_chirho};
use haskelujah_parser::ghc_chirho::state_chirho::ParserOptionsChirho;
use haskelujah_span_chirho::FileIdChirho;

use super::shape_chirho::{characters_before_chirho, shape_chirho};

const THREADS_CHIRHO: usize = 6;
/// Some of GHC's own tests nest thousands of levels deep.
pub const STACK_CHIRHO: usize = 1 << 30;

/// GHC's extensions by the names of their constructors: `+A` and `A` are on, `-A` is off.
pub fn set_extensions_chirho<'a>(
    set_chirho: &mut ExtensionSetChirho,
    words_chirho: impl IntoIterator<Item = &'a str>,
) {
    for word_chirho in words_chirho {
        let (on_chirho, name_chirho) = match word_chirho.strip_prefix('-') {
            Some(name_chirho) => (false, name_chirho),
            None => (true, word_chirho.strip_prefix('+').unwrap_or(word_chirho)),
        };
        // The one extension whose constructor is not the word for it.
        let name_chirho = if name_chirho == "Cpp" {
            "CPP"
        } else {
            name_chirho
        };
        let Some((extension_chirho, true)) = ExtensionChirho::from_word_chirho(name_chirho) else {
            panic!("{name_chirho} is no extension");
        };
        if on_chirho {
            set_chirho.insert_chirho(extension_chirho);
        } else {
            set_chirho.remove_chirho(extension_chirho);
        }
    }
}

pub fn parsed_chirho(
    source_chirho: &str,
    extensions_chirho: ExtensionSetChirho,
) -> Result<LModuleChirho, Vec<PsMessageChirho>> {
    parse_module_chirho(
        source_chirho,
        FileIdChirho::SYNTHETIC_CHIRHO,
        ParserOptionsChirho {
            extensions_chirho,
            safe_imports_chirho: false,
        },
    )
}

/// The codes of the errors, and where each is, in characters.
pub fn refusal_chirho(errors_chirho: &[PsMessageChirho], source_chirho: &str) -> String {
    let characters_chirho = characters_before_chirho(source_chirho);
    let words_chirho: Vec<String> = errors_chirho
        .iter()
        .map(|error_chirho| {
            format!(
                "{}@{}-{}",
                error_chirho.error_chirho.code_chirho(),
                characters_chirho[error_chirho.span_chirho.start_chirho().as_usize_chirho()],
                characters_chirho[error_chirho.span_chirho.end_chirho().as_usize_chirho()]
            )
        })
        .collect();
    words_chirho.join(" ")
}

/// FNV-1a.
fn digest_chirho(text_chirho: &str) -> String {
    let hash_chirho =
        text_chirho
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash_chirho, byte_chirho| {
                (hash_chirho ^ u64::from(byte_chirho)).wrapping_mul(0x0100_0000_01b3)
            });
    format!("{hash_chirho:x}")
}

/// How an answer of ours stands to GHC's.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AgreementChirho {
    SameTreeChirho,
    SameTreeOtherPlacesChirho,
    AnotherTreeChirho,
    SameRefusalChirho,
    SameRefusalOtherPlacesChirho,
    AnotherRefusalChirho,
    OnlyWeAcceptChirho,
    OnlyWeRefuseChirho,
    PanickedChirho,
    SkippedChirho,
}

impl AgreementChirho {
    pub fn is_full_chirho(self) -> bool {
        matches!(
            self,
            Self::SameTreeChirho | Self::SameRefusalChirho | Self::SkippedChirho
        )
    }
}

/// Whether we answer as GHC does, and what else there is to say. GHC's answer is as
/// `ParsedTreesChirho.hs` writes it.
pub fn compared_chirho(
    source_chirho: &str,
    extensions_chirho: ExtensionSetChirho,
    ghc_chirho: &str,
) -> (AgreementChirho, String) {
    use AgreementChirho as A;
    let (kind_chirho, rest_chirho) = ghc_chirho.split_once(' ').unwrap_or((ghc_chirho, ""));
    if kind_chirho == "skipped" {
        return (A::SkippedChirho, String::new());
    }
    let ours_chirho = std::panic::catch_unwind(|| {
        parsed_chirho(source_chirho, extensions_chirho)
            .map(|tree_chirho| {
                [None, Some(source_chirho)]
                    .map(|places_chirho| digest_chirho(&shape_chirho(&tree_chirho, places_chirho)))
            })
            .map_err(|errors_chirho| refusal_chirho(&errors_chirho, source_chirho))
    });
    match (ours_chirho, kind_chirho) {
        (Err(_), _) => (A::PanickedChirho, String::new()),
        (Ok(Ok([ours_chirho, our_places_chirho])), "ok") => {
            let (tree_chirho, places_chirho) = rest_chirho.split_once(' ').expect("two digests");
            let agreement_chirho = if ours_chirho != tree_chirho {
                A::AnotherTreeChirho
            } else if our_places_chirho != places_chirho {
                A::SameTreeOtherPlacesChirho
            } else {
                A::SameTreeChirho
            };
            (agreement_chirho, String::new())
        }
        (Ok(Ok(_)), _) => (A::OnlyWeAcceptChirho, rest_chirho.to_owned()),
        (Ok(Err(ours_chirho)), "refused") => {
            let same_chirho = |end_chirho| {
                sorted_chirho(&ours_chirho, end_chirho) == sorted_chirho(rest_chirho, end_chirho)
            };
            let agreement_chirho = if same_chirho(' ') {
                A::SameRefusalChirho
            } else if same_chirho('@') {
                A::SameRefusalOtherPlacesChirho
            } else {
                A::AnotherRefusalChirho
            };
            (
                agreement_chirho,
                format!("ours {ours_chirho} | GHC's {rest_chirho}"),
            )
        }
        (Ok(Err(ours_chirho)), _) => (A::OnlyWeRefuseChirho, ours_chirho),
    }
}

/// The errors in one order, each up to a character.
fn sorted_chirho(errors_chirho: &str, end_chirho: char) -> Vec<&str> {
    let mut words_chirho: Vec<&str> = errors_chirho
        .split(' ')
        .map(|word_chirho| word_chirho.split(end_chirho).next().unwrap_or(""))
        .collect();
    words_chirho.sort_unstable();
    words_chirho
}

/// Does the same with each item, several at a time, and gives the results in order.
pub fn for_each_chirho<T: Sync, R: Send>(
    items_chirho: &[T],
    act_chirho: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next_chirho = AtomicUsize::new(0);
    let results_chirho = Mutex::new(Vec::with_capacity(items_chirho.len()));
    std::thread::scope(|scope_chirho| {
        for _ in 0..THREADS_CHIRHO {
            std::thread::Builder::new()
                .stack_size(STACK_CHIRHO)
                .spawn_scoped(scope_chirho, || {
                    loop {
                        let index_chirho = next_chirho.fetch_add(1, Ordering::Relaxed);
                        let Some(item_chirho) = items_chirho.get(index_chirho) else {
                            break;
                        };
                        let result_chirho = act_chirho(item_chirho);
                        results_chirho
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push((index_chirho, result_chirho));
                    }
                })
                .expect("a thread starts");
        }
    });
    let mut results_chirho = results_chirho
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    results_chirho.sort_unstable_by_key(|(index_chirho, _)| *index_chirho);
    results_chirho
        .into_iter()
        .map(|(_, result_chirho)| result_chirho)
        .collect()
}
