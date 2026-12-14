// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

use super::*;
mod arena_chirho;
mod wrappers_chirho;
use haskelujah_hir_chirho::OriginalNameChirho;
use haskelujah_tc_chirho::{TcErrorKindChirho, TypeArenaChirho};

fn name_chirho(namespace_chirho: NamespaceChirho, occurrence_chirho: &str) -> OriginalNameChirho {
    OriginalNameChirho {
        unit_chirho: UnitIdentityChirho::CompilerChirho,
        module_chirho: PRIM_MODULE_CHIRHO.into(),
        namespace_chirho,
        occurrence_chirho: occurrence_chirho.into(),
    }
}

#[test]
fn all_primitive_exports_resolve_with_their_actual_defining_names_chirho() {
    let mut rows_chirho = Vec::new();
    let mut names_chirho = std::collections::BTreeSet::new();
    let mut arena_chirho = TypeArenaChirho::new_chirho(1 << 20);
    for (namespace_chirho, export_chirho) in exports_chirho() {
        let original_chirho = name_chirho(namespace_chirho, export_chirho.name_chirho());
        let found_chirho = resolve_chirho(&original_chirho).unwrap();
        let declaration_chirho = check_chirho(&mut arena_chirho, &original_chirho)
            .unwrap_or_else(|err_chirho| panic!("{original_chirho:?} {err_chirho}"));
        rows_chirho.push(arena_chirho::row_chirho(
            &mut arena_chirho,
            found_chirho,
            declaration_chirho,
        ));
        assert_eq!(found_chirho.name_chirho(), export_chirho.name_chirho());
        assert_eq!(
            std::mem::discriminant(&found_chirho),
            std::mem::discriminant(&export_chirho)
        );
        assert!(names_chirho.insert(original_chirho));
    }
    // GHC 9.14.1 ghcPrimExports, measured by the generator comparison.
    assert_eq!(names_chirho.len(), 1566);
    arena_chirho::compare_chirho(rows_chirho);
}

#[test]
fn primitive_typing_obeys_original_identity_and_arena_limits_chirho() {
    let mut original_chirho = name_chirho(NamespaceChirho::ValueChirho, "newArray#");
    let mut arena_chirho = TypeArenaChirho::new_chirho(4);
    original_chirho.unit_chirho = UnitIdentityChirho::StandaloneHomeChirho;
    assert_eq!(
        check_chirho(&mut arena_chirho, &original_chirho)
            .unwrap_err()
            .kind_chirho,
        TcErrorKindChirho::UnsupportedChirho
    );
    original_chirho.unit_chirho = UnitIdentityChirho::CompilerChirho;
    assert_eq!(
        check_chirho(&mut arena_chirho, &original_chirho)
            .unwrap_err()
            .kind_chirho,
        TcErrorKindChirho::ResourceChirho
    );
    assert!(arena_chirho.allocation_count_chirho() <= 4);
}

#[test]
fn primitive_identity_is_not_a_textual_fallback_chirho() {
    use NamespaceChirho::{TypeChirho, ValueChirho};
    let mut add_chirho = name_chirho(ValueChirho, "+#");
    assert!(matches!(
        resolve_chirho(&add_chirho),
        Some(ExportChirho::OperationChirho(_))
    ));
    assert!(matches!(
        resolve_chirho(&name_chirho(TypeChirho, "Int#")),
        Some(ExportChirho::TypeChirho(_))
    ));
    assert!(matches!(
        resolve_chirho(&name_chirho(ValueChirho, "realWorld#")),
        Some(ExportChirho::WiredChirho(_))
    ));
    for negative_chirho in [
        name_chirho(ValueChirho, "Int#"),
        name_chirho(TypeChirho, "+#"),
        name_chirho(ValueChirho, "(+#)"),
        name_chirho(ValueChirho, "int#"),
    ] {
        assert!(resolve_chirho(&negative_chirho).is_none());
    }
    add_chirho.unit_chirho = UnitIdentityChirho::StandaloneHomeChirho;
    assert!(resolve_chirho(&add_chirho).is_none());
    assert!(wrapper_source_chirho(&add_chirho.unit_chirho, WRAPPERS_MODULE_CHIRHO).is_none());
    add_chirho.unit_chirho = UnitIdentityChirho::CompilerChirho;
    add_chirho.module_chirho = WRAPPERS_MODULE_CHIRHO.into();
    assert!(resolve_chirho(&add_chirho).is_none());
    assert!(wrapper_source_chirho(&add_chirho.unit_chirho, PRIM_MODULE_CHIRHO).is_none());
    let wrappers_chirho =
        wrapper_source_chirho(&add_chirho.unit_chirho, WRAPPERS_MODULE_CHIRHO).unwrap();
    assert!(wrappers_chirho.contains("module GHC.Internal.PrimopWrappers"));
    assert!(wrappers_chirho.contains("import qualified GHC.Internal.Prim"));
}
