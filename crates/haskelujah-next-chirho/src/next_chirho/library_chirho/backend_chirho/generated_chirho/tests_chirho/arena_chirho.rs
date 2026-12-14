// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Compare the arena itself to GHC's explicit arguments, independently
//! of the generator's surface renderer. No user-facing pretty printing.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use super::{CheckedPrimitiveChirho, ExportChirho, TypeArenaChirho};
use haskelujah_prim_chirho::{RepresentationChirho, RoleChirho, VisibilityChirho};
use haskelujah_tc_chirho::{
    TyChirho, TyConChirho, TyNodeChirho, primitive_chirho::PrimitiveHeadChirho,
};
use std::fmt::Write;

mod assert_chirho {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../haskelujah-prim-chirho/reference-chirho/assert_chirho.rs"
    ));
}

pub(super) fn compare_chirho(mut rows_chirho: Vec<String>) {
    rows_chirho.sort();
    assert_chirho::check_chirho("arena-chirho.tsv", &rows_chirho.concat());
}

fn machine_chirho(rep_chirho: RepresentationChirho) -> String {
    use RepresentationChirho::*;
    let base_chirho = match rep_chirho {
        AddressChirho => "Addr",
        IntChirho => "Int",
        Int8Chirho => "Int8",
        Int16Chirho => "Int16",
        Int32Chirho => "Int32",
        Int64Chirho => "Int64",
        WordChirho => "Word",
        Word8Chirho => "Word8",
        Word16Chirho => "Word16",
        Word32Chirho => "Word32",
        Word64Chirho => "Word64",
        FloatChirho => "Float",
        DoubleChirho => "Double",
        VectorChirho(shape_chirho) => {
            return format!(
                "VecRep(Vec{}(),{}ElemRep())",
                shape_chirho.lanes_chirho, shape_chirho.element_chirho
            );
        }
        _ => panic!("unexpected machine representation {rep_chirho:?}"),
    };
    format!("{base_chirho}Rep()")
}

fn ty_chirho(
    arena_chirho: &TypeArenaChirho,
    vars_chirho: &[TyChirho],
    mut head_chirho: TyChirho,
) -> String {
    let render_chirho = |arg_chirho| ty_chirho(arena_chirho, vars_chirho, arg_chirho);
    let mut args_chirho = Vec::new();
    while let TyNodeChirho::AppChirho(fun_chirho, arg_chirho) =
        *arena_chirho.node_chirho(head_chirho).unwrap()
    {
        args_chirho.push(render_chirho(arg_chirho));
        head_chirho = fun_chirho;
    }
    args_chirho.reverse();
    let con_chirho = match arena_chirho.node_chirho(head_chirho).unwrap().clone() {
        TyNodeChirho::ConChirho(TyConChirho::PrimitiveChirho(con_chirho)) => con_chirho,
        other_chirho => {
            assert!(args_chirho.is_empty());
            return match other_chirho {
                TyNodeChirho::RigidChirho(_) => format!(
                    "v{}",
                    vars_chirho
                        .iter()
                        .position(|&v_chirho| v_chirho == head_chirho)
                        .expect("unbound variable")
                ),
                TyNodeChirho::FunChirho(input_chirho, result_chirho) => format!(
                    "->({},{})",
                    render_chirho(input_chirho),
                    render_chirho(result_chirho)
                ),
                TyNodeChirho::ConChirho(TyConChirho::TypeChirho) => {
                    "TYPE(BoxedRep(Lifted()))".into()
                }
                _ => panic!("unexpected arena node {other_chirho:?}"),
            };
        }
    };
    use PrimitiveHeadChirho::*;
    let name_chirho = match con_chirho {
        NamedChirho(key_chirho) => key_chirho.declaration_chirho().name_chirho,
        RuntimeRepChirho => "RuntimeRep",
        MultiplicityChirho => "Multiplicity",
        LevityChirho => "Levity",
        LiftedChirho => "Lifted",
        UnliftedChirho => "Unlifted",
        BoxedRepChirho => "BoxedRep",
        CoercibleChirho => "Coercible",
        MachineRepChirho(key_chirho) => {
            assert!(args_chirho.is_empty());
            return machine_chirho(key_chirho.value_chirho());
        }
        UnboxedTupleChirho(count_chirho) => {
            assert_eq!(args_chirho.len(), 2 * usize::from(count_chirho));
            "tuple"
        }
        TupleRepChirho(n_chirho) => {
            assert_eq!(args_chirho.len(), usize::from(n_chirho));
            let mut list_chirho = "[](RuntimeRep())".to_owned();
            for elem_chirho in args_chirho.iter().rev() {
                list_chirho = format!(":(RuntimeRep(),{elem_chirho},{list_chirho})");
            }
            return format!("TupleRep({list_chirho})");
        }
    };
    format!("{name_chirho}({})", args_chirho.join(","))
}

fn binder_chirho(
    arena_chirho: &mut TypeArenaChirho,
    scope_chirho: &[TyChirho],
    index_chirho: usize,
    visibility_chirho: VisibilityChirho,
    role_chirho: Option<RoleChirho>,
) -> String {
    let vis_chirho = match visibility_chirho {
        VisibilityChirho::InferredChirho => "I",
        VisibilityChirho::SpecifiedChirho => "S",
        VisibilityChirho::RequiredChirho => "R",
        _ => panic!("unknown visibility"),
    };
    let role_chirho = match role_chirho {
        Some(RoleChirho::NominalChirho) => "N",
        Some(RoleChirho::RepresentationalChirho) => "R",
        Some(RoleChirho::PhantomChirho) => "P",
        None => "",
        _ => panic!("unknown role"),
    };
    let kind_chirho = arena_chirho
        .kind_chirho(scope_chirho[index_chirho])
        .unwrap();
    let display_chirho = ty_chirho(arena_chirho, &scope_chirho[..index_chirho], kind_chirho);
    format!("{vis_chirho}{role_chirho}:{display_chirho};")
}

pub(super) fn row_chirho(
    arena_chirho: &mut TypeArenaChirho,
    export_chirho: ExportChirho,
    checked_chirho: CheckedPrimitiveChirho,
) -> String {
    let category_chirho = match export_chirho {
        ExportChirho::TypeChirho(_) => "type",
        ExportChirho::OperationChirho(_) => "op",
        ExportChirho::WiredChirho(_) => "wired",
    };
    let mut result_chirho = format!("{category_chirho}\t{}\t", export_chirho.name_chirho());
    match checked_chirho {
        CheckedPrimitiveChirho::TypeChirho {
            constructor_chirho,
            parameters_chirho,
            result_kind_chirho,
        } => {
            let tc_chirho = constructor_chirho.declaration_chirho();
            assert_eq!(tc_chirho.name_chirho, export_chirho.name_chirho());
            assert_eq!(parameters_chirho.len(), tc_chirho.parameters_chirho.len());
            for (idx_chirho, (param_chirho, role_chirho)) in
                tc_chirho.parameters_chirho.iter().enumerate()
            {
                result_chirho.push_str(&binder_chirho(
                    arena_chirho,
                    &parameters_chirho,
                    idx_chirho,
                    param_chirho.visibility_chirho,
                    Some(*role_chirho),
                ));
            }
            result_chirho.push_str(&ty_chirho(
                arena_chirho,
                &parameters_chirho,
                result_kind_chirho,
            ));
        }
        CheckedPrimitiveChirho::ValueChirho {
            signature_chirho,
            scheme_chirho,
        } => {
            let vars_chirho = &scheme_chirho.quantified_chirho;
            assert_eq!(vars_chirho.len(), signature_chirho.binders_chirho.len());
            assert_eq!(signature_chirho.name_chirho, export_chirho.name_chirho());
            for (idx_chirho, param_chirho) in signature_chirho.binders_chirho.iter().enumerate() {
                result_chirho.push_str(&binder_chirho(
                    arena_chirho,
                    vars_chirho,
                    idx_chirho,
                    param_chirho.visibility_chirho,
                    None,
                ));
            }
            for &pred_chirho in &scheme_chirho.context_chirho {
                write!(
                    result_chirho,
                    "=>({},",
                    ty_chirho(arena_chirho, vars_chirho, pred_chirho)
                )
                .unwrap();
            }
            result_chirho.push_str(&ty_chirho(
                arena_chirho,
                vars_chirho,
                scheme_chirho.body_chirho,
            ));
            result_chirho.push_str(&")".repeat(scheme_chirho.context_chirho.len()));
        }
    }
    result_chirho.push('\n');
    result_chirho
}

pub(super) fn check_wrapper_rows_chirho(
    arena_chirho: &mut TypeArenaChirho,
    rows_chirho: Vec<(&str, haskelujah_tc_chirho::SchemeChirho)>,
) {
    let mut actual_chirho = Vec::new();
    for (name_chirho, scheme_chirho) in rows_chirho {
        assert!(scheme_chirho.context_chirho.is_empty());
        let mut row_chirho = format!(
            "{}\t{}\tvalue\t{name_chirho}\t",
            haskelujah_prim_chirho::PRIM_UNIT_CHIRHO,
            haskelujah_prim_chirho::WRAPPERS_MODULE_CHIRHO
        );
        let scope_chirho = &scheme_chirho.quantified_chirho;
        for index_chirho in 0..scope_chirho.len() {
            row_chirho.push_str(&binder_chirho(
                arena_chirho,
                scope_chirho,
                index_chirho,
                VisibilityChirho::SpecifiedChirho,
                None,
            ));
        }
        row_chirho.push_str(&ty_chirho(
            arena_chirho,
            scope_chirho,
            scheme_chirho.body_chirho,
        ));
        row_chirho.push('\n');
        actual_chirho.push(row_chirho);
    }
    actual_chirho.sort();
    assert_chirho::check_chirho("wrappers-chirho.tsv", &actual_chirho.concat());
}
