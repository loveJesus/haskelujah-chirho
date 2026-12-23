// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What is wrong with a constraint that could not be solved: the `mk…Err` functions of
//! `compiler/GHC/Tc/Errors.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use super::report_chirho::{
    CannotUnifyReasonChirho, ErrorItemChirho, FrrInfoChirho, MismatchMsgChirho, SolverReportChirho,
    UserGivenChirho,
};
use super::reporter_chirho::{ReportCtxtChirho, frr_info_chirho};
use crate::checker_chirho::constraint_chirho::{
    CheckTyEqResultChirho, CtFlavourChirho, CtIrredReasonChirho, CtOriginChirho, HasGivenEqsChirho,
    user_givens_chirho,
};
use crate::checker_chirho::environment_chirho::{
    ClsInstChirho, ClsInstLookupResultChirho, InstMatchChirho, lookup_inst_env_chirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    EqRelChirho, get_class_pred_tys_maybe_chirho, get_eq_pred_tys_maybe_chirho, is_rigid_ty_chirho,
    mk_minimal_by_scs_chirho,
};
use crate::checker_chirho::types_chirho::{
    TyVarChirho, TypeChirho, eq_type_chirho, get_ty_var_maybe_chirho, is_concrete_type_chirho,
    mk_ty_var_ty_chirho, ty_co_vars_of_type_chirho, ty_co_vars_of_type_list_chirho,
};

/// `mkEqErr`.
pub(super) fn explain_equality_chirho(
    _: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    let item_chirho = &interesting_chirho(items_chirho)[0];
    let (_, left_chirho, right_chirho) = get_eq_pred_tys_maybe_chirho(item_chirho.ei_pred_chirho)
        .unwrap_or_else(|| unreachable!("{item_chirho:?} is no equality"));
    explain_eq_chirho(ctxt_chirho, item_chirho, left_chirho, right_chirho)
}

/// `mkFRRErr`.
pub(super) fn explain_not_concrete_chirho(
    _: TcMChirho<'_>,
    _: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    let mut infos_chirho: Vec<FrrInfoChirho> = Vec::new();
    for info_chirho in items_chirho.iter().filter_map(frr_info_chirho) {
        let ty_chirho = info_chirho.frr_info_origin_chirho.frr_type_chirho();
        if !infos_chirho.iter().any(|other_chirho| {
            eq_type_chirho(
                other_chirho.frr_info_origin_chirho.frr_type_chirho(),
                ty_chirho,
            )
        }) {
            infos_chirho.push(info_chirho);
        }
    }
    SolverReportChirho::FixedRuntimeRepErrorChirho(infos_chirho)
}

/// `mkIPErr`.
pub(super) fn explain_implicit_params_chirho(
    _: TcMChirho<'_>,
    _: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    SolverReportChirho::UnboundImplicitParamsChirho(items_chirho.to_vec())
}

/// `mkIrredErr`.
pub(super) fn explain_irreducible_chirho(
    _: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    could_not_deduce_chirho(ctxt_chirho, interesting_chirho(items_chirho))
}

/// `mkQCErr`.
pub(super) fn explain_quantified_chirho(
    _: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    could_not_deduce_chirho(
        ctxt_chirho,
        vec![interesting_chirho(items_chirho).swap_remove(0)],
    )
}

/// `mkDictErr`.
pub(super) fn explain_dicts_chirho(
    tc_chirho: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> SolverReportChirho {
    let items_chirho = &interesting_chirho(items_chirho)[..];
    let no_givens_chirho = user_givens_chirho(&ctxt_chirho.encl_chirho).is_empty();
    let mut looked_up_chirho = mk_minimal_by_scs_chirho(
        |item_chirho: &ErrorItemChirho| item_chirho.ei_pred_chirho,
        items_chirho,
    )
    .into_iter()
    .map(|item_chirho| {
        let (class_chirho, args_chirho) =
            get_class_pred_tys_maybe_chirho(item_chirho.ei_pred_chirho)
                .unwrap_or_else(|| unreachable!("{item_chirho:?} is no class constraint"));
        (
            item_chirho,
            lookup_inst_env_chirho(
                true,
                tc_chirho.gbl_chirho.inst_envs_chirho(),
                class_chirho,
                args_chirho,
            ),
        )
    })
    .collect::<Vec<_>>();
    // `is_no_inst`: that there is none explains more than that there are too many.
    let no_instance_chirho =
        |(item_chirho, found_chirho): &(ErrorItemChirho, ClsInstLookupResultChirho)| {
            no_givens_chirho
                && found_chirho.matches_chirho.is_empty()
                && (found_chirho.unifiers_chirho.is_null_chirho()
                    || ty_co_vars_of_type_list_chirho(item_chirho.ei_pred_chirho)
                        .iter()
                        .all(|var_chirho| {
                            !var_chirho.is_meta_ty_var_chirho()
                                && !var_chirho.is_runtime_unk_chirho()
                        }))
        };
    let chosen_chirho = looked_up_chirho
        .iter()
        .position(no_instance_chirho)
        .unwrap_or(0);
    let (item_chirho, found_chirho) = looked_up_chirho.swap_remove(chosen_chirho);
    // `mk_dict_err`.
    let unifiers_chirho = found_chirho.unifiers_chirho.coherent_chirho().to_vec();
    let instances_chirho = |matches_chirho: &[InstMatchChirho]| -> Vec<ClsInstChirho> {
        matches_chirho
            .iter()
            .map(|(instance_chirho, _)| *instance_chirho)
            .collect()
    };
    let matches_chirho = instances_chirho(&found_chirho.matches_chirho);
    let unsafe_overlapped_chirho = instances_chirho(&found_chirho.unsafe_overlapped_chirho);
    match (&matches_chirho[..], unsafe_overlapped_chirho.is_empty()) {
        ([], _) => SolverReportChirho::CannotResolveInstanceChirho(item_chirho, unifiers_chirho),
        ([instance_chirho], false) => SolverReportChirho::UnsafeOverlapChirho(
            item_chirho,
            *instance_chirho,
            unsafe_overlapped_chirho,
        ),
        _ => SolverReportChirho::OverlappingInstancesChirho(
            item_chirho,
            matches_chirho,
            unifiers_chirho,
        ),
    }
}

/// `tryFilter`: rather those that are not the consequence of another error.
fn interesting_chirho(items_chirho: &[ErrorItemChirho]) -> Vec<ErrorItemChirho> {
    if items_chirho
        .iter()
        .all(|item_chirho| item_chirho.ei_suppress_chirho)
    {
        return items_chirho.to_vec();
    }
    items_chirho
        .iter()
        .filter(|item_chirho| !item_chirho.ei_suppress_chirho)
        .cloned()
        .collect()
}

/// `CouldNotDeduce` for constraints that are no equalities.
fn could_not_deduce_chirho(
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: Vec<ErrorItemChirho>,
) -> SolverReportChirho {
    let givens_chirho = user_givens_chirho(&ctxt_chirho.encl_chirho)
        .into_iter()
        .map(UserGivenChirho::from)
        .collect();
    SolverReportChirho::MismatchChirho(MismatchMsgChirho::CouldNotDeduceChirho(
        givens_chirho,
        items_chirho,
        None,
    ))
}

/// `mkEqErr_help`.
fn explain_eq_chirho(
    ctxt_chirho: &ReportCtxtChirho<'_>,
    item_chirho: &ErrorItemChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> SolverReportChirho {
    if let Some(var_chirho) = get_ty_var_maybe_chirho(left_chirho) {
        explain_ty_var_eq_chirho(ctxt_chirho, item_chirho, var_chirho, right_chirho)
    } else if let Some(var_chirho) = get_ty_var_maybe_chirho(right_chirho) {
        explain_ty_var_eq_chirho(ctxt_chirho, item_chirho, var_chirho, left_chirho)
    } else {
        // `reportEqErr`.
        SolverReportChirho::MismatchChirho(mismatch_or_deduce_chirho(
            ctxt_chirho,
            item_chirho,
            left_chirho,
            right_chirho,
        ))
    }
}

/// `mkTyVarEqErr'`.
fn explain_ty_var_eq_chirho(
    ctxt_chirho: &ReportCtxtChirho<'_>,
    item_chirho: &ErrorItemChirho,
    var_chirho: TyVarChirho,
    other_chirho: TypeChirho,
) -> SolverReportChirho {
    let ty_chirho = mk_ty_var_ty_chirho(var_chirho);
    if let Some(info_chirho) = not_concrete_chirho(item_chirho, var_chirho, other_chirho) {
        return SolverReportChirho::FixedRuntimeRepErrorChirho(vec![info_chirho]);
    }
    let headline_chirho =
        || mismatch_or_deduce_chirho(ctxt_chirho, item_chirho, ty_chirho, other_chirho);
    let problem_chirho = match item_chirho.ei_m_reason_chirho {
        Some(CtIrredReasonChirho::NonCanonicalReasonChirho(problem_chirho)) => problem_chirho,
        _ => CheckTyEqResultChirho::OK_CHIRHO,
    };
    if problem_chirho.has_chirho(CheckTyEqResultChirho::IMPREDICATIVE_CHIRHO) {
        let reason_chirho =
            CannotUnifyReasonChirho::CannotUnifyWithPolytypeChirho(var_chirho, other_chirho);
        return SolverReportChirho::CannotUnifyVariableChirho(headline_chirho(), reason_chirho);
    }
    let representational_chirho = item_chirho.eq_rel_chirho() == EqRelChirho::ReprEqChirho;
    if var_chirho.is_skolem_ty_var_chirho()
        || (var_chirho.is_ty_var_ty_var_chirho() && get_ty_var_maybe_chirho(other_chirho).is_none())
        || representational_chirho
    {
        // The occurs check comes later: it matters less than that this is a skolem.
        let reason_chirho = if representational_chirho {
            CannotUnifyReasonChirho::RepresentationalEqChirho(var_chirho, other_chirho)
        } else {
            CannotUnifyReasonChirho::DifferentTyVarsChirho(var_chirho, other_chirho)
        };
        return SolverReportChirho::CannotUnifyVariableChirho(headline_chirho(), reason_chirho);
    }
    let free_chirho = ty_co_vars_of_type_chirho(other_chirho);
    if free_chirho.contains_chirho(var_chirho) {
        let reason_chirho = CannotUnifyReasonChirho::OccursCheckChirho(var_chirho, other_chirho);
        return SolverReportChirho::CannotUnifyVariableChirho(headline_chirho(), reason_chirho);
    }
    let Some(implication_chirho) = ctxt_chirho.encl_chirho.first() else {
        // `reportEqErr`.
        return SolverReportChirho::MismatchChirho(headline_chirho());
    };
    let mismatch_chirho = mismatch_chirho(item_chirho, ty_chirho, other_chirho);
    if !implication_chirho.ic_skols_chirho.contains(&var_chirho) {
        let escaping_chirho: Vec<TyVarChirho> = implication_chirho
            .ic_skols_chirho
            .iter()
            .copied()
            .filter(|skolem_chirho| free_chirho.contains_chirho(*skolem_chirho))
            .collect();
        if !escaping_chirho.is_empty() {
            let reason_chirho = CannotUnifyReasonChirho::SkolemEscapeChirho(
                UserGivenChirho::from(*implication_chirho),
                escaping_chirho,
            );
            return SolverReportChirho::CannotUnifyVariableChirho(mismatch_chirho, reason_chirho);
        }
    }
    // Otherwise it is untouchable, under the implication's equalities.
    SolverReportChirho::MismatchChirho(mismatch_chirho)
}

/// `mb_concrete_reason`.
fn not_concrete_chirho(
    item_chirho: &ErrorItemChirho,
    var_chirho: TyVarChirho,
    other_chirho: TypeChirho,
) -> Option<FrrInfoChirho> {
    let info_chirho =
        |origin_chirho, concrete_chirho: TyVarChirho, ty_chirho: TypeChirho| FrrInfoChirho {
            frr_info_origin_chirho: origin_chirho,
            frr_info_not_concrete_chirho: Some((concrete_chirho, ty_chirho)),
            frr_info_other_origin_chirho: Some(Rc::clone(item_chirho.origin_chirho())),
        };
    match var_chirho.concrete_origin_chirho() {
        Some(origin_chirho) => (!is_concrete_type_chirho(other_chirho))
            .then(|| info_chirho(origin_chirho, var_chirho, other_chirho)),
        None => {
            let other_chirho = get_ty_var_maybe_chirho(other_chirho)?;
            Some(info_chirho(
                other_chirho.concrete_origin_chirho()?,
                other_chirho,
                mk_ty_var_ty_chirho(var_chirho),
            ))
        }
    }
}

/// `misMatchOrCND`: if givens with equalities are around, they were not enough.
fn mismatch_or_deduce_chirho(
    ctxt_chirho: &ReportCtxtChirho<'_>,
    item_chirho: &ErrorItemChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> MismatchMsgChirho {
    let insoluble_chirho = item_chirho
        .ei_m_reason_chirho
        .is_some_and(CtIrredReasonChirho::is_insoluble_chirho);
    let givens_chirho: Vec<UserGivenChirho> = user_givens_chirho(&ctxt_chirho.encl_chirho)
        .into_iter()
        .filter(|given_chirho| {
            given_chirho.ic_given_eqs_chirho != HasGivenEqsChirho::NoGivenEqsChirho
        })
        .map(UserGivenChirho::from)
        .collect();
    if insoluble_chirho
        || (is_rigid_ty_chirho(left_chirho) && is_rigid_ty_chirho(right_chirho))
        || item_chirho.ei_flavour_chirho == CtFlavourChirho::GivenChirho
        || givens_chirho.is_empty()
    {
        return mismatch_chirho(item_chirho, left_chirho, right_chirho);
    }
    MismatchMsgChirho::CouldNotDeduceChirho(
        givens_chirho,
        vec![item_chirho.clone()],
        Some((left_chirho, right_chirho)),
    )
}

/// `mkMismatchMsg`.
fn mismatch_chirho(
    item_chirho: &ErrorItemChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> MismatchMsgChirho {
    match &**item_chirho.origin_chirho() {
        CtOriginChirho::TypeEqOriginChirho { .. } => {
            MismatchMsgChirho::TypeEqMismatchChirho(item_chirho.clone(), left_chirho, right_chirho)
        }
        _ => MismatchMsgChirho::BasicMismatchChirho(item_chirho.clone(), left_chirho, right_chirho),
    }
}
