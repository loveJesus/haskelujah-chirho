// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The sources of the three packages, each made ready for the parser as GHC makes it ready.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use haskelujah_bootlib_chirho::{BootLibraryChirho, BootPackageChirho, BootProfileChirho};
use haskelujah_hir_chirho::UnitIdentityChirho;

use super::LadderErrorChirho;
use crate::next_chirho::generated_chirho;

/// GHC's language editions. A later one replaces an earlier one; every other flag stays.
const EDITIONS_CHIRHO: [&str; 4] = ["Haskell98", "Haskell2010", "GHC2021", "GHC2024"];

pub(super) struct SourceChirho {
    pub package_chirho: &'static str,
    /// The module, with `[boot]` behind it for its `.hs-boot` source.
    pub module_chirho: String,
    pub origin_chirho: OriginChirho,
}

pub(super) enum OriginChirho {
    /// A source file: its text made ready, or else why the parser cannot be given it yet.
    FileChirho(Result<ReadyTextChirho, String>),
    /// `GHC.Internal.Prim`, whose declarations have no source.
    PrimitivesChirho,
}

/// Haskell text as the parser is given it, with the language of its package and header.
pub(super) struct ReadyTextChirho {
    pub text_chirho: String,
    pub language_chirho: Vec<String>,
    /// The text is what hsc2hs wrote for a `.hsc` source in typing mode.
    pub hsc_typing_chirho: bool,
}

/// The language as name resolution reads it: the last edition named, then every other flag in
/// the order given.
fn language_chirho(words_chirho: &[String]) -> Vec<String> {
    let edition_chirho = words_chirho
        .iter()
        .rfind(|word_chirho| EDITIONS_CHIRHO.contains(&word_chirho.as_str()));
    edition_chirho
        .into_iter()
        .chain(
            words_chirho
                .iter()
                .filter(|word_chirho| !EDITIONS_CHIRHO.contains(&word_chirho.as_str())),
        )
        .cloned()
        .collect()
}

/// Every source of the three packages for the target, in the order their cabal files list the
/// modules, a module's `.hs-boot` source directly behind it.
// workflow: next-pipeline-chirho/library-ladder-chirho (the sources)
pub(super) fn sources_chirho(
    target_chirho: &BootProfileChirho,
) -> Result<Vec<SourceChirho>, LadderErrorChirho> {
    let mut sources_chirho = Vec::new();
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let name_chirho = package_chirho.name_chirho();
        let library_chirho =
            BootLibraryChirho::plan_chirho(package_chirho, target_chirho, target_chirho.platform_chirho)
                .map_err(|error_chirho| LadderErrorChirho(format!("{name_chirho}: {error_chirho}")))?;
        let session_chirho = library_chirho
            .session_chirho(&[])
            .map_err(|error_chirho| LadderErrorChirho(format!("{name_chirho}: {error_chirho}")))?;
        let ready_chirho = |path_chirho: &str, text_chirho: &str| {
            OriginChirho::FileChirho(
                library_chirho
                    .ready_chirho(path_chirho, text_chirho, &session_chirho)
                    .map(|ready_chirho| ReadyTextChirho {
                        language_chirho: language_chirho(
                            &ready_chirho.session_chirho.extension_words_chirho,
                        ),
                        hsc_typing_chirho: ready_chirho.hsc_chirho.is_some(),
                        text_chirho: ready_chirho.text_chirho.into_owned(),
                    })
                    .map_err(|error_chirho| error_chirho.to_string()),
            )
        };
        for module_chirho in library_chirho.modules_chirho() {
            let origin_chirho = match library_chirho.module_source_chirho(module_chirho) {
                Some(source_chirho) => {
                    ready_chirho(&source_chirho.path_chirho, source_chirho.text_chirho)
                }
                // The build writes the module. Two of them are generated here.
                None if module_chirho == generated_chirho::PRIM_MODULE_CHIRHO => {
                    OriginChirho::PrimitivesChirho
                }
                None => match generated_chirho::wrapper_source_chirho(
                    &UnitIdentityChirho::CompilerChirho,
                    module_chirho,
                ) {
                    Some(text_chirho) => {
                        ready_chirho(&format!("{}.hs", module_chirho.replace('.', "/")), text_chirho)
                    }
                    None => OriginChirho::FileChirho(Err(
                        "the package's build writes this module and nothing here does yet".into(),
                    )),
                },
            };
            sources_chirho.push(SourceChirho {
                package_chirho: name_chirho,
                module_chirho: module_chirho.to_owned(),
                origin_chirho,
            });
            if let Some(boot_chirho) = library_chirho.boot_source_chirho(module_chirho) {
                sources_chirho.push(SourceChirho {
                    package_chirho: name_chirho,
                    module_chirho: format!("{module_chirho}[boot]"),
                    origin_chirho: ready_chirho(&boot_chirho.path_chirho, boot_chirho.text_chirho),
                });
            }
        }
    }
    Ok(sources_chirho)
}

#[cfg(test)]
mod tests_chirho {
    use super::language_chirho;

    #[test]
    fn the_last_edition_leads_and_flags_keep_their_order_chirho() {
        let words_chirho = |words_chirho: &[&str]| -> Vec<String> {
            words_chirho.iter().map(|word_chirho| (*word_chirho).to_owned()).collect()
        };
        assert_eq!(
            language_chirho(&words_chirho(&[
                "Haskell2010",
                "NoImplicitPrelude",
                "GHC2021",
                "MagicHash"
            ])),
            words_chirho(&["GHC2021", "NoImplicitPrelude", "MagicHash"])
        );
        assert_eq!(
            language_chirho(&words_chirho(&["MagicHash"])),
            words_chirho(&["MagicHash"])
        );
    }
}
