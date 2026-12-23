// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Building types: `mkTyConApp`, `mkAppTy`, `mkFunctionType` and their relatives from
//! `compiler/GHC/Core/Type.hs` and `compiler/GHC/Core/TyCo/Rep.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::RefCell;
use std::collections::HashMap;

use super::rep_chirho::{
    KindChirho, MultChirho, PredTypeChirho, ScaledChirho, TypeChirho, TypeNodeChirho,
    app_ty_chirho, head_key_chirho, leak_types_chirho, mk_for_all_ty_chirho, mk_for_all_tys_chirho,
    mk_fun_ty_chirho, ty_con_app_chirho,
};
use super::var_chirho::{
    ForAllTyFlagChirho, FunTyFlagChirho, PiTyBinderChirho, TyVarChirho, TypeOrConstraintChirho,
    mk_for_all_ty_binders_chirho,
};
use super::{kind_rep_maybe_chirho, type_kind_chirho, type_type_or_constraint_chirho};
use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho, builtin_chirho};

/// `mkAppTy`.
pub fn mk_app_ty_chirho(function_chirho: TypeChirho, argument_chirho: TypeChirho) -> TypeChirho {
    match function_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            let mut arguments_chirho = arguments_chirho.to_vec();
            arguments_chirho.push(argument_chirho);
            mk_ty_con_app_chirho(con_chirho, &arguments_chirho)
        }
        _ => app_ty_chirho(function_chirho, argument_chirho),
    }
}

/// `mkAppTys`.
pub fn mk_app_tys_chirho(
    function_chirho: TypeChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    if arguments_chirho.is_empty() {
        return function_chirho;
    }
    match function_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, first_chirho) => {
            mk_ty_con_app_chirho(con_chirho, &[first_chirho, arguments_chirho].concat())
        }
        _ => arguments_chirho
            .iter()
            .fold(function_chirho, |function_chirho, argument_chirho| {
                app_ty_chirho(function_chirho, *argument_chirho)
            }),
    }
}

/// `mkTyConTy`.
pub fn mk_ty_con_ty_chirho(con_chirho: TyConChirho) -> TypeChirho {
    con_chirho.nullary_ty_chirho(|| ty_con_app_chirho(con_chirho, &[]))
}

/// `mkTyConApp`: a saturated arrow becomes a function type, and `TYPE`, `CONSTRAINT`,
/// `BoxedRep` and `TupleRep` at their everyday arguments become the synonyms for those.
pub fn mk_ty_con_app_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    let Some(first_chirho) = arguments_chirho.first() else {
        return mk_ty_con_ty_chirho(con_chirho);
    };
    let short_chirho = match con_chirho.key_chirho() {
        None => None,
        Some(TyConKeyChirho::TypePrimKeyChirho) => mk_type_app_maybe_chirho(*first_chirho),
        Some(TyConKeyChirho::ConstraintPrimKeyChirho) => {
            mk_constraint_app_maybe_chirho(*first_chirho)
        }
        Some(TyConKeyChirho::BoxedRepKeyChirho) => mk_boxed_rep_app_maybe_chirho(*first_chirho),
        Some(TyConKeyChirho::TupleRepKeyChirho) => mk_tuple_rep_app_maybe_chirho(*first_chirho),
        Some(key_chirho) => ty_con_app_fun_ty_maybe_chirho(key_chirho, arguments_chirho),
    };
    short_chirho.unwrap_or_else(|| ty_con_app_chirho(con_chirho, arguments_chirho))
}

/// `tyConAppFunTy_maybe`.
fn ty_con_app_fun_ty_maybe_chirho(
    key_chirho: TyConKeyChirho,
    arguments_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    let (flag_chirho, mult_chirho, rest_chirho) = match key_chirho {
        TyConKeyChirho::FunKeyChirho => {
            let (mult_chirho, rest_chirho) = arguments_chirho.split_first()?;
            (FunTyFlagChirho::FtfTTChirho, *mult_chirho, rest_chirho)
        }
        TyConKeyChirho::TcArrowKeyChirho
        | TyConKeyChirho::CtArrowKeyChirho
        | TyConKeyChirho::CcArrowKeyChirho => (
            match key_chirho {
                TyConKeyChirho::TcArrowKeyChirho => FunTyFlagChirho::FtfTCChirho,
                TyConKeyChirho::CtArrowKeyChirho => FunTyFlagChirho::FtfCTChirho,
                _ => FunTyFlagChirho::FtfCCChirho,
            },
            builtin_chirho::many_ty_chirho(),
            arguments_chirho,
        ),
        _ => return None,
    };
    let [_, _, argument_chirho, result_chirho, ..] = rest_chirho else {
        return None;
    };
    assert_eq!(rest_chirho.len(), 4, "an arrow with too many arguments");
    Some(mk_fun_ty_chirho(
        flag_chirho,
        mult_chirho,
        *argument_chirho,
        *result_chirho,
    ))
}

/// `mkTYPEapp`.
pub fn mk_type_app_chirho(rep_chirho: TypeChirho) -> KindChirho {
    mk_ty_con_app_chirho(
        builtin_chirho::ty_con_chirho(TyConKeyChirho::TypePrimKeyChirho),
        &[rep_chirho],
    )
}

fn mk_type_app_maybe_chirho(rep_chirho: TypeChirho) -> Option<TypeChirho> {
    let key_chirho = match head_key_chirho(rep_chirho)? {
        TyConKeyChirho::LiftedRepKeyChirho => TyConKeyChirho::LiftedTypeKindKeyChirho,
        TyConKeyChirho::UnliftedRepKeyChirho => TyConKeyChirho::UnliftedTypeKindKeyChirho,
        TyConKeyChirho::ZeroBitRepKeyChirho => TyConKeyChirho::ZeroBitTypeKindKeyChirho,
        _ => return None,
    };
    Some(builtin_chirho::ty_con_ty_chirho(key_chirho))
}

/// `mkCONSTRAINTapp`.
pub fn mk_constraint_app_chirho(rep_chirho: TypeChirho) -> KindChirho {
    mk_ty_con_app_chirho(
        builtin_chirho::ty_con_chirho(TyConKeyChirho::ConstraintPrimKeyChirho),
        &[rep_chirho],
    )
}

fn mk_constraint_app_maybe_chirho(rep_chirho: TypeChirho) -> Option<TypeChirho> {
    (head_key_chirho(rep_chirho)? == TyConKeyChirho::LiftedRepKeyChirho)
        .then(builtin_chirho::constraint_kind_chirho)
}

fn mk_boxed_rep_app_maybe_chirho(levity_chirho: TypeChirho) -> Option<TypeChirho> {
    let key_chirho = match head_key_chirho(levity_chirho)? {
        TyConKeyChirho::LiftedKeyChirho => TyConKeyChirho::LiftedRepKeyChirho,
        TyConKeyChirho::UnliftedKeyChirho => TyConKeyChirho::UnliftedRepKeyChirho,
        _ => return None,
    };
    Some(builtin_chirho::ty_con_ty_chirho(key_chirho))
}

fn mk_tuple_rep_app_maybe_chirho(reps_chirho: TypeChirho) -> Option<TypeChirho> {
    (head_key_chirho(reps_chirho)? == TyConKeyChirho::NilKeyChirho)
        .then(|| builtin_chirho::ty_con_ty_chirho(TyConKeyChirho::ZeroBitRepKeyChirho))
}

/// `typeOrConstraintKind`.
pub fn type_or_constraint_kind_chirho(
    sort_chirho: TypeOrConstraintChirho,
    rep_chirho: TypeChirho,
) -> KindChirho {
    match sort_chirho {
        TypeOrConstraintChirho::TypeLikeChirho => mk_type_app_chirho(rep_chirho),
        TypeOrConstraintChirho::ConstraintLikeChirho => mk_constraint_app_chirho(rep_chirho),
    }
}

/// `liftedTypeOrConstraintKind`.
pub fn lifted_type_or_constraint_kind_chirho(sort_chirho: TypeOrConstraintChirho) -> KindChirho {
    match sort_chirho {
        TypeOrConstraintChirho::TypeLikeChirho => builtin_chirho::lifted_type_kind_chirho(),
        TypeOrConstraintChirho::ConstraintLikeChirho => builtin_chirho::constraint_kind_chirho(),
    }
}

thread_local! {
    /// A function type's arguments as its arrow's, for those somebody asked for.
    static ARROWS_CHIRHO: RefCell<HashMap<u32, &'static [TypeChirho]>> = RefCell::default();
}

/// `funTyConAppTy_maybe`: a function type as its arrow applied to everything. Nothing if a
/// kind is not solved enough to tell the representations.
pub fn fun_ty_con_app_ty_maybe_chirho(
    function_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    let TypeNodeChirho::FunTyChirho {
        ft_af_chirho,
        ft_mult_chirho,
        ft_arg_chirho,
        ft_res_chirho,
    } = function_chirho.node_chirho()
    else {
        return None;
    };
    let con_chirho = builtin_chirho::fun_ty_flag_ty_con_chirho(ft_af_chirho);
    let id_chirho = function_chirho.id_chirho();
    let known_chirho =
        ARROWS_CHIRHO.with_borrow(|arrows_chirho| arrows_chirho.get(&id_chirho).copied());
    if let Some(arguments_chirho) = known_chirho {
        return Some((con_chirho, arguments_chirho));
    }
    let argument_rep_chirho = kind_rep_maybe_chirho(type_kind_chirho(ft_arg_chirho))?;
    let result_rep_chirho = kind_rep_maybe_chirho(type_kind_chirho(ft_res_chirho))?;
    let all_chirho = [
        ft_mult_chirho,
        argument_rep_chirho,
        result_rep_chirho,
        ft_arg_chirho,
        ft_res_chirho,
    ];
    let first_chirho = usize::from(!ft_af_chirho.is_fun_chirho());
    let arguments_chirho = leak_types_chirho(&all_chirho[first_chirho..]);
    ARROWS_CHIRHO.with_borrow_mut(|arrows_chirho| {
        arrows_chirho.insert(id_chirho, arguments_chirho);
    });
    Some((con_chirho, arguments_chirho))
}

/// `mkFunctionType`: the arrow its argument and result ask for.
pub fn mk_function_type_chirho(
    mult_chirho: MultChirho,
    argument_chirho: TypeChirho,
    result_chirho: TypeChirho,
) -> TypeChirho {
    let flag_chirho = FunTyFlagChirho::new_chirho(
        type_type_or_constraint_chirho(argument_chirho),
        type_type_or_constraint_chirho(result_chirho),
    );
    mk_fun_ty_chirho(flag_chirho, mult_chirho, argument_chirho, result_chirho)
}

/// `mkScaledFunctionTys`.
pub fn mk_scaled_function_tys_chirho(
    arguments_chirho: &[ScaledChirho],
    result_chirho: TypeChirho,
) -> TypeChirho {
    arguments_chirho
        .iter()
        .rfold(result_chirho, |result_chirho, argument_chirho| {
            mk_function_type_chirho(
                argument_chirho.scaled_mult_chirho,
                argument_chirho.scaled_thing_chirho,
                result_chirho,
            )
        })
}

/// `mkScaledFunTys`: arguments that are types, not constraints.
pub fn mk_scaled_fun_tys_chirho(
    arguments_chirho: &[ScaledChirho],
    result_chirho: TypeChirho,
) -> TypeChirho {
    if arguments_chirho.is_empty() {
        return result_chirho;
    }
    let flag_chirho =
        FunTyFlagChirho::vis_arg_chirho(type_type_or_constraint_chirho(result_chirho));
    arguments_chirho
        .iter()
        .rfold(result_chirho, |result_chirho, argument_chirho| {
            mk_fun_ty_chirho(
                flag_chirho,
                argument_chirho.scaled_mult_chirho,
                argument_chirho.scaled_thing_chirho,
                result_chirho,
            )
        })
}

/// `mkVisFunTy`: `->` with a multiplicity.
pub fn mk_vis_fun_ty_chirho(
    mult_chirho: MultChirho,
    argument_chirho: TypeChirho,
    result_chirho: TypeChirho,
) -> TypeChirho {
    mk_fun_ty_chirho(
        FunTyFlagChirho::FtfTTChirho,
        mult_chirho,
        argument_chirho,
        result_chirho,
    )
}

/// `mkVisFunTyMany`: `->`.
pub fn mk_vis_fun_ty_many_chirho(
    argument_chirho: TypeChirho,
    result_chirho: TypeChirho,
) -> TypeChirho {
    mk_vis_fun_ty_chirho(
        builtin_chirho::many_ty_chirho(),
        argument_chirho,
        result_chirho,
    )
}

/// `mkVisFunTysMany`.
pub fn mk_vis_fun_tys_many_chirho(
    arguments_chirho: &[TypeChirho],
    result_chirho: TypeChirho,
) -> TypeChirho {
    arguments_chirho
        .iter()
        .rfold(result_chirho, |result_chirho, argument_chirho| {
            mk_vis_fun_ty_many_chirho(*argument_chirho, result_chirho)
        })
}

/// `mkInvisFunTy`: `=>`, or `==>` before a constraint.
pub fn mk_invis_fun_ty_chirho(
    argument_chirho: PredTypeChirho,
    result_chirho: TypeChirho,
) -> TypeChirho {
    let flag_chirho =
        FunTyFlagChirho::invis_arg_chirho(type_type_or_constraint_chirho(result_chirho));
    mk_fun_ty_chirho(
        flag_chirho,
        builtin_chirho::many_ty_chirho(),
        argument_chirho,
        result_chirho,
    )
}

/// `mkInvisFunTys`, `mkPhiTy`.
pub fn mk_invis_fun_tys_chirho(
    arguments_chirho: &[PredTypeChirho],
    result_chirho: TypeChirho,
) -> TypeChirho {
    if arguments_chirho.is_empty() {
        return result_chirho;
    }
    let flag_chirho =
        FunTyFlagChirho::invis_arg_chirho(type_type_or_constraint_chirho(result_chirho));
    arguments_chirho
        .iter()
        .rfold(result_chirho, |result_chirho, argument_chirho| {
            mk_fun_ty_chirho(
                flag_chirho,
                builtin_chirho::many_ty_chirho(),
                *argument_chirho,
                result_chirho,
            )
        })
}

/// `mkPiTy`.
pub fn mk_pi_ty_chirho(binder_chirho: PiTyBinderChirho, body_chirho: TypeChirho) -> TypeChirho {
    match binder_chirho {
        PiTyBinderChirho::NamedChirho(binder_chirho) => {
            mk_for_all_ty_chirho(binder_chirho, body_chirho)
        }
        PiTyBinderChirho::AnonChirho(argument_chirho, flag_chirho) => mk_fun_ty_chirho(
            flag_chirho,
            argument_chirho.scaled_mult_chirho,
            argument_chirho.scaled_thing_chirho,
            body_chirho,
        ),
    }
}

/// `mkPiTys`.
pub fn mk_pi_tys_chirho(
    binders_chirho: &[PiTyBinderChirho],
    body_chirho: TypeChirho,
) -> TypeChirho {
    binders_chirho
        .iter()
        .rfold(body_chirho, |body_chirho, binder_chirho| {
            mk_pi_ty_chirho(*binder_chirho, body_chirho)
        })
}

/// `mkInfForAllTys`.
pub fn mk_inf_for_all_tys_chirho(
    vars_chirho: &[TyVarChirho],
    body_chirho: TypeChirho,
) -> TypeChirho {
    let flag_chirho = ForAllTyFlagChirho::INFERRED_CHIRHO;
    mk_for_all_tys_chirho(
        &mk_for_all_ty_binders_chirho(flag_chirho, vars_chirho),
        body_chirho,
    )
}

/// `mkSpecForAllTys`.
pub fn mk_spec_for_all_tys_chirho(
    vars_chirho: &[TyVarChirho],
    body_chirho: TypeChirho,
) -> TypeChirho {
    let flag_chirho = ForAllTyFlagChirho::SPECIFIED_CHIRHO;
    mk_for_all_tys_chirho(
        &mk_for_all_ty_binders_chirho(flag_chirho, vars_chirho),
        body_chirho,
    )
}
