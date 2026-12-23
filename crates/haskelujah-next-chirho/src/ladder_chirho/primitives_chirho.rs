// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The rows of `GHC.Internal.Prim`. The module has no source, so each name it exports is a
//! row of its own. A name is `typed` when the checker builds its type, and no more than
//! that: what a primitive does is a backend's work, and none of it is credited here.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use haskelujah_hir_chirho::{OriginalNameChirho, UnitIdentityChirho};
use haskelujah_tc_chirho::TypeArenaChirho;

use super::{LevelChirho, RowChirho, RowKindChirho};
use crate::next_chirho::generated_chirho;

/// The most the types of all the primitives together may allocate.
pub(super) const ARENA_CEILING_CHIRHO: usize = 1 << 20;

/// What keeps a primitive whose type is checked from the top.
const NO_CODE_CHIRHO: &str = "no primitive is credited with code yet";

/// One row for each primitive. Their types are checked in one arena that they share and
/// that holds no more than the ceiling given. Only a type the checker built makes a row
/// `typed`; any other answer leaves the name `renamed`, with the checker's reason.
// workflow: next-pipeline-chirho/library-ladder-chirho (the primitives)
pub(super) fn rows_chirho(package_chirho: &'static str, ceiling_chirho: usize) -> Vec<RowChirho> {
    let mut arena_chirho = TypeArenaChirho::new_chirho(ceiling_chirho);
    generated_chirho::exports_chirho()
        .map(|(namespace_chirho, export_chirho)| {
            let original_chirho = OriginalNameChirho {
                unit_chirho: UnitIdentityChirho::CompilerChirho,
                module_chirho: generated_chirho::PRIM_MODULE_CHIRHO.into(),
                namespace_chirho,
                occurrence_chirho: export_chirho.name_chirho().into(),
            };
            let (level_chirho, refusal_chirho) =
                match generated_chirho::check_chirho(&mut arena_chirho, &original_chirho) {
                    Ok(_) => (LevelChirho::TypedChirho, NO_CODE_CHIRHO.to_owned()),
                    Err(error_chirho) => (
                        LevelChirho::RenamedChirho,
                        format!("the type of this primitive is not checked: {error_chirho}"),
                    ),
                };
            RowChirho {
                package_chirho,
                module_chirho: generated_chirho::PRIM_MODULE_CHIRHO.to_owned(),
                kind_chirho: RowKindChirho::PrimitiveChirho,
                declaration_chirho: export_chirho.name_chirho().to_owned(),
                file_chirho: None,
                line_chirho: 0,
                level_chirho,
                refusals_chirho: vec![refusal_chirho],
                waits_on_chirho: Vec::new(),
            }
        })
        .collect()
}
