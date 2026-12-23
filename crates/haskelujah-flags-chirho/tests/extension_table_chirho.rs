// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The extension tables against what GHC 9.14.1 printed for its own.

use haskelujah_flags::extension_chirho::{
    ExtensionChirho, ExtensionSetChirho, LanguageChirho, OnOffChirho,
};

const GHC_TABLE_CHIRHO: &str = include_str!("../reference-chirho/extensions-9.14.1-chirho.txt");

fn ghc_name_chirho(extension_chirho: ExtensionChirho) -> String {
    format!("{extension_chirho:?}")
        .trim_end_matches("Chirho")
        .to_owned()
}

fn rows_chirho(kind_chirho: &str) -> Vec<Vec<String>> {
    GHC_TABLE_CHIRHO
        .lines()
        .map(|line_chirho| line_chirho.split(' ').map(str::to_owned).collect())
        .filter(|words_chirho: &Vec<String>| words_chirho[0] == kind_chirho)
        .map(|mut words_chirho| words_chirho.split_off(1))
        .collect()
}

#[test]
fn names_order_and_implications_are_ghcs_chirho() {
    let ours_chirho: Vec<Vec<String>> = ExtensionChirho::ALL_CHIRHO
        .iter()
        .map(|extension_chirho| {
            std::iter::once(ghc_name_chirho(*extension_chirho))
                .chain(
                    extension_chirho
                        .names_chirho()
                        .iter()
                        .map(|name_chirho| (*name_chirho).to_owned()),
                )
                .collect()
        })
        .collect();
    assert_eq!(ours_chirho, rows_chirho("extension"));

    let implied_chirho: Vec<Vec<String>> = ExtensionChirho::ALL_CHIRHO
        .iter()
        .filter(|extension_chirho| !extension_chirho.implies_chirho().is_empty())
        .map(|extension_chirho| {
            std::iter::once(ghc_name_chirho(*extension_chirho))
                .chain(
                    extension_chirho.implies_chirho().iter().map(
                        |switch_chirho| match switch_chirho {
                            OnOffChirho::OnChirho(on_chirho) => {
                                format!("+{}", ghc_name_chirho(*on_chirho))
                            }
                            OnOffChirho::OffChirho(off_chirho) => {
                                format!("-{}", ghc_name_chirho(*off_chirho))
                            }
                        },
                    ),
                )
                .collect()
        })
        .collect();
    assert_eq!(implied_chirho, rows_chirho("implies"));
}

#[test]
fn editions_are_ghcs_chirho() {
    let ours_chirho: Vec<Vec<String>> = LanguageChirho::ALL_CHIRHO
        .iter()
        .map(|language_chirho| {
            std::iter::once(language_chirho.name_chirho().to_owned())
                .chain(
                    language_chirho
                        .extensions_chirho()
                        .iter()
                        .map(|extension_chirho| ghc_name_chirho(*extension_chirho)),
                )
                .collect()
        })
        .collect();
    assert_eq!(ours_chirho, rows_chirho("language"));
}

#[test]
fn words_apply_to_the_last_edition_in_order_chirho() {
    use ExtensionChirho::*;
    let on_chirho = |words_chirho: &[&str], extension_chirho| {
        ExtensionSetChirho::from_words_chirho(words_chirho.iter().copied())
            .contains_chirho(extension_chirho)
    };
    assert!(on_chirho(&[], ScopedTypeVariablesChirho));
    assert!(!on_chirho(&["Haskell2010"], ScopedTypeVariablesChirho));
    // The edition is the base of every switch, also of one written before it.
    assert!(on_chirho(&["GADTs", "Haskell2010"], MonoLocalBindsChirho));
    assert!(!on_chirho(&["GADTs", "NoGADTs"], GADTsChirho));
    // What an extension brought along stays when the extension goes.
    assert!(on_chirho(&["GADTs", "NoGADTs"], MonoLocalBindsChirho));
    assert!(!on_chirho(&["RebindableSyntax"], ImplicitPreludeChirho));
    assert!(on_chirho(&["Rank2Types", "Safe"], RankNTypesChirho));
    // `TypeInType` reaches what it implies through two steps.
    assert!(on_chirho(
        &["Haskell98", "TypeFamilyDependencies"],
        KindSignaturesChirho
    ));
}
