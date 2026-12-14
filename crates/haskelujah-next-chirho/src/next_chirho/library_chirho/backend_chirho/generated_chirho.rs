// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The two inputs which GHC generates instead of finding in a source tree.
//! Only GHC.Internal.Prim is an interface. Its exports establish identities,
//! with no evidence for an implementation. The wrapper module is ordinary source.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use haskelujah_bootlib_chirho::{BootLibraryChirho, BootPackageChirho};
use haskelujah_hir_chirho::{
    HirErrorChirho, HirErrorKindChirho, LimitsChirho, NameCatalogueChirho, NamespaceChirho,
    RenamedDeclarationsChirho, UnitIdentityChirho, rename_declarations_chirho,
};
use haskelujah_parser_chirho::lower_chirho::LoweredModuleChirho;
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
fn note_primitive_exports_chirho(catalogue_chirho: &mut NameCatalogueChirho) {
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

/// Resolve the module produced by genprimopcode under its own package plan.
/// The caller supplies the language of the ready source and that source's
/// lowered tree. It must first check the whole parser report, including
/// attached pragmas. Nothing returned here can stand in for a typed import.
// workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
pub fn rename_wrappers_chirho(
    library_chirho: &BootLibraryChirho,
    text_chirho: &str,
    language_chirho: &[String],
    mut lowered_chirho: LoweredModuleChirho,
    limits_chirho: LimitsChirho,
) -> Result<RenamedDeclarationsChirho, HirErrorChirho> {
    let module_chirho = &mut lowered_chirho.module_chirho;
    let reject_chirho = |message_chirho: &str| HirErrorChirho {
        kind_chirho: HirErrorKindChirho::UnsupportedChirho,
        message_chirho: message_chirho.into(),
        span_chirho: module_chirho.span_chirho,
    };
    if library_chirho.package_chirho != BootPackageChirho::GhcInternalChirho
        || module_chirho.name_chirho.full_name_chirho() != WRAPPERS_MODULE_CHIRHO
        || text_chirho != haskelujah_prim_chirho::WRAPPER_SOURCE_CHIRHO
    {
        return Err(reject_chirho(
            "wrapper source has no matching compiler-unit identity",
        ));
    }
    let planned_chirho = |name_chirho: &str| {
        library_chirho
            .modules_chirho()
            .any(|item_chirho| item_chirho == name_chirho)
    };
    for generated_chirho in [WRAPPERS_MODULE_CHIRHO, PRIM_MODULE_CHIRHO] {
        if !planned_chirho(generated_chirho)
            || library_chirho
                .module_source_chirho(generated_chirho)
                .is_some()
        {
            return Err(reject_chirho(
                "package does not build both generated modules",
            ));
        }
    }
    let mut catalogue_chirho = NameCatalogueChirho::default();
    for import_chirho in &module_chirho.imports_chirho {
        let name_chirho = import_chirho.module_chirho.full_name_chirho();
        if planned_chirho(&name_chirho) {
            catalogue_chirho.note_module_chirho(&name_chirho);
        }
    }
    note_primitive_exports_chirho(&mut catalogue_chirho);
    module_chirho.extensions_chirho = language_chirho.to_vec();
    rename_declarations_chirho(
        module_chirho,
        limits_chirho,
        &lowered_chirho.integer_literals_chirho,
        &catalogue_chirho,
    )
}
