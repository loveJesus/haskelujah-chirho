// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The two inputs which GHC generates instead of finding in a source tree.
//! Only GHC.Internal.Prim is an interface. Its exports establish identities,
//! with no evidence for an implementation. The wrapper module is ordinary source.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use haskelujah_hir_chirho::{NamespaceChirho, OriginalNameChirho, UnitIdentityChirho};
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

/// Check a fully resolved defining identity. A home module with the same
/// spelling has no special authority. Operators use their bare occurrences.
pub fn resolve_chirho(original_chirho: &OriginalNameChirho) -> Option<ExportChirho> {
    if original_chirho.unit_chirho != UnitIdentityChirho::CompilerChirho
        || original_chirho.module_chirho != PRIM_MODULE_CHIRHO
    {
        return None;
    }
    let name_chirho = &original_chirho.occurrence_chirho;
    match original_chirho.namespace_chirho {
        NamespaceChirho::TypeChirho => {
            haskelujah_prim_chirho::primitive_type_chirho(name_chirho).map(ExportChirho::TypeChirho)
        }
        NamespaceChirho::ValueChirho => haskelujah_prim_chirho::term_chirho(name_chirho),
    }
}

/// Feed the pinned wrapper text through the ordinary module pipeline.
pub fn wrapper_source_chirho(
    unit_chirho: &UnitIdentityChirho,
    module_chirho: &str,
) -> Option<&'static str> {
    (*unit_chirho == UnitIdentityChirho::CompilerChirho && module_chirho == WRAPPERS_MODULE_CHIRHO)
        .then_some(haskelujah_prim_chirho::WRAPPER_SOURCE_CHIRHO)
}
