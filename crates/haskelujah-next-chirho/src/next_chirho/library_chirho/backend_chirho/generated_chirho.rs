// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The two inputs which GHC generates instead of finding in a source tree.
//! Only GHC.Internal.Prim is an interface. Its exports establish identities,
//! with no evidence for an implementation. The wrapper module is ordinary source.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use haskelujah_hir_chirho::{NamespaceChirho, UnitIdentityChirho};
pub use haskelujah_prim_chirho::{
    ExportChirho, PRIM_MODULE_CHIRHO, PRIM_UNIT_CHIRHO, WRAPPERS_MODULE_CHIRHO,
};

#[cfg(test)]
mod tests_chirho;

/// Return the name space along with each declaration so clients need no
/// spelling or capitalization conventions to guess it.
pub fn exports_chirho() -> impl Iterator<Item = (NamespaceChirho, ExportChirho)> {
    haskelujah_prim_chirho::exports_chirho().map(|export_chirho| {
        let namespace_chirho = match export_chirho {
            ExportChirho::TypeChirho(_) => NamespaceChirho::TypeChirho,
            ExportChirho::WiredChirho(_) | ExportChirho::OperationChirho(_) => {
                NamespaceChirho::ValueChirho
            }
        };
        (namespace_chirho, export_chirho)
    })
}

pub use haskelujah_tc_chirho::primitive_chirho::{
    CheckedPrimitiveChirho, HeaderCheckerChirho, check_chirho, resolve_chirho,
};

/// Feed the pinned wrapper text through the ordinary module pipeline.
pub fn wrapper_source_chirho(
    unit_chirho: &UnitIdentityChirho,
    module_chirho: &str,
) -> Option<&'static str> {
    (*unit_chirho == UnitIdentityChirho::CompilerChirho && module_chirho == WRAPPERS_MODULE_CHIRHO)
        .then_some(haskelujah_prim_chirho::WRAPPER_SOURCE_CHIRHO)
}

/// Supply only GHC.Internal.Prim's own complete name set. The package
/// planner must still account for each other imported module.
pub fn note_primitive_exports_chirho(
    catalogue_chirho: &mut haskelujah_hir_chirho::NameCatalogueChirho,
) {
    catalogue_chirho.complete_chirho(
        PRIM_MODULE_CHIRHO,
        exports_chirho()
            .map(
                |(namespace_chirho, export_chirho)| haskelujah_hir_chirho::OriginalNameChirho {
                    unit_chirho: UnitIdentityChirho::CompilerChirho,
                    module_chirho: PRIM_MODULE_CHIRHO.into(),
                    namespace_chirho,
                    occurrence_chirho: export_chirho.name_chirho().into(),
                },
            )
            .collect(),
    );
}
