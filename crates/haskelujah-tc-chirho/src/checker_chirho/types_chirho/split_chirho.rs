// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Taking types apart: the `split` functions of `compiler/GHC/Core/Type.hs` and the
//! `tcSplit` ones of `compiler/GHC/Tc/Utils/TcType.hs`.
//!
//! All look through type synonyms unless they say "no view". What is left over keeps the
//! synonyms it was written with.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use num_bigint::BigInt;

use super::fvs_chirho::ty_co_vars_of_types_chirho;
use super::rep_chirho::{
    MultChirho, PredTypeChirho, ScaledChirho, TyLitChirho, TypeChirho, TypeNodeChirho,
    ty_con_app_chirho,
};
use super::subst_chirho::{SubstChirho, subst_ty_with_chirho};
use super::var_chirho::{
    ForAllTyBinderChirho, ForAllTyFlagChirho, FunTyFlagChirho, InvisTvBinderChirho,
    PiTyBinderChirho, ReqTvBinderChirho, TyVarChirho, VarBndrChirho,
};
use super::view_chirho::{core_full_view_chirho, core_view_chirho};
use super::{
    fun_ty_con_app_ty_maybe_chirho, mk_app_tys_chirho, mk_scaled_fun_tys_chirho, type_kind_chirho,
};
use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho, builtin_chirho};

/// `getTyVar_maybe`.
pub fn get_ty_var_maybe_chirho(type_chirho: TypeChirho) -> Option<TyVarChirho> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => Some(var_chirho),
        _ => None,
    }
}

/// `isTyVarTy`.
pub fn is_ty_var_ty_chirho(type_chirho: TypeChirho) -> bool {
    get_ty_var_maybe_chirho(type_chirho).is_some()
}

/// `splitAppTy_maybe`.
pub fn split_app_ty_maybe_chirho(type_chirho: TypeChirho) -> Option<(TypeChirho, TypeChirho)> {
    split_app_ty_no_view_maybe_chirho(core_full_view_chirho(type_chirho))
}

/// `splitAppTyNoView_maybe`: never splits what must keep all its arguments.
pub fn split_app_ty_no_view_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(TypeChirho, TypeChirho)> {
    let (con_chirho, arguments_chirho) = match type_chirho.node_chirho() {
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            return Some((function_chirho, argument_chirho));
        }
        TypeNodeChirho::FunTyChirho { .. } => fun_ty_con_app_ty_maybe_chirho(type_chirho)?,
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho)
            if !con_chirho.ty_con_must_be_saturated_chirho()
                || arguments_chirho.len() > con_chirho.ty_con_arity_chirho() =>
        {
            (con_chirho, arguments_chirho)
        }
        _ => return None,
    };
    let (last_chirho, first_chirho) = arguments_chirho.split_last()?;
    Some((ty_con_app_chirho(con_chirho, first_chirho), *last_chirho))
}

/// `tcSplitAppTyNoView_maybe`: a constraint arrow is not an application.
pub fn tc_split_app_ty_no_view_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(TypeChirho, TypeChirho)> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::FunTyChirho { ft_af_chirho, .. } if ft_af_chirho.is_invisible_chirho() => {
            None
        }
        _ => split_app_ty_no_view_maybe_chirho(type_chirho),
    }
}

/// `tcSplitAppTy_maybe`.
pub fn tc_split_app_ty_maybe_chirho(type_chirho: TypeChirho) -> Option<(TypeChirho, TypeChirho)> {
    tc_split_app_ty_no_view_maybe_chirho(core_full_view_chirho(type_chirho))
}

/// `splitAppTys`.
pub fn split_app_tys_chirho(type_chirho: TypeChirho) -> (TypeChirho, Vec<TypeChirho>) {
    let (head_chirho, arguments_chirho) =
        split_app_tys_by_chirho(type_chirho, split_app_ty_maybe_chirho);
    let viewed_chirho = core_full_view_chirho(head_chirho);
    let head_chirho = match viewed_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(..) => viewed_chirho,
        _ => head_chirho,
    };
    (head_chirho, arguments_chirho)
}

/// `splitAppTysNoView`.
pub fn split_app_tys_no_view_chirho(type_chirho: TypeChirho) -> (TypeChirho, Vec<TypeChirho>) {
    split_app_tys_by_chirho(type_chirho, split_app_ty_no_view_maybe_chirho)
}

/// `tcSplitAppTys`.
pub fn tc_split_app_tys_chirho(type_chirho: TypeChirho) -> (TypeChirho, Vec<TypeChirho>) {
    split_app_tys_by_chirho(type_chirho, tc_split_app_ty_maybe_chirho)
}

fn split_app_tys_by_chirho(
    mut type_chirho: TypeChirho,
    split_chirho: impl Fn(TypeChirho) -> Option<(TypeChirho, TypeChirho)>,
) -> (TypeChirho, Vec<TypeChirho>) {
    let mut arguments_chirho = Vec::new();
    while let Some((function_chirho, argument_chirho)) = split_chirho(type_chirho) {
        arguments_chirho.push(argument_chirho);
        type_chirho = function_chirho;
    }
    arguments_chirho.reverse();
    (type_chirho, arguments_chirho)
}

/// `isLitTy`.
pub fn is_lit_ty_chirho(type_chirho: TypeChirho) -> Option<TyLitChirho> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::LitTyChirho(literal_chirho) => Some(literal_chirho),
        _ => None,
    }
}

/// `isNumLitTy`.
pub fn is_num_lit_ty_chirho(type_chirho: TypeChirho) -> Option<&'static BigInt> {
    match is_lit_ty_chirho(type_chirho)? {
        TyLitChirho::NumTyLitChirho(number_chirho) => Some(number_chirho),
        _ => None,
    }
}

/// `isStrLitTy`: its code points.
pub fn is_str_lit_ty_chirho(type_chirho: TypeChirho) -> Option<&'static [u32]> {
    match is_lit_ty_chirho(type_chirho)? {
        TyLitChirho::StrTyLitChirho(text_chirho) => Some(text_chirho),
        _ => None,
    }
}

/// `isCharLitTy`: its code point.
pub fn is_char_lit_ty_chirho(type_chirho: TypeChirho) -> Option<u32> {
    match is_lit_ty_chirho(type_chirho)? {
        TyLitChirho::CharTyLitChirho(code_chirho) => Some(code_chirho),
        _ => None,
    }
}

/// `userTypeError_maybe`: the message of `TypeError message`.
pub fn user_type_error_maybe_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, [_, message_chirho, ..])
            if con_chirho.has_key_chirho(TyConKeyChirho::TypeErrorKeyChirho) =>
        {
            Some(*message_chirho)
        }
        _ => None,
    }
}

/// `deepUserTypeError_maybe`: also inside the type, but not in the arguments of a type
/// family, which might drop them.
pub fn deep_user_type_error_maybe_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    if let Some(type_chirho) = core_view_chirho(type_chirho) {
        return user_type_error_maybe_chirho(type_chirho);
    }
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            user_type_error_maybe_chirho(type_chirho).or_else(|| {
                let first_chirho = if con_chirho.ty_con_must_be_saturated_chirho() {
                    con_chirho.ty_con_arity_chirho()
                } else {
                    0
                };
                arguments_chirho
                    .iter()
                    .skip(first_chirho)
                    .find_map(|argument_chirho| deep_user_type_error_maybe_chirho(*argument_chirho))
            })
        }
        TypeNodeChirho::ForAllTyChirho(_, body_chirho) => {
            deep_user_type_error_maybe_chirho(body_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => deep_user_type_error_maybe_chirho(ft_arg_chirho)
            .or_else(|| deep_user_type_error_maybe_chirho(ft_res_chirho)),
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            deep_user_type_error_maybe_chirho(function_chirho)
                .or_else(|| deep_user_type_error_maybe_chirho(argument_chirho))
        }
        TypeNodeChirho::TyVarTyChirho(_) | TypeNodeChirho::LitTyChirho(_) => None,
    }
}

/// `splitFunTy_maybe`: any of the arrows.
pub fn split_fun_ty_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(FunTyFlagChirho, MultChirho, TypeChirho, TypeChirho)> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::FunTyChirho {
            ft_af_chirho,
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
        } => Some((ft_af_chirho, ft_mult_chirho, ft_arg_chirho, ft_res_chirho)),
        _ => None,
    }
}

/// `splitFunTys`: any of the arrows.
pub fn split_fun_tys_chirho(mut type_chirho: TypeChirho) -> (Vec<ScaledChirho>, TypeChirho) {
    let mut arguments_chirho = Vec::new();
    while let Some((_, mult_chirho, argument_chirho, result_chirho)) =
        split_fun_ty_maybe_chirho(type_chirho)
    {
        arguments_chirho.push(ScaledChirho::new_chirho(mult_chirho, argument_chirho));
        type_chirho = result_chirho;
    }
    (arguments_chirho, type_chirho)
}

/// `funResultTy`.
///
/// # Panics
///
/// If it is not a function type.
pub fn fun_result_ty_chirho(type_chirho: TypeChirho) -> TypeChirho {
    match split_fun_ty_maybe_chirho(type_chirho) {
        Some((_, _, _, result_chirho)) => result_chirho,
        None => panic!("funResultTy: {type_chirho:?}"),
    }
}

/// `funArgTy`.
///
/// # Panics
///
/// If it is not a function type.
pub fn fun_arg_ty_chirho(type_chirho: TypeChirho) -> TypeChirho {
    match split_fun_ty_maybe_chirho(type_chirho) {
        Some((_, _, argument_chirho, _)) => argument_chirho,
        None => panic!("funArgTy: {type_chirho:?}"),
    }
}

/// `tcSplitFunTy_maybe`: `->` and `-=>`, no constraint before the arrow.
pub fn tc_split_fun_ty_maybe_chirho(type_chirho: TypeChirho) -> Option<(ScaledChirho, TypeChirho)> {
    match split_fun_ty_maybe_chirho(type_chirho)? {
        (flag_chirho, mult_chirho, argument_chirho, result_chirho)
            if flag_chirho.is_visible_chirho() =>
        {
            Some((
                ScaledChirho::new_chirho(mult_chirho, argument_chirho),
                result_chirho,
            ))
        }
        _ => None,
    }
}

/// `tcSplitFunTys`.
pub fn tc_split_fun_tys_chirho(mut type_chirho: TypeChirho) -> (Vec<ScaledChirho>, TypeChirho) {
    let mut arguments_chirho = Vec::new();
    while let Some((argument_chirho, result_chirho)) = tc_split_fun_ty_maybe_chirho(type_chirho) {
        arguments_chirho.push(argument_chirho);
        type_chirho = result_chirho;
    }
    (arguments_chirho, type_chirho)
}

/// `tcSplitFunTysN`: exactly so many arguments, or how many are missing.
pub fn tc_split_fun_tys_n_chirho(
    wanted_chirho: usize,
    mut type_chirho: TypeChirho,
) -> Result<(Vec<ScaledChirho>, TypeChirho), usize> {
    let mut arguments_chirho = Vec::with_capacity(wanted_chirho);
    while arguments_chirho.len() < wanted_chirho {
        let Some((argument_chirho, result_chirho)) = tc_split_fun_ty_maybe_chirho(type_chirho)
        else {
            return Err(wanted_chirho - arguments_chirho.len());
        };
        arguments_chirho.push(argument_chirho);
        type_chirho = result_chirho;
    }
    Ok((arguments_chirho, type_chirho))
}

/// `tcSplitPredFunTy_maybe`: `=>` and `==>`.
pub fn tc_split_pred_fun_ty_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(PredTypeChirho, TypeChirho)> {
    match split_fun_ty_maybe_chirho(type_chirho)? {
        (flag_chirho, _, argument_chirho, result_chirho) if flag_chirho.is_invisible_chirho() => {
            Some((argument_chirho, result_chirho))
        }
        _ => None,
    }
}

/// `tcSplitPhiTy`.
pub fn tc_split_phi_ty_chirho(mut type_chirho: TypeChirho) -> (Vec<PredTypeChirho>, TypeChirho) {
    let mut theta_chirho = Vec::new();
    while let Some((pred_chirho, result_chirho)) = tc_split_pred_fun_ty_maybe_chirho(type_chirho) {
        theta_chirho.push(pred_chirho);
        type_chirho = result_chirho;
    }
    (theta_chirho, type_chirho)
}

/// `piResultTy_maybe`.
pub fn pi_result_ty_maybe_chirho(
    type_chirho: TypeChirho,
    argument_chirho: TypeChirho,
) -> Option<TypeChirho> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::FunTyChirho { ft_res_chirho, .. } => Some(ft_res_chirho),
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            let mut subst_chirho = SubstChirho::empty_chirho(ty_co_vars_of_types_chirho(&[
                argument_chirho,
                body_chirho,
            ]));
            subst_chirho.extend_chirho(binder_chirho.var_chirho, argument_chirho);
            Some(subst_chirho.subst_ty_chirho(body_chirho))
        }
        _ => None,
    }
}

/// `piResultTys`: the type of a function of this type at these arguments.
/// A function whose kind is a function's only by an equality gives `Type`.
pub fn pi_result_tys_chirho(
    function_chirho: TypeChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    let start_chirho = || {
        let mut in_scope_chirho = ty_co_vars_of_types_chirho(arguments_chirho);
        in_scope_chirho.union_chirho(&ty_co_vars_of_types_chirho(&[function_chirho]));
        SubstChirho::empty_chirho(in_scope_chirho)
    };
    let mut subst_chirho: Option<SubstChirho> = None;
    let mut type_chirho = function_chirho;
    let mut rest_chirho = arguments_chirho;
    while let Some((argument_chirho, next_chirho)) = rest_chirho.split_first() {
        match type_chirho.node_chirho() {
            TypeNodeChirho::FunTyChirho { ft_res_chirho, .. } => {
                type_chirho = ft_res_chirho;
                rest_chirho = next_chirho;
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                subst_chirho
                    .get_or_insert_with(start_chirho)
                    .extend_chirho(binder_chirho.var_chirho, *argument_chirho);
                type_chirho = body_chirho;
                rest_chirho = next_chirho;
            }
            _ => {
                if let Some(viewed_chirho) = core_view_chirho(type_chirho) {
                    type_chirho = viewed_chirho;
                } else if let Some(subst_chirho) = subst_chirho.take() {
                    // A variable that stands for a function type.
                    type_chirho = subst_chirho.subst_ty_chirho(type_chirho);
                } else if let TypeNodeChirho::TyVarTyChirho(var_chirho) = type_chirho.node_chirho()
                    && let Some(solved_chirho) = var_chirho.solution_chirho()
                {
                    // A kind that was only found out after the type was made.
                    type_chirho = solved_chirho;
                } else {
                    // GHC has a cast here, from a kind that is a function's by an equality.
                    // Without casts the kind is not known; what is applied so is a type.
                    return builtin_chirho::lifted_type_kind_chirho();
                }
            }
        }
    }
    match subst_chirho {
        Some(subst_chirho) => subst_chirho.subst_ty_unchecked_chirho(type_chirho),
        None => type_chirho,
    }
}

/// `applyTysX`: a closed type function applied to at least its parameters.
pub fn apply_tys_x_chirho(
    vars_chirho: &[TyVarChirho],
    body_chirho: TypeChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    let (own_chirho, rest_chirho) = arguments_chirho.split_at(vars_chirho.len());
    mk_app_tys_chirho(
        subst_ty_with_chirho(vars_chirho, own_chirho, body_chirho),
        rest_chirho,
    )
}

/// `newTyConInstRhs`: what a newtype at these arguments holds.
pub fn new_ty_con_inst_rhs_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    let (vars_chirho, rhs_chirho) = con_chirho.new_ty_con_etad_rhs_chirho();
    apply_tys_x_chirho(vars_chirho, rhs_chirho, arguments_chirho)
}

/// `tyConAppTyConPicky_maybe`: does not look through type synonyms.
pub fn ty_con_app_ty_con_picky_maybe_chirho(type_chirho: TypeChirho) -> Option<TyConChirho> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, _) => Some(con_chirho),
        TypeNodeChirho::FunTyChirho { ft_af_chirho, .. } => {
            Some(builtin_chirho::fun_ty_flag_ty_con_chirho(ft_af_chirho))
        }
        _ => None,
    }
}

/// `tyConAppTyCon_maybe`.
pub fn ty_con_app_ty_con_maybe_chirho(type_chirho: TypeChirho) -> Option<TyConChirho> {
    ty_con_app_ty_con_picky_maybe_chirho(core_full_view_chirho(type_chirho))
}

/// `splitTyConApp_maybe`: any arrow is a type constructor too.
pub fn split_ty_con_app_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    split_ty_con_app_no_view_maybe_chirho(core_full_view_chirho(type_chirho))
}

/// `splitTyConAppNoView_maybe`.
pub fn split_ty_con_app_no_view_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            Some((con_chirho, arguments_chirho))
        }
        _ => fun_ty_con_app_ty_maybe_chirho(type_chirho),
    }
}

/// `tcSplitTyConApp_maybe`: an arrow after a constraint is not a type constructor.
pub fn tc_split_ty_con_app_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    let type_chirho = core_full_view_chirho(type_chirho);
    match type_chirho.node_chirho() {
        TypeNodeChirho::FunTyChirho { ft_af_chirho, .. } if ft_af_chirho.is_invisible_chirho() => {
            None
        }
        _ => split_ty_con_app_no_view_maybe_chirho(type_chirho),
    }
}

/// `tcSplitIOType_maybe`: what the action gives.
pub fn tc_split_io_type_maybe_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    match tc_split_ty_con_app_maybe_chirho(type_chirho)? {
        (con_chirho, [result_chirho]) if con_chirho.has_key_chirho(TyConKeyChirho::IoKeyChirho) => {
            Some(*result_chirho)
        }
        _ => None,
    }
}

/// `splitForAllForAllTyBinder_maybe`.
pub fn split_for_all_ty_maybe_chirho(
    type_chirho: TypeChirho,
) -> Option<(ForAllTyBinderChirho, TypeChirho)> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            Some((binder_chirho, body_chirho))
        }
        _ => None,
    }
}

/// Takes binders off as long as `wanted` gives something for them.
fn split_binders_chirho<T>(
    mut type_chirho: TypeChirho,
    mut wanted_chirho: impl FnMut(PiTyBinderChirho) -> Option<T>,
) -> (Vec<T>, TypeChirho) {
    let mut found_chirho = Vec::new();
    while let Some((binder_chirho, body_chirho)) = split_pi_ty_maybe_chirho(type_chirho)
        && let Some(thing_chirho) = wanted_chirho(binder_chirho)
    {
        found_chirho.push(thing_chirho);
        type_chirho = body_chirho;
    }
    (found_chirho, type_chirho)
}

/// `splitForAllForAllTyBinders`.
pub fn split_for_all_ty_binders_chirho(
    type_chirho: TypeChirho,
) -> (Vec<ForAllTyBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| match binder_chirho {
        PiTyBinderChirho::NamedChirho(binder_chirho) => Some(binder_chirho),
        PiTyBinderChirho::AnonChirho(..) => None,
    })
}

/// `splitForAllTyVars`, `tcSplitForAllTyVars`.
pub fn split_for_all_ty_vars_chirho(type_chirho: TypeChirho) -> (Vec<TyVarChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, PiTyBinderChirho::named_chirho)
}

/// `splitForAllReqTyBinders`.
pub fn split_for_all_req_ty_binders_chirho(
    type_chirho: TypeChirho,
) -> (Vec<ReqTvBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| match binder_chirho {
        PiTyBinderChirho::NamedChirho(VarBndrChirho {
            var_chirho,
            flag_chirho: ForAllTyFlagChirho::RequiredChirho,
        }) => Some(VarBndrChirho::new_chirho(var_chirho, ())),
        _ => None,
    })
}

/// `splitForAllInvisTyBinders`.
pub fn split_for_all_invis_ty_binders_chirho(
    type_chirho: TypeChirho,
) -> (Vec<InvisTvBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| match binder_chirho {
        PiTyBinderChirho::NamedChirho(VarBndrChirho {
            var_chirho,
            flag_chirho: ForAllTyFlagChirho::InvisibleChirho(specificity_chirho),
        }) => Some(VarBndrChirho::new_chirho(var_chirho, specificity_chirho)),
        _ => None,
    })
}

/// `tcSplitForAllInvisTyVars`.
pub fn tc_split_for_all_invis_ty_vars_chirho(
    type_chirho: TypeChirho,
) -> (Vec<TyVarChirho>, TypeChirho) {
    tc_split_some_for_all_ty_vars_chirho(type_chirho, ForAllTyFlagChirho::is_invisible_chirho)
}

/// `tcSplitSomeForAllTyVars`.
pub fn tc_split_some_for_all_ty_vars_chirho(
    type_chirho: TypeChirho,
    wanted_chirho: impl Fn(ForAllTyFlagChirho) -> bool,
) -> (Vec<TyVarChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| match binder_chirho {
        PiTyBinderChirho::NamedChirho(binder_chirho)
            if wanted_chirho(binder_chirho.flag_chirho) =>
        {
            Some(binder_chirho.var_chirho)
        }
        _ => None,
    })
}

/// `tcSplitForAllTyVarsReqTVBindersN`: the foralls up to so many required ones, and how
/// many of those are missing.
pub fn tc_split_for_all_req_n_chirho(
    mut wanted_chirho: usize,
    type_chirho: TypeChirho,
) -> (usize, Vec<ForAllTyBinderChirho>, TypeChirho) {
    let (binders_chirho, body_chirho) =
        split_binders_chirho(type_chirho, |binder_chirho| match binder_chirho {
            PiTyBinderChirho::NamedChirho(binder_chirho) => {
                if binder_chirho.flag_chirho.is_visible_chirho() {
                    wanted_chirho = wanted_chirho.checked_sub(1)?;
                }
                Some(binder_chirho)
            }
            PiTyBinderChirho::AnonChirho(..) => None,
        });
    (wanted_chirho, binders_chirho, body_chirho)
}

/// `dropForAlls`.
pub fn drop_for_alls_chirho(type_chirho: TypeChirho) -> TypeChirho {
    split_for_all_ty_binders_chirho(type_chirho).1
}

/// `isForAllTy`.
pub fn is_for_all_ty_chirho(type_chirho: TypeChirho) -> bool {
    split_for_all_ty_maybe_chirho(type_chirho).is_some()
}

/// `isFunTy`.
pub fn is_fun_ty_chirho(type_chirho: TypeChirho) -> bool {
    split_fun_ty_maybe_chirho(type_chirho).is_some()
}

/// `isPiTy`.
pub fn is_pi_ty_chirho(type_chirho: TypeChirho) -> bool {
    split_pi_ty_maybe_chirho(type_chirho).is_some()
}

/// `splitPiTy_maybe`.
pub fn split_pi_ty_maybe_chirho(type_chirho: TypeChirho) -> Option<(PiTyBinderChirho, TypeChirho)> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            Some((PiTyBinderChirho::NamedChirho(binder_chirho), body_chirho))
        }
        TypeNodeChirho::FunTyChirho {
            ft_af_chirho,
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
        } => Some((
            PiTyBinderChirho::AnonChirho(
                ScaledChirho::new_chirho(ft_mult_chirho, ft_arg_chirho),
                ft_af_chirho,
            ),
            ft_res_chirho,
        )),
        _ => None,
    }
}

/// `splitPiTys`.
pub fn split_pi_tys_chirho(type_chirho: TypeChirho) -> (Vec<PiTyBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, Some)
}

/// `splitInvisPiTys`: the foralls and constraints nobody writes an argument for.
pub fn split_invis_pi_tys_chirho(type_chirho: TypeChirho) -> (Vec<PiTyBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| {
        binder_chirho.is_invisible_chirho().then_some(binder_chirho)
    })
}

/// `splitInvisPiTysN`: at most so many.
pub fn split_invis_pi_tys_n_chirho(
    mut wanted_chirho: usize,
    type_chirho: TypeChirho,
) -> (Vec<PiTyBinderChirho>, TypeChirho) {
    split_binders_chirho(type_chirho, |binder_chirho| {
        if !binder_chirho.is_invisible_chirho() {
            return None;
        }
        wanted_chirho = wanted_chirho.checked_sub(1)?;
        Some(binder_chirho)
    })
}

/// `invisibleBndrCount`.
pub fn invisible_bndr_count_chirho(type_chirho: TypeChirho) -> usize {
    split_invis_pi_tys_chirho(type_chirho).0.len()
}

/// `tcSplitSigmaTy`.
pub fn tc_split_sigma_ty_chirho(
    type_chirho: TypeChirho,
) -> (Vec<TyVarChirho>, Vec<PredTypeChirho>, TypeChirho) {
    let (vars_chirho, rho_chirho) = tc_split_for_all_invis_ty_vars_chirho(type_chirho);
    let (theta_chirho, tau_chirho) = tc_split_phi_ty_chirho(rho_chirho);
    (vars_chirho, theta_chirho, tau_chirho)
}

/// `tcSplitSigmaTyBndrs`.
pub fn tc_split_sigma_ty_bndrs_chirho(
    type_chirho: TypeChirho,
) -> (Vec<InvisTvBinderChirho>, Vec<PredTypeChirho>, TypeChirho) {
    let (binders_chirho, rho_chirho) = split_for_all_invis_ty_binders_chirho(type_chirho);
    let (theta_chirho, tau_chirho) = tc_split_phi_ty_chirho(rho_chirho);
    (binders_chirho, theta_chirho, tau_chirho)
}

/// `tcSplitNestedSigmaTys`: also the foralls and constraints after arguments.
pub fn tc_split_nested_sigma_tys_chirho(
    type_chirho: TypeChirho,
) -> (Vec<TyVarChirho>, Vec<PredTypeChirho>, TypeChirho) {
    let (arguments_chirho, body_chirho) = tc_split_fun_tys_chirho(type_chirho);
    let (mut vars_chirho, mut theta_chirho, rho_chirho) = tc_split_sigma_ty_chirho(body_chirho);
    if vars_chirho.is_empty() && theta_chirho.is_empty() {
        return (Vec::new(), Vec::new(), type_chirho);
    }
    let (more_vars_chirho, more_theta_chirho, rho_chirho) =
        tc_split_nested_sigma_tys_chirho(rho_chirho);
    vars_chirho.extend(more_vars_chirho);
    theta_chirho.extend(more_theta_chirho);
    let type_chirho = mk_scaled_fun_tys_chirho(&arguments_chirho, rho_chirho);
    (vars_chirho, theta_chirho, type_chirho)
}

/// `tcSplitMethodTy`: a method's type as the class gives it, `forall vars. C vars => type`.
///
/// # Panics
///
/// If it is not of that form.
pub fn tc_split_method_ty_chirho(
    type_chirho: TypeChirho,
) -> (Vec<TyVarChirho>, PredTypeChirho, TypeChirho) {
    let (vars_chirho, rho_chirho) = tc_split_for_all_invis_ty_vars_chirho(type_chirho);
    match tc_split_pred_fun_ty_maybe_chirho(rho_chirho) {
        Some((pred_chirho, method_chirho)) => (vars_chirho, pred_chirho, method_chirho),
        None => panic!("tcSplitMethodTy: {type_chirho:?}"),
    }
}

/// `isSigmaTy`: begins with an invisible forall or a constraint.
pub fn is_sigma_ty_chirho(type_chirho: TypeChirho) -> bool {
    split_pi_ty_maybe_chirho(type_chirho)
        .is_some_and(|(binder_chirho, _)| binder_chirho.is_invisible_chirho())
}

/// `isRhoTy`.
pub fn is_rho_ty_chirho(type_chirho: TypeChirho) -> bool {
    !is_sigma_ty_chirho(type_chirho)
}

/// `isOverloadedTy`: a constraint after the foralls.
pub fn is_overloaded_ty_chirho(type_chirho: TypeChirho) -> bool {
    tc_split_pred_fun_ty_maybe_chirho(drop_for_alls_chirho(type_chirho)).is_some()
}

/// `funArgFlags` of GHC: how each of these arguments is given to something of this kind.
fn fun_kind_arg_flags_chirho(
    mut kind_chirho: TypeChirho,
    arguments_chirho: &[TypeChirho],
) -> Vec<ForAllTyFlagChirho> {
    let mut subst_chirho = SubstChirho::default();
    let mut flags_chirho = Vec::with_capacity(arguments_chirho.len());
    while let Some(argument_chirho) = arguments_chirho.get(flags_chirho.len()) {
        kind_chirho = core_full_view_chirho(kind_chirho);
        match kind_chirho.node_chirho() {
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                flags_chirho.push(binder_chirho.flag_chirho);
                subst_chirho.extend_chirho(binder_chirho.var_chirho, *argument_chirho);
                kind_chirho = body_chirho;
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_res_chirho,
                ..
            } => {
                flags_chirho.push(if ft_af_chirho.is_visible_chirho() {
                    ForAllTyFlagChirho::RequiredChirho
                } else {
                    ForAllTyFlagChirho::INFERRED_CHIRHO
                });
                kind_chirho = ft_res_chirho;
            }
            node_chirho => {
                let known_chirho = match node_chirho {
                    TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                        subst_chirho.lookup_ty_var_chirho(var_chirho)
                    }
                    _ => None,
                };
                match known_chirho {
                    Some(type_chirho) => kind_chirho = type_chirho,
                    None => flags_chirho
                        .resize(arguments_chirho.len(), ForAllTyFlagChirho::RequiredChirho),
                }
            }
        }
    }
    flags_chirho
}

/// `tyConForAllTyFlags`.
pub fn ty_con_for_all_ty_flags_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> Vec<ForAllTyFlagChirho> {
    fun_kind_arg_flags_chirho(con_chirho.ty_con_kind_chirho(), arguments_chirho)
}

/// `appTyForAllTyFlags`.
pub fn app_ty_for_all_ty_flags_chirho(
    function_chirho: TypeChirho,
    arguments_chirho: &[TypeChirho],
) -> Vec<ForAllTyFlagChirho> {
    fun_kind_arg_flags_chirho(type_kind_chirho(function_chirho), arguments_chirho)
}

/// `partitionInvisibleTypes`: the arguments not written, and the written ones.
pub fn partition_invisible_types_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> (Vec<TypeChirho>, Vec<TypeChirho>) {
    let mut invisible_chirho = Vec::new();
    let mut visible_chirho = Vec::new();
    for (flag_chirho, argument_chirho) in
        ty_con_for_all_ty_flags_chirho(con_chirho, arguments_chirho)
            .into_iter()
            .zip(arguments_chirho)
    {
        if flag_chirho.is_invisible_chirho() {
            invisible_chirho.push(*argument_chirho);
        } else {
            visible_chirho.push(*argument_chirho);
        }
    }
    (invisible_chirho, visible_chirho)
}

/// `filterOutInvisibleTypes`.
pub fn filter_out_invisible_types_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> Vec<TypeChirho> {
    partition_invisible_types_chirho(con_chirho, arguments_chirho).1
}
