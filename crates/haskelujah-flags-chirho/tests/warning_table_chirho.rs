// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The warning flags against what GHC 9.14.1 printed for its own.

use haskelujah_flags::warning_chirho::{WarningFlagChirho, WarningFlagsChirho};

const GHC_TABLE_CHIRHO: &str = include_str!("../reference-chirho/warnings-9.14.1-chirho.txt");

/// The flags that are on after these words.
fn on_chirho(words_chirho: &[&str]) -> WarningFlagsChirho {
    let mut flags_chirho = WarningFlagsChirho::default();
    for word_chirho in words_chirho {
        assert_eq!(flags_chirho.apply_word_chirho(word_chirho), Some(()));
    }
    flags_chirho
}

#[test]
fn names_order_and_sets_are_ghcs_chirho() {
    let sets_chirho = [
        ("default", on_chirho(&[])),
        ("extra", on_chirho(&["-W"])),
        ("all", on_chirho(&["-Wall"])),
        ("compat", on_chirho(&["-w", "-Wcompat"])),
    ];
    let ours_chirho: Vec<String> = WarningFlagChirho::ALL_CHIRHO
        .iter()
        .map(|flag_chirho| {
            let of_chirho: Vec<&str> = sets_chirho
                .iter()
                .filter(|(_, set_chirho)| set_chirho.contains_chirho(*flag_chirho))
                .map(|(name_chirho, _)| *name_chirho)
                .collect();
            format!(
                "{} {} {}",
                format!("{flag_chirho:?}").trim_end_matches("Chirho"),
                flag_chirho.names_chirho().join(","),
                of_chirho.join(",")
            )
        })
        .collect();
    assert_eq!(ours_chirho, GHC_TABLE_CHIRHO.lines().collect::<Vec<_>>());
}

#[test]
fn words_switch_flags_and_categories_chirho() {
    let unused_chirho = WarningFlagChirho::UnusedMatchesChirho;
    assert!(!on_chirho(&[]).contains_chirho(unused_chirho));
    assert!(on_chirho(&["-Wall"]).contains_chirho(unused_chirho));
    assert!(!on_chirho(&["-Wall", "-Wno-unused-matches"]).contains_chirho(unused_chirho));
    assert!(on_chirho(&["-fwarn-unused-matches"]).contains_chirho(unused_chirho));
    assert!(!on_chirho(&["-Wall", "-w"]).contains_chirho(unused_chirho));

    assert!(on_chirho(&[]).category_chirho("x-partial"));
    let without_chirho = on_chirho(&["-Wno-x-partial"]);
    assert!(!without_chirho.category_chirho("x-partial"));
    assert!(without_chirho.category_chirho("deprecations"));
    assert!(!on_chirho(&["-Wno-deprecations"]).category_chirho("deprecations"));
    assert!(!on_chirho(&["-w"]).category_chirho("x-partial"));
    assert!(on_chirho(&["-w", "-Wx-partial"]).category_chirho("x-partial"));

    assert_eq!(
        WarningFlagsChirho::default().apply_word_chirho("-Wno-such-warning"),
        None
    );
}
