// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The kind of a type, and what kinds say: representation, levity, type or constraint.
//! From `compiler/GHC/Core/Type.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::fvs_chirho::{FvChirho, occ_check_expand_chirho, ty_co_vars_of_type_chirho};
use super::lifted_type_or_constraint_kind_chirho;
use super::rep_chirho::{
    KindChirho, MultChirho, TyLitChirho, TypeChirho, TypeFlagsChirho, TypeNodeChirho,
};
use super::sets_chirho::TyVarSetChirho;
use super::split_chirho::{
    pi_result_tys_chirho, split_for_all_ty_vars_chirho, split_ty_con_app_maybe_chirho,
    ty_con_app_ty_con_maybe_chirho,
};
use super::var_chirho::{ForAllTyFlagChirho, TypeOrConstraintChirho};
use super::view_chirho::{
    core_full_view_chirho, core_view_chirho, expand_syn_ty_con_app_maybe_chirho,
    is_nullary_ty_con_key_app_chirho, is_ty_con_key_app_maybe_chirho,
};
use crate::checker_chirho::things_chirho::{
    LevityChirho, TyConBndrVisChirho, TyConChirho, TyConKeyChirho, builtin_chirho,
    mk_ty_con_kind_chirho,
};

/// `typeKind`. A node keeps its kind once somebody asked.
pub fn type_kind_chirho(type_chirho: TypeChirho) -> KindChirho {
    *type_chirho
        .kind_cell_chirho()
        .get_or_init(|| match type_chirho.node_chirho() {
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                pi_result_tys_chirho(con_chirho.ty_con_kind_chirho(), arguments_chirho)
            }
            TypeNodeChirho::LitTyChirho(literal_chirho) => type_literal_kind_chirho(literal_chirho),
            TypeNodeChirho::FunTyChirho { ft_af_chirho, .. } => {
                lifted_type_or_constraint_kind_chirho(ft_af_chirho.result_chirho())
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) => var_chirho.kind_chirho(),
            TypeNodeChirho::AppTyChirho(..) => {
                let mut arguments_chirho = Vec::new();
                let mut function_chirho = type_chirho;
                while let TypeNodeChirho::AppTyChirho(inner_chirho, argument_chirho) =
                    function_chirho.node_chirho()
                {
                    arguments_chirho.push(argument_chirho);
                    function_chirho = inner_chirho;
                }
                arguments_chirho.reverse();
                pi_result_tys_chirho(type_kind_chirho(function_chirho), &arguments_chirho)
            }
            TypeNodeChirho::ForAllTyChirho(..) => {
                let (vars_chirho, body_chirho) = split_for_all_ty_vars_chirho(type_chirho);
                let kind_chirho = type_kind_chirho(body_chirho);
                occ_check_expand_chirho(&vars_chirho, kind_chirho).unwrap_or_else(|| {
                    panic!("typeKind: {type_chirho:?} binds a variable of its kind {kind_chirho:?}")
                })
            }
        })
}

/// `typeLiteralKind`.
fn type_literal_kind_chirho(literal_chirho: TyLitChirho) -> KindChirho {
    builtin_chirho::ty_con_ty_chirho(match literal_chirho {
        TyLitChirho::NumTyLitChirho(_) => TyConKeyChirho::NaturalKeyChirho,
        TyLitChirho::StrTyLitChirho(_) => TyConKeyChirho::SymbolKeyChirho,
        TyLitChirho::CharTyLitChirho(_) => TyConKeyChirho::CharKeyChirho,
    })
}

/// `sORTKind_maybe`: a kind that is `TYPE r` or `CONSTRAINT r`, with `r`.
pub fn sort_kind_maybe_chirho(
    kind_chirho: KindChirho,
) -> Option<(TypeOrConstraintChirho, TypeChirho)> {
    let TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) = kind_chirho.node_chirho()
    else {
        return None;
    };
    let lifted_chirho = |sort_chirho| Some((sort_chirho, builtin_chirho::lifted_rep_ty_chirho()));
    let with_rep_chirho = |sort_chirho| Some((sort_chirho, arguments_chirho.first().copied()?));
    match con_chirho.key_chirho() {
        Some(TyConKeyChirho::LiftedTypeKindKeyChirho) => {
            lifted_chirho(TypeOrConstraintChirho::TypeLikeChirho)
        }
        Some(TyConKeyChirho::ConstraintKindKeyChirho) => {
            lifted_chirho(TypeOrConstraintChirho::ConstraintLikeChirho)
        }
        Some(TyConKeyChirho::TypePrimKeyChirho) => {
            with_rep_chirho(TypeOrConstraintChirho::TypeLikeChirho)
        }
        Some(TyConKeyChirho::ConstraintPrimKeyChirho) => {
            with_rep_chirho(TypeOrConstraintChirho::ConstraintLikeChirho)
        }
        _ => sort_kind_maybe_chirho(expand_syn_ty_con_app_maybe_chirho(
            con_chirho,
            arguments_chirho,
        )?),
    }
}

/// `typeTypeOrConstraint`.
///
/// # Panics
///
/// If the type's kind is neither `TYPE r` nor `CONSTRAINT r`.
pub fn type_type_or_constraint_chirho(type_chirho: TypeChirho) -> TypeOrConstraintChirho {
    let type_chirho = core_full_view_chirho(type_chirho);
    if let TypeNodeChirho::FunTyChirho { ft_af_chirho, .. } = type_chirho.node_chirho() {
        return ft_af_chirho.result_chirho();
    }
    let kind_chirho = type_kind_chirho(type_chirho);
    match sort_kind_maybe_chirho(kind_chirho) {
        Some((sort_chirho, _)) => sort_chirho,
        None => panic!("typeOrConstraint: {type_chirho:?} :: {kind_chirho:?}"),
    }
}

/// `isTYPEorCONSTRAINT`.
pub fn is_type_or_constraint_chirho(kind_chirho: KindChirho) -> bool {
    sort_kind_maybe_chirho(kind_chirho).is_some()
}

fn is_sort_chirho(
    kind_chirho: KindChirho,
    wanted_chirho: TypeOrConstraintChirho,
    rep_ok_chirho: impl FnOnce(TypeChirho) -> bool,
) -> bool {
    sort_kind_maybe_chirho(kind_chirho).is_some_and(|(sort_chirho, rep_chirho)| {
        sort_chirho == wanted_chirho && rep_ok_chirho(rep_chirho)
    })
}

/// `isConstraintLikeKind`: `CONSTRAINT r` for any `r`.
pub fn is_constraint_like_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_sort_chirho(
        kind_chirho,
        TypeOrConstraintChirho::ConstraintLikeChirho,
        |_| true,
    )
}

/// `isConstraintKind`.
pub fn is_constraint_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_sort_chirho(
        kind_chirho,
        TypeOrConstraintChirho::ConstraintLikeChirho,
        is_lifted_runtime_rep_chirho,
    )
}

/// `isTypeLikeKind`: `TYPE r` for any `r`.
pub fn is_type_like_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_sort_chirho(kind_chirho, TypeOrConstraintChirho::TypeLikeChirho, |_| {
        true
    })
}

/// `tcIsLiftedTypeKind`: `Type`, not `Constraint`.
pub fn tc_is_lifted_type_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_sort_chirho(
        kind_chirho,
        TypeOrConstraintChirho::TypeLikeChirho,
        is_lifted_runtime_rep_chirho,
    )
}

/// `tcIsBoxedTypeKind`.
pub fn tc_is_boxed_type_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_sort_chirho(
        kind_chirho,
        TypeOrConstraintChirho::TypeLikeChirho,
        is_boxed_runtime_rep_chirho,
    )
}

/// `returnsConstraintKind`.
pub fn returns_constraint_kind_chirho(kind_chirho: KindChirho) -> bool {
    if let Some(kind_chirho) = core_view_chirho(kind_chirho) {
        return returns_constraint_kind_chirho(kind_chirho);
    }
    match kind_chirho.node_chirho() {
        TypeNodeChirho::ForAllTyChirho(_, body_chirho) => {
            returns_constraint_kind_chirho(body_chirho)
        }
        TypeNodeChirho::FunTyChirho { ft_res_chirho, .. } => {
            returns_constraint_kind_chirho(ft_res_chirho)
        }
        _ => is_constraint_like_kind_chirho(kind_chirho),
    }
}

/// `kindRep_maybe`.
pub fn kind_rep_maybe_chirho(kind_chirho: KindChirho) -> Option<TypeChirho> {
    sort_kind_maybe_chirho(kind_chirho).map(|(_, rep_chirho)| rep_chirho)
}

/// `kindRep`.
///
/// # Panics
///
/// If the kind is neither `TYPE r` nor `CONSTRAINT r`.
pub fn kind_rep_chirho(kind_chirho: KindChirho) -> TypeChirho {
    kind_rep_maybe_chirho(kind_chirho).unwrap_or_else(|| panic!("kindRep: {kind_chirho:?}"))
}

/// `isLiftedTypeKind`: also `Constraint`.
pub fn is_lifted_type_kind_chirho(kind_chirho: KindChirho) -> bool {
    kind_rep_maybe_chirho(kind_chirho).is_some_and(is_lifted_runtime_rep_chirho)
}

/// `isUnliftedTypeKind`.
pub fn is_unlifted_type_kind_chirho(kind_chirho: KindChirho) -> bool {
    kind_rep_maybe_chirho(kind_chirho).is_some_and(is_unlifted_runtime_rep_chirho)
}

/// `pickyIsLiftedTypeKind`: `Type` itself and no other synonym for it.
pub fn picky_is_lifted_type_kind_chirho(kind_chirho: KindChirho) -> bool {
    let key_of_chirho = |type_chirho: TypeChirho| match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            Some((con_chirho.key_chirho()?, arguments_chirho))
        }
        _ => None,
    };
    match key_of_chirho(kind_chirho) {
        Some((TyConKeyChirho::LiftedTypeKindKeyChirho, _)) => true,
        Some((TyConKeyChirho::TypePrimKeyChirho, [rep_chirho])) => match key_of_chirho(*rep_chirho)
        {
            Some((TyConKeyChirho::LiftedRepKeyChirho, _)) => true,
            Some((TyConKeyChirho::BoxedRepKeyChirho, [levity_chirho])) => matches!(
                key_of_chirho(*levity_chirho),
                Some((TyConKeyChirho::LiftedKeyChirho, _))
            ),
            _ => false,
        },
        _ => false,
    }
}

/// `kindBoxedRepLevity_maybe`.
pub fn kind_boxed_rep_levity_maybe_chirho(kind_chirho: KindChirho) -> Option<LevityChirho> {
    let rep_chirho = kind_rep_maybe_chirho(kind_chirho)?;
    levity_type_maybe_chirho(is_boxed_runtime_rep_maybe_chirho(rep_chirho)?)
}

/// `isLiftedRuntimeRep`.
pub fn is_lifted_runtime_rep_chirho(rep_chirho: TypeChirho) -> bool {
    runtime_rep_levity_maybe_chirho(rep_chirho) == Some(LevityChirho::LiftedChirho)
}

/// `isUnliftedRuntimeRep`: known to be unlifted, boxed or not.
pub fn is_unlifted_runtime_rep_chirho(rep_chirho: TypeChirho) -> bool {
    runtime_rep_levity_maybe_chirho(rep_chirho) == Some(LevityChirho::UnliftedChirho)
}

/// `isLevityTy`: the kind `Levity`.
pub fn is_levity_ty_chirho(type_chirho: TypeChirho) -> bool {
    is_nullary_ty_con_key_app_chirho(TyConKeyChirho::LevityKeyChirho, type_chirho)
}

/// `isRuntimeRepTy`: the kind `RuntimeRep`.
pub fn is_runtime_rep_ty_chirho(type_chirho: TypeChirho) -> bool {
    is_nullary_ty_con_key_app_chirho(TyConKeyChirho::RuntimeRepKeyChirho, type_chirho)
}

/// `isMultiplicityTy`: the kind `Multiplicity`.
pub fn is_multiplicity_ty_chirho(type_chirho: TypeChirho) -> bool {
    is_nullary_ty_con_key_app_chirho(TyConKeyChirho::MultiplicityKeyChirho, type_chirho)
}

/// `splitRuntimeRep_maybe`.
pub fn split_runtime_rep_maybe_chirho(
    rep_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    match core_full_view_chirho(rep_chirho).node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho)
            if con_chirho.is_promoted_data_con_chirho() =>
        {
            Some((con_chirho, arguments_chirho))
        }
        _ => None,
    }
}

/// `isBoxedRuntimeRep`.
pub fn is_boxed_runtime_rep_chirho(rep_chirho: TypeChirho) -> bool {
    is_boxed_runtime_rep_maybe_chirho(rep_chirho).is_some()
}

/// `isBoxedRuntimeRep_maybe`: its levity.
pub fn is_boxed_runtime_rep_maybe_chirho(rep_chirho: TypeChirho) -> Option<TypeChirho> {
    match split_runtime_rep_maybe_chirho(rep_chirho)? {
        (con_chirho, [levity_chirho])
            if con_chirho.has_key_chirho(TyConKeyChirho::BoxedRepKeyChirho) =>
        {
            Some(*levity_chirho)
        }
        _ => None,
    }
}

/// `runtimeRepLevity_maybe`.
pub fn runtime_rep_levity_maybe_chirho(rep_chirho: TypeChirho) -> Option<LevityChirho> {
    let (con_chirho, arguments_chirho) = split_runtime_rep_maybe_chirho(rep_chirho)?;
    if !con_chirho.has_key_chirho(TyConKeyChirho::BoxedRepKeyChirho) {
        return Some(LevityChirho::UnliftedChirho);
    }
    match arguments_chirho {
        [levity_chirho] => levity_type_maybe_chirho(*levity_chirho),
        _ => None,
    }
}

/// `levityType_maybe`.
pub fn levity_type_maybe_chirho(levity_chirho: TypeChirho) -> Option<LevityChirho> {
    match core_full_view_chirho(levity_chirho).node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, _) => match con_chirho.key_chirho()? {
            TyConKeyChirho::LiftedKeyChirho => Some(LevityChirho::LiftedChirho),
            TyConKeyChirho::UnliftedKeyChirho => Some(LevityChirho::UnliftedChirho),
            _ => None,
        },
        _ => None,
    }
}

/// `getRuntimeRep_maybe`.
pub fn get_runtime_rep_maybe_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    kind_rep_maybe_chirho(type_kind_chirho(type_chirho))
}

/// `getRuntimeRep`.
///
/// # Panics
///
/// If the type's kind is neither `TYPE r` nor `CONSTRAINT r`.
pub fn get_runtime_rep_chirho(type_chirho: TypeChirho) -> TypeChirho {
    kind_rep_chirho(type_kind_chirho(type_chirho))
}

/// `getLevity_maybe`.
pub fn get_levity_maybe_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    let rep_chirho = get_runtime_rep_maybe_chirho(type_chirho)?;
    match is_ty_con_key_app_maybe_chirho(TyConKeyChirho::BoxedRepKeyChirho, rep_chirho)? {
        [levity_chirho] => Some(*levity_chirho),
        _ => None,
    }
}

/// `typeLevity_maybe`.
pub fn type_levity_maybe_chirho(type_chirho: TypeChirho) -> Option<LevityChirho> {
    runtime_rep_levity_maybe_chirho(get_runtime_rep_chirho(type_chirho))
}

/// `isUnliftedType`.
///
/// # Panics
///
/// If the type's levity is not known.
pub fn is_unlifted_type_chirho(type_chirho: TypeChirho) -> bool {
    match type_levity_maybe_chirho(type_chirho) {
        Some(levity_chirho) => levity_chirho == LevityChirho::UnliftedChirho,
        None => panic!(
            "isUnliftedType: {type_chirho:?} :: {:?}",
            type_kind_chirho(type_chirho)
        ),
    }
}

/// `mightBeLiftedType`.
pub fn might_be_lifted_type_chirho(type_chirho: TypeChirho) -> bool {
    type_levity_maybe_chirho(type_chirho) != Some(LevityChirho::UnliftedChirho)
}

/// `mightBeUnliftedType`.
pub fn might_be_unlifted_type_chirho(type_chirho: TypeChirho) -> bool {
    type_levity_maybe_chirho(type_chirho) != Some(LevityChirho::LiftedChirho)
}

/// `definitelyLiftedType`.
pub fn definitely_lifted_type_chirho(type_chirho: TypeChirho) -> bool {
    !might_be_unlifted_type_chirho(type_chirho)
}

/// `definitelyUnliftedType`.
pub fn definitely_unlifted_type_chirho(type_chirho: TypeChirho) -> bool {
    !might_be_lifted_type_chirho(type_chirho)
}

/// `isBoxedType`.
pub fn is_boxed_type_chirho(type_chirho: TypeChirho) -> bool {
    is_boxed_runtime_rep_chirho(get_runtime_rep_chirho(type_chirho))
}

/// `isRuntimeRepKindedTy`.
pub fn is_runtime_rep_kinded_ty_chirho(type_chirho: TypeChirho) -> bool {
    is_runtime_rep_ty_chirho(type_kind_chirho(type_chirho))
}

/// `dropRuntimeRepArgs`.
pub fn drop_runtime_rep_args_chirho(types_chirho: &[TypeChirho]) -> &[TypeChirho] {
    let reps_chirho = types_chirho
        .iter()
        .take_while(|type_chirho| is_runtime_rep_kinded_ty_chirho(**type_chirho))
        .count();
    &types_chirho[reps_chirho..]
}

fn rep_has_key_chirho(type_chirho: TypeChirho, key_chirho: TyConKeyChirho) -> bool {
    ty_con_app_ty_con_maybe_chirho(get_runtime_rep_chirho(type_chirho))
        .is_some_and(|con_chirho| con_chirho.has_key_chirho(key_chirho))
}

/// `isUnboxedTupleType`.
pub fn is_unboxed_tuple_type_chirho(type_chirho: TypeChirho) -> bool {
    rep_has_key_chirho(type_chirho, TyConKeyChirho::TupleRepKeyChirho)
}

/// `isUnboxedSumType`.
pub fn is_unboxed_sum_type_chirho(type_chirho: TypeChirho) -> bool {
    rep_has_key_chirho(type_chirho, TyConKeyChirho::SumRepKeyChirho)
}

/// `isAlgType`.
pub fn is_alg_type_chirho(type_chirho: TypeChirho) -> bool {
    split_ty_con_app_maybe_chirho(type_chirho)
        .is_some_and(|(con_chirho, _)| con_chirho.is_alg_ty_con_chirho())
}

/// `isPrimitiveType`.
pub fn is_primitive_type_chirho(type_chirho: TypeChirho) -> bool {
    split_ty_con_app_maybe_chirho(type_chirho)
        .is_some_and(|(con_chirho, _)| con_chirho.is_prim_ty_con_chirho())
}

/// `typeHasFixedRuntimeRep`.
pub fn type_has_fixed_runtime_rep_chirho(type_chirho: TypeChirho) -> bool {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, _)
            if con_chirho.tc_has_fixed_runtime_rep_chirho() =>
        {
            true
        }
        TypeNodeChirho::FunTyChirho { .. } | TypeNodeChirho::LitTyChirho(_) => true,
        TypeNodeChirho::ForAllTyChirho(_, body_chirho) => {
            type_has_fixed_runtime_rep_chirho(body_chirho)
        }
        _ => is_fixed_runtime_rep_kind_chirho(type_kind_chirho(type_chirho)),
    }
}

/// `isFixedRuntimeRepKind`: for a kind that is `TYPE r` or `CONSTRAINT r`.
pub fn is_fixed_runtime_rep_kind_chirho(kind_chirho: KindChirho) -> bool {
    is_concrete_type_chirho(kind_chirho)
}

/// `isConcreteType`.
pub fn is_concrete_type_chirho(type_chirho: TypeChirho) -> bool {
    is_concrete_type_with_chirho(&TyVarSetChirho::default(), type_chirho)
}

/// `isConcreteTypeWith`: these variables count as concrete.
pub fn is_concrete_type_with_chirho(
    concrete_chirho: &TyVarSetChirho,
    type_chirho: TypeChirho,
) -> bool {
    let inside_chirho = |part_chirho| is_concrete_type_with_chirho(concrete_chirho, part_chirho);
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => {
            var_chirho.is_concrete_ty_var_chirho() || concrete_chirho.contains_chirho(var_chirho)
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            inside_chirho(function_chirho) && inside_chirho(argument_chirho)
        }
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            if con_chirho.is_forgetful_syn_ty_con_chirho()
                && let Some(type_chirho) =
                    expand_syn_ty_con_app_maybe_chirho(con_chirho, arguments_chirho)
            {
                return inside_chirho(type_chirho);
            }
            con_chirho.is_concrete_ty_con_chirho()
                && arguments_chirho.iter().copied().all(inside_chirho)
        }
        TypeNodeChirho::ForAllTyChirho(..) => false,
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => [
            ft_mult_chirho,
            type_kind_chirho(ft_arg_chirho),
            ft_arg_chirho,
            type_kind_chirho(ft_res_chirho),
            ft_res_chirho,
        ]
        .into_iter()
        .all(inside_chirho),
        TypeNodeChirho::LitTyChirho(_) => true,
    }
}

/// `isTauTy`: no forall and no constraint, also not inside a type synonym.
pub fn is_tau_ty_chirho(type_chirho: TypeChirho) -> bool {
    if let Some(type_chirho) = core_view_chirho(type_chirho) {
        return is_tau_ty_chirho(type_chirho);
    }
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(_) | TypeNodeChirho::LitTyChirho(_) => true,
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            arguments_chirho.iter().copied().all(is_tau_ty_chirho)
                && con_chirho.is_tau_ty_con_chirho()
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            is_tau_ty_chirho(function_chirho) && is_tau_ty_chirho(argument_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_af_chirho,
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
        } => {
            ft_af_chirho.is_visible_chirho()
                && [ft_mult_chirho, ft_arg_chirho, ft_res_chirho]
                    .into_iter()
                    .all(is_tau_ty_chirho)
        }
        TypeNodeChirho::ForAllTyChirho(..) => false,
    }
}

/// `isFamFreeTy`: no type family, also not inside a type synonym. The kinds of variables
/// do not count.
pub fn is_fam_free_ty_chirho(type_chirho: TypeChirho) -> bool {
    let can_hide_chirho =
        TypeFlagsChirho::SYNONYM_CHIRHO.with_chirho(TypeFlagsChirho::FAMILY_CHIRHO);
    if !type_chirho.has_any_chirho(can_hide_chirho) {
        return true;
    }
    if let Some(type_chirho) = core_view_chirho(type_chirho) {
        return is_fam_free_ty_chirho(type_chirho);
    }
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(_) | TypeNodeChirho::LitTyChirho(_) => true,
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            arguments_chirho.iter().copied().all(is_fam_free_ty_chirho)
                && con_chirho.is_fam_free_ty_con_chirho()
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            is_fam_free_ty_chirho(function_chirho) && is_fam_free_ty_chirho(argument_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => [ft_mult_chirho, ft_arg_chirho, ft_res_chirho]
            .into_iter()
            .all(is_fam_free_ty_chirho),
        TypeNodeChirho::ForAllTyChirho(_, body_chirho) => is_fam_free_ty_chirho(body_chirho),
    }
}

/// `isManyTy`.
pub fn is_many_ty_chirho(mult_chirho: MultChirho) -> bool {
    is_nullary_ty_con_key_app_chirho(TyConKeyChirho::ManyKeyChirho, mult_chirho)
}

/// `isOneTy`.
pub fn is_one_ty_chirho(mult_chirho: MultChirho) -> bool {
    is_nullary_ty_con_key_app_chirho(TyConKeyChirho::OneKeyChirho, mult_chirho)
}

/// `isLinearType`: whether an arrow of its spine is not the everyday one.
pub fn is_linear_type_chirho(type_chirho: TypeChirho) -> bool {
    match type_chirho.node_chirho() {
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_res_chirho,
            ..
        } => !is_many_ty_chirho(ft_mult_chirho) || is_linear_type_chirho(ft_res_chirho),
        TypeNodeChirho::ForAllTyChirho(_, body_chirho) => is_linear_type_chirho(body_chirho),
        _ => false,
    }
}

/// `tyConAppNeedsKindSig`: whether a constructor at so many arguments has a kind that the
/// arguments do not tell.
pub fn ty_con_app_needs_kind_sig_chirho(
    specified_counts_chirho: bool,
    con_chirho: TyConChirho,
    arguments_chirho: usize,
) -> bool {
    let binders_chirho = con_chirho.ty_con_binders_chirho();
    if binders_chirho.len() < arguments_chirho {
        return false;
    }
    let (dropped_chirho, remaining_chirho) = binders_chirho.split_at(arguments_chirho);
    let result_chirho =
        mk_ty_con_kind_chirho(remaining_chirho, con_chirho.ty_con_res_kind_chirho());
    let mut told_chirho = FvChirho::default();
    for binder_chirho in dropped_chirho {
        let named_chirho = match binder_chirho.flag_chirho {
            TyConBndrVisChirho::AnonTcbChirho => false,
            TyConBndrVisChirho::NamedTcbChirho(flag_chirho) => {
                let counts_chirho = match flag_chirho {
                    ForAllTyFlagChirho::RequiredChirho => true,
                    ForAllTyFlagChirho::SPECIFIED_CHIRHO => specified_counts_chirho,
                    ForAllTyFlagChirho::InvisibleChirho(_) => false,
                };
                if !counts_chirho {
                    continue;
                }
                true
            }
        };
        if named_chirho {
            told_chirho.unit_chirho(binder_chirho.var_chirho);
        }
        told_chirho.injective_type_chirho(false, binder_chirho.kind_chirho());
    }
    !ty_co_vars_of_type_chirho(result_chirho).is_subset_chirho(&told_chirho.set_chirho())
}
