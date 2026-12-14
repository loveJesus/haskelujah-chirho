// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
use super::*;

fn applied_chirho(
    arena_chirho: &mut TypeArenaChirho,
    name_chirho: &str,
    args_chirho: &[TyChirho],
) -> TyChirho {
    arena_chirho
        .primitive_application_chirho(key_chirho(name_chirho).unwrap(), args_chirho)
        .unwrap()
}

fn kind_mismatch_chirho(result_chirho: Result<TyChirho, TcErrorChirho>) {
    assert_eq!(
        result_chirho.unwrap_err().kind_chirho,
        TcErrorKindChirho::KindMismatchChirho
    );
}

// GHC 9.14.1 -fno-code, MagicHash and UnboxedTuples, with GHC.Exts.
// All seven negatives give GHC-83865.
#[test]
fn boxed_levity_state_and_phantom_arguments_have_distinct_domains_chirho() {
    let arena_chirho = &mut TypeArenaChirho::new_chirho(4096);
    let int_chirho = arena_chirho.con_chirho(TyConChirho::IntChirho).unwrap();
    let raw_chirho = applied_chirho(arena_chirho, "Int#", &[]);
    let word_chirho = applied_chirho(arena_chirho, "Word#", &[]);
    let bytes_chirho = applied_chirho(arena_chirho, "ByteArray#", &[]);
    let world_chirho = applied_chirho(arena_chirho, "RealWorld", &[]);
    let state_chirho = applied_chirho(arena_chirho, "State#", &[world_chirho]);
    let lifted_chirho = applied_chirho(arena_chirho, "Array#", &[int_chirho]);
    let unlifted_chirho = applied_chirho(arena_chirho, "Array#", &[bytes_chirho]);
    let _mutable_chirho =
        applied_chirho(arena_chirho, "MutableArray#", &[world_chirho, bytes_chirho]);
    let proxy_chirho = applied_chirho(arena_chirho, "Proxy#", &[raw_chirho]);
    assert_ne!(lifted_chirho, unlifted_chirho);
    assert_eq!(
        arena_chirho.kind_chirho(lifted_chirho).unwrap(),
        arena_chirho.kind_chirho(unlifted_chirho).unwrap()
    );
    assert_eq!(
        arena_chirho.kind_chirho(state_chirho).unwrap(),
        arena_chirho.kind_chirho(proxy_chirho).unwrap()
    );
    for name_chirho in ["Array#", "State#", "StablePtr#", "Int#"] {
        let arg_chirho = if name_chirho == "Int#" {
            int_chirho
        } else {
            raw_chirho
        };
        kind_mismatch_chirho(
            arena_chirho
                .primitive_application_chirho(key_chirho(name_chirho).unwrap(), &[arg_chirho]),
        );
    }
    kind_mismatch_chirho(arena_chirho.primitive_application_chirho(
        key_chirho("MutableArray#").unwrap(),
        &[raw_chirho, int_chirho],
    ));
    kind_mismatch_chirho(arena_chirho.list_chirho(word_chirho));
    let io_chirho = arena_chirho.con_chirho(TyConChirho::IOChirho).unwrap();
    let bad_io_chirho = arena_chirho
        .intern_chirho(TyNodeChirho::AppChirho(io_chirho, raw_chirho))
        .unwrap();
    kind_mismatch_chirho(arena_chirho.kind_chirho(bad_io_chirho));
    let pair_chirho = arena_chirho
        .unboxed_tuple_chirho(&[raw_chirho, raw_chirho])
        .unwrap();
    let other_chirho = arena_chirho
        .unboxed_tuple_chirho(&[state_chirho, raw_chirho])
        .unwrap();
    assert_ne!(
        arena_chirho.kind_chirho(pair_chirho).unwrap(),
        arena_chirho.kind_chirho(other_chirho).unwrap()
    );
    for result_chirho in [raw_chirho, pair_chirho] {
        let arrow_chirho = arena_chirho
            .primitive_arrow_chirho(None, raw_chirho, result_chirho)
            .unwrap();
        assert_eq!(
            arena_chirho.kind_chirho(arrow_chirho).unwrap(),
            arena_chirho.kind_chirho(int_chirho).unwrap()
        );
    }
}

#[test]
fn the_machine_representation_does_not_establish_type_equality_chirho() {
    let arena_chirho = &mut TypeArenaChirho::new_chirho(4096);
    let char_chirho = applied_chirho(arena_chirho, "Char#", &[]);
    let word_chirho = applied_chirho(arena_chirho, "Word#", &[]);
    let int_chirho = applied_chirho(arena_chirho, "Int#", &[]);
    assert_ne!(char_chirho, word_chirho);
    assert_eq!(
        arena_chirho.kind_chirho(char_chirho).unwrap(),
        arena_chirho.kind_chirho(word_chirho).unwrap()
    );
    assert_ne!(
        arena_chirho.kind_chirho(word_chirho).unwrap(),
        arena_chirho.kind_chirho(int_chirho).unwrap()
    );
    let other_chirho = &mut TypeArenaChirho::new_chirho(4096);
    assert_eq!(
        other_chirho
            .primitive_application_chirho(key_chirho("Array#").unwrap(), &[word_chirho])
            .unwrap_err()
            .kind_chirho,
        TcErrorKindChirho::InvalidReferenceChirho
    );
}

fn scheme_chirho(arena_chirho: &mut TypeArenaChirho, name_chirho: &str) -> SchemeChirho {
    let original_chirho = OriginalNameChirho {
        unit_chirho: UnitIdentityChirho::CompilerChirho,
        module_chirho: PRIM_MODULE_CHIRHO.into(),
        namespace_chirho: NamespaceChirho::ValueChirho,
        occurrence_chirho: name_chirho.into(),
    };
    let CheckedPrimitiveChirho::ValueChirho { scheme_chirho, .. } =
        check_chirho(arena_chirho, &original_chirho).unwrap()
    else {
        panic!("expected primitive value")
    };
    scheme_chirho
}

#[test]
fn each_use_instantiates_its_own_dependent_kinds_and_obligations_chirho() {
    let arena_chirho = &mut TypeArenaChirho::new_chirho(4096);
    for name_chirho in ["coerce", "newArray#", "proxy#", "rightSection"] {
        let scheme_chirho = scheme_chirho(arena_chirho, name_chirho);
        let mut previous_chirho = scheme_chirho.quantified_chirho.clone();
        for _use_chirho in 0..2 {
            let (body_chirho, vars_chirho, context_chirho) =
                arena_chirho.instantiate_chirho(&scheme_chirho, 1).unwrap();
            assert_ne!(vars_chirho, previous_chirho);
            arena_chirho.kind_chirho(body_chirho).unwrap();
            let image_chirho = match name_chirho {
                "coerce" => {
                    assert_eq!(context_chirho.len(), 1);
                    let constraint_chirho = arena_chirho
                        .con_chirho(TyConChirho::ConstraintChirho)
                        .unwrap();
                    arena_chirho
                        .require_kind_chirho(context_chirho[0], constraint_chirho)
                        .unwrap();
                    arena_chirho.type_at_chirho(vars_chirho[0]).unwrap()
                }
                "newArray#" => {
                    let boxed_chirho = arena_chirho
                        .spine_chirho(PrimitiveHeadChirho::BoxedRepChirho, &vars_chirho[..1])
                        .unwrap();
                    arena_chirho.type_at_chirho(boxed_chirho).unwrap()
                }
                "proxy#" => vars_chirho[0],
                _ => {
                    let expected_chirho = arena_chirho.type_at_chirho(vars_chirho[0]).unwrap();
                    assert_eq!(
                        arena_chirho.kind_chirho(vars_chirho[5]).unwrap(),
                        expected_chirho
                    );
                    previous_chirho = vars_chirho;
                    continue;
                }
            };
            assert_eq!(
                arena_chirho.kind_chirho(vars_chirho[1]).unwrap(),
                image_chirho
            );
            previous_chirho = vars_chirho;
        }
    }
}

#[test]
fn sharing_and_exhaustion_in_nested_representations_chirho() {
    let arena_chirho = &mut TypeArenaChirho::new_chirho(4096);
    let input_chirho = applied_chirho(arena_chirho, "Int#", &[]);
    let mut node_chirho = input_chirho;
    // The represented tree has over a billion leaves, the arena a small DAG.
    for _level_chirho in 0..30 {
        node_chirho = arena_chirho
            .unboxed_tuple_chirho(&[node_chirho, node_chirho])
            .unwrap();
    }
    arena_chirho.kind_chirho(node_chirho).unwrap();
    // Construct an excessively deep query by interning the unchecked spine
    // as a type-substitution pass would. It must stop before host recursion.
    let state_head_chirho = arena_chirho
        .primitive_atom_chirho(PrimitiveHeadChirho::NamedChirho(
            key_chirho("State#").unwrap(),
        ))
        .unwrap();
    let mut too_deep_chirho = input_chirho;
    for _level_chirho in 0..256 {
        too_deep_chirho = arena_chirho
            .intern_chirho(TyNodeChirho::AppChirho(state_head_chirho, too_deep_chirho))
            .unwrap();
    }
    assert_eq!(
        arena_chirho
            .kind_chirho(too_deep_chirho)
            .unwrap_err()
            .kind_chirho,
        TcErrorKindChirho::ResourceChirho
    );
    assert!(arena_chirho.kind_chirho(node_chirho).is_ok());
}

#[test]
fn value_and_representation_commit_or_roll_back_together_chirho() {
    use crate::{EqualityChirho, SolverChirho};
    for bad_result_chirho in [false, true] {
        let mut solver_chirho = SolverChirho::new_chirho(4096);
        let scope_chirho = solver_chirho.root_chirho();
        let arena_chirho = &mut solver_chirho.arena_chirho;
        let runtime_chirho = arena_chirho
            .primitive_atom_chirho(PrimitiveHeadChirho::RuntimeRepChirho)
            .unwrap();
        let rep_chirho = arena_chirho.fresh_meta_chirho(0, runtime_chirho).unwrap();
        let kind_chirho = arena_chirho.type_at_chirho(rep_chirho).unwrap();
        let alpha_chirho = arena_chirho.fresh_meta_chirho(0, kind_chirho).unwrap();
        let int_chirho = applied_chirho(arena_chirho, "Int#", &[]);
        let bytes_chirho = applied_chirho(arena_chirho, "ByteArray#", &[]);
        let other_chirho = if bad_result_chirho {
            bytes_chirho
        } else {
            int_chirho
        };
        let left_chirho = arena_chirho
            .primitive_arrow_chirho(None, alpha_chirho, int_chirho)
            .unwrap();
        let right_chirho = arena_chirho
            .primitive_arrow_chirho(None, bytes_chirho, other_chirho)
            .unwrap();
        let bytes_kind_chirho = arena_chirho.kind_chirho(bytes_chirho).unwrap();
        let bytes_rep_chirho = arena_chirho
            .representation_of_kind_chirho(bytes_kind_chirho)
            .unwrap();
        solver_chirho.want_chirho(EqualityChirho {
            left_chirho,
            right_chirho,
            scope_chirho,
            span_chirho: haskelujah_span_chirho::SpanChirho::DUMMY_CHIRHO,
        });
        let result_chirho = solver_chirho.solve_chirho();
        assert_eq!(result_chirho.is_err(), bad_result_chirho);
        let resolve_chirho = |ty_chirho| {
            solver_chirho
                .arena_chirho
                .resolve_chirho(ty_chirho)
                .unwrap()
        };
        assert_eq!(
            resolve_chirho(alpha_chirho),
            if bad_result_chirho {
                alpha_chirho
            } else {
                bytes_chirho
            }
        );
        assert_eq!(
            resolve_chirho(rep_chirho),
            if bad_result_chirho {
                rep_chirho
            } else {
                bytes_rep_chirho
            }
        );
    }
}

#[test]
fn concrete_representation_mismatch_never_publishes_an_image_chirho() {
    use crate::{EqualityChirho, SolverChirho};
    let mut solver_chirho = SolverChirho::new_chirho(4096);
    let arena_chirho = &mut solver_chirho.arena_chirho;
    let type_chirho = arena_chirho.con_chirho(TyConChirho::TypeChirho).unwrap();
    let lifted_chirho = arena_chirho.fresh_meta_chirho(0, type_chirho).unwrap();
    let int_chirho = applied_chirho(arena_chirho, "Int#", &[]);
    solver_chirho.want_chirho(EqualityChirho {
        left_chirho: lifted_chirho,
        right_chirho: int_chirho,
        scope_chirho: solver_chirho.root_chirho(),
        span_chirho: haskelujah_span_chirho::SpanChirho::DUMMY_CHIRHO,
    });
    assert!(solver_chirho.solve_chirho().is_err());
    assert_eq!(
        solver_chirho
            .arena_chirho
            .resolve_chirho(lifted_chirho)
            .unwrap(),
        lifted_chirho
    );
}
