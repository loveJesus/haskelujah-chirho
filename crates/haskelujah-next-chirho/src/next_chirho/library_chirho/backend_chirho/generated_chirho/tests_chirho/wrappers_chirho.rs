// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The same generated Haskell that the ordinary package plan supplies.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use super::*;
use haskelujah_bootlib_chirho::BootProfileChirho;
use haskelujah_parser_chirho::{
    cst_parser_chirho::ParserChirho, lower_chirho::lower_module_with_integer_literals_chirho,
};
use haskelujah_span_chirho::FileIdChirho;
use haskelujah_syntax_chirho::{cst_chirho::SyntaxKindChirho, green_chirho::GreenElementChirho};

fn lower_chirho(source_chirho: &str) -> LoweredModuleChirho {
    let file_chirho = FileIdChirho::SYNTHETIC_CHIRHO;
    let green_chirho = ParserChirho::new_chirho(source_chirho, file_chirho).parse_chirho();
    assert_eq!(green_chirho.text_len_chirho(), source_chirho.len());
    let mut work_chirho = vec![green_chirho.as_ref()];
    while let Some(node_chirho) = work_chirho.pop() {
        assert_ne!(node_chirho.kind_chirho(), SyntaxKindChirho::ErrorNodeChirho);
        for child_chirho in node_chirho.children_chirho() {
            if let GreenElementChirho::NodeChirho(child_chirho) = child_chirho {
                work_chirho.push(child_chirho.as_ref());
            }
        }
    }
    lower_module_with_integer_literals_chirho(&green_chirho, file_chirho)
}

fn rename_chirho(
    source_chirho: &str,
    catalogue_chirho: &NameCatalogueChirho,
    limits_chirho: LimitsChirho,
) -> Result<RenamedDeclarationsChirho, HirErrorChirho> {
    let mut lowered_chirho = lower_chirho(source_chirho);
    lowered_chirho
        .module_chirho
        .extensions_chirho
        .splice(0..0, ["Haskell2010".into(), "NoImplicitPrelude".into()]);
    rename_declarations_chirho(
        &lowered_chirho.module_chirho,
        limits_chirho,
        &lowered_chirho.integer_literals_chirho,
        catalogue_chirho,
    )
}

fn catalogue_chirho() -> NameCatalogueChirho {
    let mut catalogue_chirho = NameCatalogueChirho::default();
    note_primitive_exports_chirho(&mut catalogue_chirho);
    catalogue_chirho.note_module_chirho("GHC.Internal.Tuple");
    catalogue_chirho
}

fn planned_chirho() -> (BootLibraryChirho, String, Vec<String>) {
    let target_chirho = BootProfileChirho::AARCH64_APPLE_DARWIN_CHIRHO;
    let plan_chirho = BootLibraryChirho::plan_chirho(
        BootPackageChirho::GhcInternalChirho,
        &target_chirho,
        target_chirho.platform_chirho,
    )
    .unwrap();
    let session_chirho = plan_chirho.session_chirho(&[]).unwrap();
    let text_chirho =
        wrapper_source_chirho(&UnitIdentityChirho::CompilerChirho, WRAPPERS_MODULE_CHIRHO).unwrap();
    let ready_chirho = plan_chirho
        .ready_chirho(
            "GHC/Internal/PrimopWrappers.hs",
            text_chirho,
            &session_chirho,
        )
        .unwrap();
    assert!(ready_chirho.hsc_chirho.is_none());
    (
        plan_chirho,
        ready_chirho.text_chirho.into_owned(),
        ready_chirho.session_chirho.extension_words_chirho,
    )
}

fn planned_wrappers_chirho() -> RenamedDeclarationsChirho {
    let (plan_chirho, source_chirho, flags_chirho) = planned_chirho();
    rename_wrappers_chirho(
        &plan_chirho,
        &source_chirho,
        &flags_chirho,
        lower_chirho(&source_chirho),
        LimitsChirho::default(),
    )
    .unwrap()
}

#[test]
fn actual_plan_owns_the_generated_modules_and_dependencies_chirho() {
    let (plan_chirho, source_chirho, flags_chirho) = planned_chirho();
    let reject_chirho = |library_chirho: &BootLibraryChirho, text_chirho: &str| {
        let error_chirho = rename_wrappers_chirho(
            library_chirho,
            text_chirho,
            &flags_chirho,
            lower_chirho(text_chirho),
            LimitsChirho::default(),
        )
        .unwrap_err();
        assert_eq!(
            error_chirho.kind_chirho,
            HirErrorKindChirho::UnsupportedChirho
        );
    };
    for missing_chirho in [
        WRAPPERS_MODULE_CHIRHO,
        PRIM_MODULE_CHIRHO,
        "GHC.Internal.Tuple",
    ] {
        let mut changed_chirho = plan_chirho.clone();
        let library_chirho = &mut changed_chirho.library_chirho;
        library_chirho
            .exposed_modules_chirho
            .retain(|name_chirho| name_chirho != missing_chirho);
        library_chirho
            .other_modules_chirho
            .retain(|name_chirho| name_chirho != missing_chirho);
        reject_chirho(&changed_chirho, &source_chirho);
    }
    reject_chirho(
        &plan_chirho,
        &source_chirho.replace("GHC.Internal.Prim.gtChar#", "GHC.Internal.Prim.ltChar#"),
    );
    let mut wrong_unit_chirho = plan_chirho;
    wrong_unit_chirho.package_chirho = BootPackageChirho::BaseChirho;
    reject_chirho(&wrong_unit_chirho, &source_chirho);
}

#[test]
fn actual_wrapper_bodies_chirho() {
    let renamed_chirho = planned_wrappers_chirho();
    let checked_chirho =
        haskelujah_tc_chirho::check_primitive_bodies_chirho(renamed_chirho, 1 << 20).unwrap();
    assert_eq!(checked_chirho.bindings_chirho().len(), 734);
    let needed_chirho = checked_chirho.allocation_count_chirho();
    assert!(needed_chirho < 1 << 20);
    let short_chirho = haskelujah_tc_chirho::check_primitive_bodies_chirho(
        planned_wrappers_chirho(),
        needed_chirho - 1,
    )
    .unwrap_err();
    assert_eq!(short_chirho.kind_chirho, TcErrorKindChirho::ResourceChirho);
    let bypass_chirho =
        haskelujah_tc_chirho::check_module_chirho(planned_wrappers_chirho().hir_chirho, 1 << 20)
            .unwrap_err();
    assert_eq!(
        bypass_chirho.kind_chirho,
        TcErrorKindChirho::UnsupportedChirho
    );
    assert!(bypass_chirho.message_chirho.contains("catalogue"));
}

#[test]
fn real_wrapper_signatures_chirho() {
    let renamed_chirho = planned_wrappers_chirho();
    assert_eq!(renamed_chirho.module_chirho, WRAPPERS_MODULE_CHIRHO);
    assert_eq!(renamed_chirho.bindings_chirho.len(), 734);
    assert_eq!(renamed_chirho.exports_chirho.len(), 734);
    let mut arena_chirho = TypeArenaChirho::new_chirho(1 << 20);
    let mut checker_chirho = HeaderCheckerChirho::new_chirho(&renamed_chirho, &mut arena_chirho);
    let mut rows_chirho = Vec::new();
    let mut exports_chirho: std::collections::BTreeSet<_> =
        renamed_chirho.exports_chirho.iter().copied().collect();
    for (index_chirho, binding_chirho) in renamed_chirho.bindings_chirho.iter().enumerate() {
        assert!(exports_chirho.remove(&binding_chirho.name_chirho));
        let name_chirho = &renamed_chirho.names_chirho[binding_chirho.name_chirho.0 as usize];
        assert_eq!(name_chirho.module_chirho, WRAPPERS_MODULE_CHIRHO);
        assert_eq!(name_chirho.namespace_chirho, NamespaceChirho::ValueChirho);
        assert_eq!(name_chirho.unit_chirho, UnitIdentityChirho::CompilerChirho);
        let checked_chirho =
            checker_chirho
                .binding_chirho(index_chirho)
                .unwrap_or_else(|error_chirho| {
                    panic!("{} {error_chirho:?}", name_chirho.occurrence_chirho)
                });
        rows_chirho.push((name_chirho.occurrence_chirho.as_str(), checked_chirho));
    }
    assert!(exports_chirho.is_empty());
    super::arena_chirho::check_wrapper_rows_chirho(&mut arena_chirho, rows_chirho);
}

#[test]
fn imported_names_need_evidence_and_room_chirho() {
    let source_chirho =
        wrapper_source_chirho(&UnitIdentityChirho::CompilerChirho, WRAPPERS_MODULE_CHIRHO).unwrap();
    let mut partial_chirho = NameCatalogueChirho::default();
    note_primitive_exports_chirho(&mut partial_chirho);
    let error_chirho =
        rename_chirho(source_chirho, &partial_chirho, LimitsChirho::default()).unwrap_err();
    assert_eq!(
        error_chirho.kind_chirho,
        HirErrorKindChirho::UnsupportedChirho
    );
    assert!(error_chirho.message_chirho.contains("GHC.Internal.Tuple"));
    let small_chirho = LimitsChirho {
        nodes_chirho: 800,
        ..LimitsChirho::default()
    };
    assert_eq!(
        rename_chirho(source_chirho, &catalogue_chirho(), small_chirho)
            .unwrap_err()
            .kind_chirho,
        HirErrorKindChirho::ResourceChirho
    );
}

// The qualified import supplies primitive operations without shadowing the
// wrapper's own name. GHC 9.14.1 reports 88464 for the unqualified use and
// 76037 when the selected module does not define the qualified operation.
fn body_chirho(ty_chirho: &str, rhs_chirho: &str) -> String {
    format!(
        "{{-# LANGUAGE MagicHash, NoImplicitPrelude, UnboxedTuples #-}}\n\
        module HeaderChirho where\n\
        import qualified GHC.Internal.Prim\n\
        import GHC.Internal.Prim (Int#, Array#, State#, RealWorld)\n\
        identityChirho :: {ty_chirho}\n\
        identityChirho xChirho = {rhs_chirho}\n"
    )
}

#[test]
fn qualified_imports_keep_a_single_original_without_exposing_values_chirho() {
    let inputs_chirho = catalogue_chirho();
    let source_chirho = body_chirho("Int# -> Int#", "GHC.Internal.Prim.negateInt# xChirho");
    let renamed_chirho =
        rename_chirho(&source_chirho, &inputs_chirho, LimitsChirho::default()).unwrap();
    let names_chirho = &renamed_chirho.names_chirho;
    for text_chirho in ["Int#", "negateInt#"] {
        assert_eq!(
            names_chirho
                .iter()
                .filter(
                    |name_chirho| name_chirho.module_chirho == PRIM_MODULE_CHIRHO
                        && name_chirho.occurrence_chirho == text_chirho
                )
                .count(),
            1
        );
    }
    for expression_chirho in ["negateInt# xChirho", "GHC.Internal.Prim.lessInt# xChirho"] {
        let source_chirho = body_chirho("Int# -> Int#", expression_chirho);
        let err_chirho =
            rename_chirho(&source_chirho, &inputs_chirho, LimitsChirho::default()).unwrap_err();
        assert!(err_chirho.message_chirho.contains("Int#"), "{err_chirho:?}");
    }
    // As in GHC an ordinary open import also brings names into qualified
    // scope. A preceding qualified-only import must not consume this one.
    let source_chirho = body_chirho("Int# -> Int#", "negateInt# xChirho").replace(
        "import GHC.Internal.Prim (Int#, Array#, State#, RealWorld)",
        "import GHC.Internal.Prim",
    );
    rename_chirho(&source_chirho, &inputs_chirho, LimitsChirho::default()).unwrap();
}

#[test]
fn library_rename_checks_language_and_scope_chirho() {
    let source_chirho = body_chirho("Int# -> (# Int# #)", "identityChirho xChirho");
    let catalogue_chirho = catalogue_chirho();
    rename_chirho(&source_chirho, &catalogue_chirho, LimitsChirho::default()).unwrap();
    for missing_chirho in ["MagicHash, ", ", UnboxedTuples"] {
        let plain_chirho = source_chirho.replace(missing_chirho, "");
        let error_chirho =
            rename_chirho(&plain_chirho, &catalogue_chirho, LimitsChirho::default()).unwrap_err();
        assert_eq!(
            error_chirho.kind_chirho,
            HirErrorKindChirho::UnsupportedChirho,
            "{error_chirho:?}"
        );
    }
    let with_module_chirho = |import_chirho: &str| {
        source_chirho.replace(
            "module HeaderChirho where",
            &format!("module HeaderChirho where\nimport {import_chirho}"),
        )
    };
    rename_chirho(
        &with_module_chirho("GHC.Internal.Tuple ()"),
        &catalogue_chirho,
        LimitsChirho::default(),
    )
    .unwrap();
    for import_chirho in [
        "GHC.Internal.Tuple",
        "GHC.Internal.Tuple (Unit)",
        "GHC.Internal.Prim (Int#(..))",
    ] {
        let error_chirho = rename_chirho(
            &with_module_chirho(import_chirho),
            &catalogue_chirho,
            LimitsChirho::default(),
        )
        .unwrap_err();
        assert_eq!(
            error_chirho.kind_chirho,
            HirErrorKindChirho::UnsupportedChirho,
            "{error_chirho:?}"
        );
    }
    let mut ambiguous_chirho = catalogue_chirho;
    let candidate_chirho = |unit_chirho| haskelujah_hir_chirho::OriginalNameChirho {
        unit_chirho,
        module_chirho: PRIM_MODULE_CHIRHO.into(),
        namespace_chirho: NamespaceChirho::TypeChirho,
        occurrence_chirho: "Int#".into(),
    };
    let original_chirho = candidate_chirho(UnitIdentityChirho::CompilerChirho);
    let relay_chirho = with_module_chirho("RelayChirho (Int#)");
    ambiguous_chirho.complete_chirho(
        "RelayChirho",
        vec![original_chirho.clone(), original_chirho.clone()],
    );
    rename_chirho(&relay_chirho, &ambiguous_chirho, LimitsChirho::default()).unwrap();
    ambiguous_chirho.complete_chirho(
        "RelayChirho",
        vec![
            original_chirho,
            candidate_chirho(UnitIdentityChirho::StandaloneHomeChirho),
        ],
    );
    let error_chirho =
        rename_chirho(&relay_chirho, &ambiguous_chirho, LimitsChirho::default()).unwrap_err();
    assert_eq!(
        error_chirho.kind_chirho,
        HirErrorKindChirho::UnsupportedChirho
    );
    assert!(
        error_chirho.message_chirho.contains("disambiguated"),
        "{error_chirho:?}"
    );
}

#[test]
fn declared_signature_kinds_come_from_the_owner_chirho() {
    let catalogue_chirho = catalogue_chirho();
    let read_chirho = |sig_chirho: &str| {
        rename_chirho(
            &body_chirho(sig_chirho, "identityChirho xChirho"),
            &catalogue_chirho,
            LimitsChirho::default(),
        )
        .unwrap()
    };
    let check_chirho = |renamed_chirho: &RenamedDeclarationsChirho, ceiling_chirho| {
        let mut arena_chirho = TypeArenaChirho::new_chirho(ceiling_chirho);
        HeaderCheckerChirho::new_chirho(renamed_chirho, &mut arena_chirho)
            .binding_chirho(0)
            .map(|_| ())
            .map_err(|error_chirho| error_chirho.kind_chirho)
    };
    let mut signed_chirho = read_chirho("Array# (Array# RealWorld) -> Array# (Array# RealWorld)");
    assert_eq!(check_chirho(&signed_chirho, 1 << 18), Ok(()));
    assert_eq!(
        check_chirho(&signed_chirho, 4),
        Err(TcErrorKindChirho::ResourceChirho)
    );
    // Spelling alone is never authority, even with the right module name.
    let array_chirho = signed_chirho
        .hir_chirho
        .names_chirho
        .iter_mut()
        .find(|name_chirho| name_chirho.occurrence_chirho == "Array#")
        .unwrap();
    array_chirho.unit_chirho = UnitIdentityChirho::StandaloneHomeChirho;
    assert_eq!(
        check_chirho(&signed_chirho, 1 << 18),
        Err(TcErrorKindChirho::UnsupportedChirho)
    );
    // GHC-83865 on each type, including the inner Array# parameter.
    for bad_chirho in [
        "State# Int# -> State# Int#",
        "Array# Int# -> Array# Int#",
        "Array# (Array# Int#) -> Int#",
        "Array# -> Int#",
    ] {
        assert_eq!(
            check_chirho(&read_chirho(bad_chirho), 1 << 18),
            Err(TcErrorKindChirho::KindMismatchChirho),
            "{bad_chirho}"
        );
    }
}

#[test]
fn signed_bodies_follow_actual_uses_chirho() {
    // GHC 9.14.1, -fno-code -package ghc-internal. The first column
    // records the compiler's first diagnostic. Unsupported cases cannot
    // serve as type verdicts in either direction.
    let inputs_chirho = catalogue_chirho();
    let mut mismatches_chirho = Vec::new();
    let mut count_chirho = 0;
    for row_chirho in include_str!("body-cases-chirho/cases-chirho.tsv").lines() {
        if row_chirho.starts_with('#') || row_chirho.is_empty() {
            continue;
        }
        let parts_chirho: Vec<_> = row_chirho.split('\t').collect();
        let [
            ghc_chirho,
            expected_chirho,
            signature_chirho,
            parameters_chirho,
            body_chirho,
        ] = parts_chirho.as_slice()
        else {
            panic!("{row_chirho}")
        };
        let header_chirho = include_str!("body-cases-chirho/HeaderChirho.hs");
        let source_chirho = format!(
            "{header_chirho}\nidentityChirho :: {signature_chirho}\nidentityChirho {parameters_chirho} = {body_chirho}\n"
        );
        let renamed_chirho = rename_chirho(&source_chirho, &inputs_chirho, LimitsChirho::default())
            .unwrap_or_else(|error_chirho| panic!("{row_chirho} {error_chirho:?}"));
        let result_chirho =
            haskelujah_tc_chirho::check_primitive_bodies_chirho(renamed_chirho, 1 << 18);
        let actual_chirho = match result_chirho
            .as_ref()
            .err()
            .map(|err_chirho| err_chirho.kind_chirho)
        {
            None => "ok",
            Some(TcErrorKindChirho::UnsupportedChirho) => "unsupported",
            Some(
                TcErrorKindChirho::TypeMismatchChirho
                | TcErrorKindChirho::KindMismatchChirho
                | TcErrorKindChirho::InfiniteTypeChirho,
            ) => "type",
            other_chirho => panic!("{row_chirho} {other_chirho:?}"),
        };
        if actual_chirho != *expected_chirho
            || (actual_chirho != "unsupported" && (actual_chirho == "ok") != (*ghc_chirho == "ok"))
        {
            mismatches_chirho.push(format!(
                "{row_chirho} => {actual_chirho} {:?}",
                result_chirho.err()
            ));
        }
        count_chirho += 1;
    }
    assert_eq!(count_chirho, 42);
    assert!(
        mismatches_chirho.is_empty(),
        "{}",
        mismatches_chirho.join("\n")
    );
}
