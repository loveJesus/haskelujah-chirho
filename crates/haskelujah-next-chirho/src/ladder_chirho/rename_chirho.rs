// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! From `parsed` to `renamed`: name resolution as the compiler does it today.
//!
//! Name resolution takes a module whole. A source with one unread row is therefore not given
//! to it, and its other rows wait for what that row is refused. A source that is read whole
//! is resolved as a module of its unit, and a refusal is the row's it points into.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use std::collections::BTreeMap;

use haskelujah_hir_chirho::{
    LimitsChirho, LoweringPolicyChirho, UnitIdentityChirho, lower_module_with_policy_chirho,
};

use super::syntax_chirho::PlacedChirho;
use super::{LevelChirho, RowKindChirho};
use crate::next_chirho::parse_chirho::ReadSourceChirho;

/// The one package whose modules name resolution has a unit for.
const COMPILER_PACKAGE_CHIRHO: &str = "ghc-internal";

/// What keeps a row of a `.hsc` source at `typed`.
pub(super) const HSC_TYPING_MODE_CHIRHO: &str =
    "hsc2hs read its source in typing mode, where each value computed in C is a placeholder";

/// No row of a source that hsc2hs wrote in typing mode is credited beyond `typed`: the
/// constants in it are placeholders of the right type and the wrong value.
// workflow: next-pipeline-chirho/library-ladder-chirho (the typing-mode cap)
pub(super) fn cap_typing_mode_chirho(rows_chirho: &mut [PlacedChirho]) {
    for row_chirho in rows_chirho {
        let row_chirho = &mut row_chirho.row_chirho;
        if row_chirho.level_chirho >= LevelChirho::TypedChirho {
            row_chirho.level_chirho = LevelChirho::TypedChirho;
            if !row_chirho
                .refusals_chirho
                .iter()
                .any(|refusal_chirho| refusal_chirho == HSC_TYPING_MODE_CHIRHO)
            {
                row_chirho
                    .refusals_chirho
                    .push(HSC_TYPING_MODE_CHIRHO.into());
            }
        }
    }
}

/// What keeps a resolved row at `renamed`: the ladder goes no further than this yet.
const NOT_CHECKED_CHIRHO: &str = "the ladder does not run the type checker yet";

/// Takes the rows of one source from `parsed` to `renamed`, or says what each waits for.
// workflow: next-pipeline-chirho/library-ladder-chirho (name resolution)
pub(super) fn rename_chirho(
    package_chirho: &str,
    read_chirho: Option<ReadSourceChirho>,
    rows_chirho: &mut [PlacedChirho],
) {
    let mut unread_chirho: Vec<String> = Vec::new();
    for row_chirho in rows_chirho.iter() {
        for refusal_chirho in &row_chirho.row_chirho.refusals_chirho {
            if !unread_chirho.contains(refusal_chirho) {
                unread_chirho.push(refusal_chirho.clone());
            }
        }
    }
    if !unread_chirho.is_empty() {
        for row_chirho in rows_chirho.iter_mut() {
            if row_chirho.row_chirho.level_chirho == LevelChirho::ParsedChirho {
                row_chirho.row_chirho.waits_on_chirho = unread_chirho.clone();
            }
        }
        return;
    }
    let Some(read_chirho) = read_chirho else {
        return;
    };
    // The refusal is the row's it points into, and else the header's.
    let mut refuse_chirho = |byte_chirho: Option<usize>, refusal_chirho: String| {
        let owner_chirho = byte_chirho
            .and_then(|byte_chirho| {
                rows_chirho
                    .iter()
                    .position(|row_chirho| row_chirho.holds_chirho(byte_chirho))
            })
            .or_else(|| {
                rows_chirho.iter().position(|row_chirho| {
                    row_chirho.row_chirho.kind_chirho == RowKindChirho::HeaderChirho
                })
            })
            .unwrap_or(0);
        for (index_chirho, row_chirho) in rows_chirho.iter_mut().enumerate() {
            if index_chirho == owner_chirho {
                row_chirho
                    .row_chirho
                    .refusals_chirho
                    .push(refusal_chirho.clone());
            } else {
                row_chirho
                    .row_chirho
                    .waits_on_chirho
                    .push(refusal_chirho.clone());
            }
        }
    };
    if package_chirho != COMPILER_PACKAGE_CHIRHO {
        refuse_chirho(
            None,
            format!("name resolution has no unit for the package {package_chirho} yet"),
        );
        return;
    }
    // The reader set the module's language: the one the file's header was read to.
    let module_chirho = read_chirho.lowered_chirho.module_chirho;
    match lower_module_with_policy_chirho(
        &module_chirho,
        UnitIdentityChirho::CompilerChirho,
        LimitsChirho::default(),
        &read_chirho.lowered_chirho.integer_literals_chirho,
        &BTreeMap::new(),
        &LoweringPolicyChirho::default(),
    ) {
        Ok(_) => {
            for row_chirho in rows_chirho.iter_mut() {
                row_chirho.row_chirho.level_chirho = LevelChirho::RenamedChirho;
                row_chirho
                    .row_chirho
                    .refusals_chirho
                    .push(NOT_CHECKED_CHIRHO.into());
            }
        }
        Err(error_chirho) => refuse_chirho(
            Some(error_chirho.span_chirho.start_chirho().as_usize_chirho()),
            error_chirho.message_chirho,
        ),
    }
}
