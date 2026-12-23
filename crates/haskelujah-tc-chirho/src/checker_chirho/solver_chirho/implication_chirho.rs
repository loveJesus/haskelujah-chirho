// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Solves an implication: its givens first, then what is wanted under them; then says what is
//! left, which evidence was needed and which givens were not.
//! `solveImplication` of `compiler/GHC/Tc/Solver/Solve.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::monad_chirho::TcSChirho;
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtLocChirho, EvBindInfoChirho, EvBindMapChirho, EvNeedSetChirho, EvVarChirho,
    IdSetChirho, ImplicStatusChirho, ImplicationChirho, WantedConstraintsChirho,
    check_telescope_skol_chirho, is_top_level_user_type_error_chirho,
};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::things_chirho::{
    is_improvement_pred_chirho, mk_minimal_by_scs_chirho, trans_super_classes_chirho,
};
use crate::checker_chirho::types_chirho::{
    ClsInstOrQcChirho, ReportRedundantConstraintsChirho, SkolemInfoAnonChirho, TyVarSetChirho,
    UserTypeCtxtChirho, ty_co_vars_of_type_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_ty_var_kind_chirho;

impl TcSChirho<'_> {
    /// `trySolveImplication`: whether all of it can be solved.
    pub(super) fn try_solve_implication_chirho(
        self,
        implication_chirho: ImplicationChirho,
    ) -> TcResultChirho<bool> {
        let ImplicationChirho {
            ic_tclvl_chirho,
            ic_binds_chirho,
            ic_wanted_chirho,
            ic_given_chirho,
            ic_info_chirho,
            ic_env_chirho,
            ..
        } = implication_chirho;
        self.nest_implic_chirho(&ic_binds_chirho, ic_tclvl_chirho, |tcs_chirho| {
            let loc_chirho =
                CtLocChirho::given_chirho(ic_tclvl_chirho, ic_info_chirho, &ic_env_chirho);
            tcs_chirho.solve_simple_givens_chirho(CtChirho::givens_chirho(
                &loc_chirho,
                &ic_given_chirho,
            ))?;
            Ok(tcs_chirho
                .solve_wanteds_chirho(ic_wanted_chirho)?
                .is_solved_chirho())
        })
    }

    /// `solveImplication`.
    pub(super) fn solve_implication_chirho(
        self,
        mut implication_chirho: ImplicationChirho,
    ) -> TcResultChirho<ImplicationChirho> {
        if implication_chirho.ic_status_chirho.is_solved_chirho() {
            return Ok(implication_chirho);
        }
        let wanted_chirho = std::mem::take(&mut implication_chirho.ic_wanted_chirho);
        let level_chirho = implication_chirho.ic_tclvl_chirho;
        let (has_given_eqs_chirho, given_insols_chirho, mut residual_chirho) = self
            .nest_implic_chirho(
                &implication_chirho.ic_binds_chirho,
                level_chirho,
                |tcs_chirho| {
                    let loc_chirho = CtLocChirho::given_chirho(
                        level_chirho,
                        implication_chirho.ic_info_chirho,
                        &implication_chirho.ic_env_chirho,
                    );
                    tcs_chirho.solve_simple_givens_chirho(CtChirho::givens_chirho(
                        &loc_chirho,
                        &implication_chirho.ic_given_chirho,
                    ))?;
                    let residual_chirho = tcs_chirho.solve_wanteds_chirho(wanted_chirho)?;
                    let (has_given_eqs_chirho, given_insols_chirho) =
                        tcs_chirho.has_given_eqs_chirho(level_chirho);
                    Ok((has_given_eqs_chirho, given_insols_chirho, residual_chirho))
                },
            )?;
        residual_chirho.add_insols_chirho(given_insols_chirho);
        implication_chirho.ic_given_eqs_chirho = has_given_eqs_chirho;
        implication_chirho.ic_wanted_chirho = residual_chirho;
        set_implication_status_chirho(&mut implication_chirho);
        Ok(implication_chirho)
    }
}

/// `setImplicationStatus`.
pub(super) fn set_implication_status_chirho(implication_chirho: &mut ImplicationChirho) {
    let solved_chirho = implication_chirho.ic_wanted_chirho.is_solved_chirho();
    find_needed_ev_vars_chirho(implication_chirho);
    implication_chirho.ic_status_chirho =
        if implication_chirho.ic_wanted_chirho.is_insoluble_chirho() {
            ImplicStatusChirho::IcInsolubleChirho
        } else if !solved_chirho {
            ImplicStatusChirho::IcUnsolvedChirho
        } else if has_bad_telescope_chirho(implication_chirho) {
            ImplicStatusChirho::IcBadTelescopeChirho
        } else {
            ImplicStatusChirho::IcSolvedChirho {
                ics_dead_chirho: find_redundant_givens_chirho(implication_chirho),
            }
        };
    prune_implications_chirho(&mut implication_chirho.ic_wanted_chirho);
}

/// `pruneImplications`: those with nothing to report go.
fn prune_implications_chirho(wanted_chirho: &mut WantedConstraintsChirho) {
    wanted_chirho.wc_impl_chirho.retain(|implication_chirho| {
        !(matches!(&implication_chirho.ic_status_chirho, ImplicStatusChirho::IcSolvedChirho { ics_dead_chirho } if ics_dead_chirho.is_empty())
            && implication_chirho.ic_wanted_chirho.wc_impl_chirho.is_empty())
    });
}

/// `findRedundantGivens`, after Note [Redundant constraints in instance decls] and Note
/// [Tracking redundant constraints].
fn find_redundant_givens_chirho(implication_chirho: &ImplicationChirho) -> Vec<EvVarChirho> {
    if !warn_redundant_givens_chirho(implication_chirho.ic_info_chirho) {
        return Vec::new();
    }
    let in_instance_decl_chirho = matches!(
        implication_chirho.ic_info_chirho,
        SkolemInfoAnonChirho::InstSkolChirho(..)
    );
    let givens_chirho = &implication_chirho.ic_given_chirho;
    let is_improving_chirho = |given_chirho: EvVarChirho| {
        let pred_chirho = given_chirho.type_chirho();
        is_improvement_pred_chirho(pred_chirho)
            || trans_super_classes_chirho(pred_chirho)
                .into_iter()
                .any(is_improvement_pred_chirho)
    };
    let is_used_chirho = |given_chirho: &EvVarChirho| {
        is_top_level_user_type_error_chirho(given_chirho.type_chirho())
            || implication_chirho
                .ic_need_chirho
                .ens_fvs_chirho
                .contains_chirho(*given_chirho)
            || (in_instance_decl_chirho && is_improving_chirho(*given_chirho))
    };
    let unused_chirho: Vec<EvVarChirho> = givens_chirho
        .iter()
        .copied()
        .filter(|given_chirho| !is_used_chirho(given_chirho))
        .collect();
    if !unused_chirho.is_empty() || in_instance_decl_chirho {
        return unused_chirho;
    }
    let minimal_chirho = mk_minimal_by_scs_chirho(
        |given_chirho: &EvVarChirho| given_chirho.type_chirho(),
        givens_chirho,
    );
    givens_chirho
        .iter()
        .copied()
        .filter(|given_chirho| !minimal_chirho.contains(given_chirho))
        .collect()
}

/// `warnRedundantGivens`.
fn warn_redundant_givens_chirho(info_chirho: &SkolemInfoAnonChirho) -> bool {
    match info_chirho {
        SkolemInfoAnonChirho::SigSkolChirho(
            UserTypeCtxtChirho::FunSigCtxtChirho(_, report_chirho)
            | UserTypeCtxtChirho::ExprSigCtxtChirho(report_chirho),
            ..,
        ) => matches!(
            report_chirho,
            ReportRedundantConstraintsChirho::WantRrcChirho(_)
        ),
        SkolemInfoAnonChirho::InstSkolChirho(from_chirho, _) => {
            matches!(from_chirho, ClsInstOrQcChirho::IsClsInstChirho)
        }
        _ => false,
    }
}

/// `checkBadTelescope`: whether a kind mentions a variable that is bound further to the
/// right.
fn has_bad_telescope_chirho(implication_chirho: &ImplicationChirho) -> bool {
    if !check_telescope_skol_chirho(implication_chirho.ic_info_chirho) {
        return false;
    }
    let mut later_chirho = TyVarSetChirho::default();
    implication_chirho
        .ic_skols_chirho
        .iter()
        .rev()
        .any(|skolem_chirho| {
            let skolem_chirho = zonk_ty_var_kind_chirho(*skolem_chirho);
            let bad_chirho = ty_co_vars_of_type_chirho(skolem_chirho.kind_chirho())
                .intersects_chirho(&later_chirho);
            later_chirho.insert_chirho(skolem_chirho);
            bad_chirho
        })
}

/// `neededEvVars`: which givens the evidence uses in the end. Bindings from givens that
/// nothing uses go.
fn find_needed_ev_vars_chirho(implication_chirho: &mut ImplicationChirho) {
    for inner_chirho in &implication_chirho.ic_wanted_chirho.wc_impl_chirho {
        let mut need_chirho = inner_chirho.ic_need_chirho.clone();
        need_chirho.remove_givens_chirho(&inner_chirho.ic_given_chirho);
        implication_chirho
            .ic_need_implic_chirho
            .union_chirho(&need_chirho);
    }
    let mut seeds_chirho = implication_chirho
        .ic_need_implic_chirho
        .ens_fvs_chirho
        .clone();
    for co_chirho in implication_chirho.ic_binds_chirho.co_uses_chirho() {
        seeds_chirho.extend(co_chirho.co_vars_chirho().iter().copied());
    }
    let need_chirho = implication_chirho
        .ic_binds_chirho
        .change_binds_chirho(|binds_chirho| {
            for bind_chirho in binds_chirho.iter_chirho() {
                if !matches!(
                    bind_chirho.eb_info_chirho,
                    EvBindInfoChirho::EvBindGivenChirho
                ) {
                    bind_chirho
                        .eb_rhs_chirho
                        .add_needed_chirho(&mut seeds_chirho);
                }
            }
            let mut fvs_chirho = needed_givens_chirho(binds_chirho, seeds_chirho);
            let mut dms_chirho = needed_givens_chirho(
                binds_chirho,
                implication_chirho
                    .ic_need_implic_chirho
                    .ens_dms_chirho
                    .clone(),
            );
            let mut all_needs_chirho = fvs_chirho.clone();
            all_needs_chirho.union_chirho(&dms_chirho);
            binds_chirho.retain_chirho(|bind_chirho| {
                !matches!(
                    bind_chirho.eb_info_chirho,
                    EvBindInfoChirho::EvBindGivenChirho
                ) || all_needs_chirho.contains_chirho(bind_chirho.eb_lhs_chirho)
            });
            if matches!(
                implication_chirho.ic_info_chirho,
                SkolemInfoAnonChirho::MethSkolChirho(_, true)
            ) {
                // What a default method needs is no reason for the class to need it.
                binds_chirho.remove_bound_chirho(&mut all_needs_chirho);
                return EvNeedSetChirho {
                    ens_dms_chirho: all_needs_chirho,
                    ens_fvs_chirho: IdSetChirho::default(),
                };
            }
            binds_chirho.remove_bound_chirho(&mut fvs_chirho);
            binds_chirho.remove_bound_chirho(&mut dms_chirho);
            EvNeedSetChirho {
                ens_dms_chirho: dms_chirho,
                ens_fvs_chirho: fvs_chirho,
            }
        });
    implication_chirho.ic_need_chirho = need_chirho;
}

/// `findNeededGivenEvVars`: what these need, through the bindings made from givens.
fn needed_givens_chirho(binds_chirho: &EvBindMapChirho, seeds_chirho: IdSetChirho) -> IdSetChirho {
    let mut all_needs_chirho = seeds_chirho;
    let mut to_visit_chirho: Vec<u32> = all_needs_chirho.uniques_chirho().collect();
    while let Some(unique_chirho) = to_visit_chirho.pop() {
        let Some(bind_chirho) = binds_chirho.get_unique_chirho(unique_chirho) else {
            continue;
        };
        if matches!(
            bind_chirho.eb_info_chirho,
            EvBindInfoChirho::EvBindGivenChirho
        ) {
            let mut needs_chirho = IdSetChirho::default();
            bind_chirho
                .eb_rhs_chirho
                .add_needed_chirho(&mut needs_chirho);
            to_visit_chirho.extend(
                needs_chirho
                    .uniques_chirho()
                    .filter(|unique_chirho| all_needs_chirho.insert_unique_chirho(*unique_chirho)),
            );
        }
    }
    all_needs_chirho
}
