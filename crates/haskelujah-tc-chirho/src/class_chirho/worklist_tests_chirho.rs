// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! A stuck Wanted is examined again only when what it depends on changes, and the
//! evidence it then receives is what one rescan in creation order would have chosen.

use super::evidence_tests_chirho::{register_list_instance_chirho, solver_with_class_chirho};
use super::*;

fn flexible_chirho(solver_chirho: &mut SolverChirho) -> TyChirho {
    let type_chirho = solver_chirho
        .arena_chirho
        .con_chirho(crate::TyConChirho::TypeChirho)
        .unwrap();
    solver_chirho
        .arena_chirho
        .fresh_meta_chirho(0, type_chirho)
        .unwrap()
}

fn want_class_chirho(
    solver_chirho: &mut SolverChirho,
    scope_chirho: ScopeIdChirho,
    argument_chirho: TyChirho,
) -> EvVarChirho {
    let predicate_chirho = solver_chirho
        .predicate_chirho(NameIdChirho(1), argument_chirho)
        .unwrap();
    solver_chirho
        .want_dictionary_chirho(scope_chirho, predicate_chirho, SpanChirho::DUMMY_CHIRHO)
        .unwrap()
}

fn unify_chirho(solver_chirho: &mut SolverChirho, left_chirho: TyChirho, right_chirho: TyChirho) {
    let scope_chirho = solver_chirho.root_chirho();
    solver_chirho.want_chirho(EqualityChirho {
        left_chirho,
        right_chirho,
        scope_chirho,
        span_chirho: SpanChirho::DUMMY_CHIRHO,
    });
    solver_chirho.solve_chirho().unwrap();
}

#[test]
fn a_stuck_wanted_is_examined_again_only_after_its_meta_is_filled_chirho() {
    let (mut solver_chirho, bool_predicate_chirho) = solver_with_class_chirho(2000);
    let root_chirho = solver_chirho.root_chirho();
    let variable_chirho = flexible_chirho(&mut solver_chirho);
    let wanted_chirho = want_class_chirho(&mut solver_chirho, root_chirho, variable_chirho);
    for _pass_chirho in 0..5 {
        solver_chirho.solve_dictionaries_chirho().unwrap();
    }
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 1);
    // A Given for another argument does not concern it.
    let given_chirho = solver_chirho
        .given_dictionary_chirho(root_chirho, bool_predicate_chirho)
        .unwrap();
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 1);
    assert_eq!(
        solver_chirho
            .unresolved_dictionaries_chirho()
            .unwrap()
            .len(),
        1
    );
    let bool_chirho = solver_chirho
        .arena_chirho
        .con_chirho(crate::TyConChirho::BoolChirho)
        .unwrap();
    unify_chirho(&mut solver_chirho, variable_chirho, bool_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 2);
    assert_eq!(
        solver_chirho.evidence_term_chirho(wanted_chirho).unwrap(),
        Some(&EvTermChirho::VariableChirho(given_chirho))
    );
    assert!(
        solver_chirho
            .unresolved_dictionaries_chirho()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_new_given_wakes_only_the_wanteds_for_its_argument_chirho() {
    let (mut solver_chirho, _) = solver_with_class_chirho(2000);
    let scope_chirho = solver_chirho
        .implication_kind_chirho(
            solver_chirho.root_chirho(),
            false,
            ScopeKindChirho::SignatureChirho,
        )
        .unwrap();
    let type_chirho = solver_chirho
        .arena_chirho
        .con_chirho(crate::TyConChirho::TypeChirho)
        .unwrap();
    let first_chirho = solver_chirho
        .signature_variable_chirho(scope_chirho, NameIdChirho(20), type_chirho)
        .unwrap();
    let second_chirho = solver_chirho
        .signature_variable_chirho(scope_chirho, NameIdChirho(21), type_chirho)
        .unwrap();
    let first_wanted_chirho = want_class_chirho(&mut solver_chirho, scope_chirho, first_chirho);
    let second_wanted_chirho = want_class_chirho(&mut solver_chirho, scope_chirho, second_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 2);
    let predicate_chirho = solver_chirho
        .predicate_chirho(NameIdChirho(1), first_chirho)
        .unwrap();
    let given_chirho = solver_chirho
        .given_dictionary_chirho(scope_chirho, predicate_chirho)
        .unwrap();
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 3);
    assert_eq!(
        solver_chirho
            .evidence_term_chirho(first_wanted_chirho)
            .unwrap(),
        Some(&EvTermChirho::VariableChirho(given_chirho))
    );
    assert!(
        solver_chirho
            .evidence_term_chirho(second_wanted_chirho)
            .unwrap()
            .is_none()
    );
}

#[test]
fn unified_twins_share_the_earlier_wanted_whichever_meta_was_filled_chirho() {
    for flipped_chirho in [false, true] {
        let (mut solver_chirho, _) = solver_with_class_chirho(2000);
        let root_chirho = solver_chirho.root_chirho();
        let first_chirho = flexible_chirho(&mut solver_chirho);
        let second_chirho = flexible_chirho(&mut solver_chirho);
        let first_wanted_chirho = want_class_chirho(&mut solver_chirho, root_chirho, first_chirho);
        let second_wanted_chirho =
            want_class_chirho(&mut solver_chirho, root_chirho, second_chirho);
        solver_chirho.solve_dictionaries_chirho().unwrap();
        assert_eq!(
            solver_chirho
                .unresolved_dictionaries_chirho()
                .unwrap()
                .len(),
            2
        );
        if flipped_chirho {
            unify_chirho(&mut solver_chirho, second_chirho, first_chirho);
        } else {
            unify_chirho(&mut solver_chirho, first_chirho, second_chirho);
        }
        solver_chirho.solve_dictionaries_chirho().unwrap();
        // Only the Wanted that mentions the filled meta is examined again.
        assert_eq!(solver_chirho.dictionary_examinations_chirho(), 3);
        assert_eq!(
            solver_chirho
                .evidence_term_chirho(second_wanted_chirho)
                .unwrap(),
            Some(&EvTermChirho::VariableChirho(first_wanted_chirho))
        );
        let unresolved_chirho = solver_chirho.unresolved_dictionaries_chirho().unwrap();
        assert_eq!(unresolved_chirho.len(), 1);
        assert_eq!(unresolved_chirho[0].evidence_chirho, first_wanted_chirho);
    }
}

#[test]
fn a_registered_instance_wakes_a_stuck_wanted_and_its_subgoal_meets_the_given_chirho() {
    let (mut solver_chirho, bool_predicate_chirho) = solver_with_class_chirho(4000);
    let root_chirho = solver_chirho.root_chirho();
    let given_chirho = solver_chirho
        .given_dictionary_chirho(root_chirho, bool_predicate_chirho)
        .unwrap();
    let bool_chirho = solver_chirho
        .arena_chirho
        .con_chirho(crate::TyConChirho::BoolChirho)
        .unwrap();
    let list_chirho = solver_chirho.arena_chirho.list_chirho(bool_chirho).unwrap();
    let wanted_chirho = want_class_chirho(&mut solver_chirho, root_chirho, list_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 1);
    assert!(
        solver_chirho
            .evidence_term_chirho(wanted_chirho)
            .unwrap()
            .is_none()
    );
    let instance_chirho = register_list_instance_chirho(&mut solver_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    // The Wanted again, then the instance's one context subgoal.
    assert_eq!(solver_chirho.dictionary_examinations_chirho(), 3);
    let Some(EvTermChirho::InstanceChirho {
        instance_chirho: selected_chirho,
        dictionary_arguments_chirho,
        ..
    }) = solver_chirho.evidence_term_chirho(wanted_chirho).unwrap()
    else {
        panic!("the woken Wanted was not solved from the instance");
    };
    assert_eq!(*selected_chirho, instance_chirho);
    assert_eq!(
        solver_chirho
            .evidence_term_chirho(dictionary_arguments_chirho[0])
            .unwrap(),
        Some(&EvTermChirho::VariableChirho(given_chirho))
    );
}

#[test]
fn an_unstable_given_that_becomes_exact_wakes_a_wanted_parked_before_it_chirho() {
    let (mut solver_chirho, _) = solver_with_class_chirho(2000);
    let root_chirho = solver_chirho.root_chirho();
    let bool_chirho = solver_chirho
        .arena_chirho
        .con_chirho(crate::TyConChirho::BoolChirho)
        .unwrap();
    let wanted_chirho = want_class_chirho(&mut solver_chirho, root_chirho, bool_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    let variable_chirho = flexible_chirho(&mut solver_chirho);
    let predicate_chirho = solver_chirho
        .predicate_chirho(NameIdChirho(1), variable_chirho)
        .unwrap();
    let given_chirho = solver_chirho
        .given_dictionary_chirho(root_chirho, predicate_chirho)
        .unwrap();
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert!(
        solver_chirho
            .evidence_term_chirho(wanted_chirho)
            .unwrap()
            .is_none()
    );
    unify_chirho(&mut solver_chirho, variable_chirho, bool_chirho);
    solver_chirho.solve_dictionaries_chirho().unwrap();
    assert_eq!(
        solver_chirho.evidence_term_chirho(wanted_chirho).unwrap(),
        Some(&EvTermChirho::VariableChirho(given_chirho))
    );
}

#[test]
fn candidates_see_only_wanteds_created_since_their_scope_opened_chirho() {
    let (mut solver_chirho, _) = solver_with_class_chirho(4000);
    let root_chirho = solver_chirho.root_chirho();
    let outside_chirho = flexible_chirho(&mut solver_chirho);
    want_class_chirho(&mut solver_chirho, root_chirho, outside_chirho);
    let group_chirho = solver_chirho
        .implication_chirho(root_chirho, false)
        .unwrap();
    let inside_chirho = flexible_chirho(&mut solver_chirho);
    want_class_chirho(&mut solver_chirho, group_chirho, inside_chirho);
    let inside_predicate_chirho = solver_chirho
        .predicate_chirho(NameIdChirho(1), inside_chirho)
        .unwrap();
    // Before any solving, and again once both Wanteds are parked.
    for _pass_chirho in 0..2 {
        assert_eq!(
            solver_chirho
                .dictionary_candidates_chirho(group_chirho)
                .unwrap(),
            vec![inside_predicate_chirho]
        );
        solver_chirho.solve_dictionaries_chirho().unwrap();
    }
    assert_eq!(
        solver_chirho
            .dictionary_candidates_chirho(root_chirho)
            .unwrap()
            .len(),
        2
    );
}
