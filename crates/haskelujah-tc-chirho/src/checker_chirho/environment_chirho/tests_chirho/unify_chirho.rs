// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Matching and unification, on types small enough to see the answer.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::families_chirho::{library_ty_con_chirho, ty_var_chirho};
use crate::checker_chirho::environment_chirho::*;
use crate::checker_chirho::things_chirho::TyConKeyChirho;
use crate::checker_chirho::things_chirho::builtin_chirho::{
    lifted_type_kind_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::*;

struct TypesChirho {
    int_chirho: TypeChirho,
    a_chirho: TypeChirho,
    b_chirho: TypeChirho,
    f_chirho: TypeChirho,
}

fn types_chirho() -> TypesChirho {
    let type_chirho = lifted_type_kind_chirho();
    TypesChirho {
        int_chirho: ty_con_ty_chirho(TyConKeyChirho::IntKeyChirho),
        a_chirho: ty_var_chirho("a", type_chirho),
        b_chirho: ty_var_chirho("b", type_chirho),
        f_chirho: ty_var_chirho("f", mk_vis_fun_ty_many_chirho(type_chirho, type_chirho)),
    }
}

fn list_chirho(element_chirho: TypeChirho) -> TypeChirho {
    mk_ty_con_app_chirho(
        ty_con_chirho(TyConKeyChirho::ListKeyChirho),
        &[element_chirho],
    )
}

fn result_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> UnifyResultChirho {
    tc_unify_tys_fg_chirho(
        &always_bind_fam_chirho,
        &always_bind_tv_chirho,
        &[left_chirho],
        &[right_chirho],
    )
}

#[track_caller]
fn unified_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho, both_chirho: TypeChirho) {
    let UnifyResultChirho::UnifiableChirho(subst_chirho) = result_chirho(left_chirho, right_chirho)
    else {
        panic!("{left_chirho:?} and {right_chirho:?} do not unify");
    };
    for side_chirho in [left_chirho, right_chirho] {
        let made_chirho = subst_chirho.subst_ty_add_in_scope_chirho(side_chirho);
        assert!(eq_type_chirho(made_chirho, both_chirho), "{made_chirho:?}");
    }
}

#[test]
fn a_match_replaces_only_variables_of_the_pattern_chirho() {
    let TypesChirho {
        int_chirho,
        a_chirho,
        b_chirho,
        f_chirho,
    } = types_chirho();
    let subst_chirho = tc_match_ty_chirho(list_chirho(a_chirho), list_chirho(int_chirho)).unwrap();
    assert!(eq_type_chirho(
        subst_chirho.subst_ty_chirho(a_chirho),
        int_chirho
    ));
    // `f a` is any application.
    let subst_chirho =
        tc_match_ty_chirho(mk_app_ty_chirho(f_chirho, a_chirho), list_chirho(b_chirho)).unwrap();
    assert!(eq_type_chirho(
        subst_chirho.subst_ty_chirho(a_chirho),
        b_chirho
    ));
    assert!(tc_match_ty_chirho(list_chirho(int_chirho), list_chirho(a_chirho)).is_none());
    // One variable is one type.
    assert!(tc_match_tys_chirho(&[a_chirho, a_chirho], &[int_chirho, b_chirho]).is_none());
    // For types whose kinds may differ, the kinds are matched too.
    assert!(tc_match_ty_ki_chirho(f_chirho, int_chirho).is_none());
}

#[test]
fn a_function_is_an_application_too_chirho() {
    let TypesChirho {
        int_chirho,
        a_chirho,
        f_chirho,
        ..
    } = types_chirho();
    let function_chirho = mk_vis_fun_ty_many_chirho(a_chirho, int_chirho);
    let subst_chirho =
        tc_match_ty_chirho(mk_app_ty_chirho(f_chirho, a_chirho), function_chirho).unwrap();
    let head_chirho = subst_chirho.subst_ty_chirho(f_chirho);
    assert!(eq_type_chirho(
        mk_app_ty_chirho(head_chirho, int_chirho),
        function_chirho
    ));
}

#[test]
fn unification_replaces_the_variables_of_both_sides_chirho() {
    let TypesChirho {
        int_chirho,
        a_chirho,
        b_chirho,
        f_chirho,
    } = types_chirho();
    unified_chirho(
        mk_vis_fun_ty_many_chirho(a_chirho, int_chirho),
        mk_vis_fun_ty_many_chirho(list_chirho(b_chirho), b_chirho),
        mk_vis_fun_ty_many_chirho(list_chirho(int_chirho), int_chirho),
    );
    unified_chirho(
        mk_app_ty_chirho(f_chirho, int_chirho),
        list_chirho(a_chirho),
        list_chirho(int_chirho),
    );
}

#[test]
fn types_are_apart_or_only_maybe_chirho() {
    let TypesChirho {
        int_chirho,
        a_chirho,
        ..
    } = types_chirho();
    let bool_chirho = ty_con_ty_chirho(TyConKeyChirho::BoolKeyChirho);
    assert!(matches!(
        result_chirho(list_chirho(int_chirho), list_chirho(bool_chirho)),
        UnifyResultChirho::SurelyApartChirho
    ));
    // `a ~ [a]` has a solution only if a family makes one.
    assert!(matches!(
        result_chirho(a_chirho, list_chirho(a_chirho)),
        UnifyResultChirho::MaybeApartChirho(MaybeApartReasonChirho::InfiniteChirho, _)
    ));
    // What a family gives is not known, but it is the same in both places.
    let family_chirho = library_ty_con_chirho("GHC.Internal.Data.Type.Bool", "Not");
    let true_chirho = ty_con_ty_chirho(TyConKeyChirho::TrueKeyChirho);
    let false_chirho = ty_con_ty_chirho(TyConKeyChirho::FalseKeyChirho);
    let stuck_chirho = mk_ty_con_app_chirho(family_chirho, &[ty_var_chirho("x", bool_chirho)]);
    assert!(matches!(
        result_chirho(stuck_chirho, true_chirho),
        UnifyResultChirho::MaybeApartChirho(MaybeApartReasonChirho::TypeFamilyChirho, _)
    ));
    assert!(matches!(
        tc_unify_tys_fg_chirho(
            &always_bind_fam_chirho,
            &always_bind_tv_chirho,
            &[stuck_chirho, stuck_chirho],
            &[true_chirho, false_chirho],
        ),
        UnifyResultChirho::SurelyApartChirho
    ));
}

/// `forall x. x -> a` does not match with `a` as the bound variable.
#[test]
fn a_bound_variable_stays_inside_chirho() {
    let TypesChirho {
        int_chirho,
        a_chirho,
        ..
    } = types_chirho();
    let for_all_chirho = |body_chirho: &dyn Fn(TypeChirho) -> TypeChirho| {
        let bound_chirho = ty_var_chirho("x", lifted_type_kind_chirho());
        let var_chirho = get_ty_var_maybe_chirho(bound_chirho).unwrap();
        mk_spec_for_all_tys_chirho(&[var_chirho], body_chirho(bound_chirho))
    };
    let pattern_chirho =
        for_all_chirho(&|bound_chirho| mk_vis_fun_ty_many_chirho(bound_chirho, a_chirho));
    let escaping_chirho =
        for_all_chirho(&|bound_chirho| mk_vis_fun_ty_many_chirho(bound_chirho, bound_chirho));
    let closed_chirho =
        for_all_chirho(&|bound_chirho| mk_vis_fun_ty_many_chirho(bound_chirho, int_chirho));
    assert!(tc_match_ty_chirho(pattern_chirho, escaping_chirho).is_none());
    let subst_chirho = tc_match_ty_chirho(pattern_chirho, closed_chirho).unwrap();
    assert!(eq_type_chirho(
        subst_chirho.subst_ty_chirho(a_chirho),
        int_chirho
    ));
}
