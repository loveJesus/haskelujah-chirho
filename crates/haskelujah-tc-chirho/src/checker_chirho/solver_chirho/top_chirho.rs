// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Where the solver is called from: the end of a module, a kind that has to be known now, an
//! ambiguity check, and the pattern-match checker's questions.
//! The first part of `compiler/GHC/Tc/Solver.hs`.
//!
//! GHC finds out as well whether a module could have been marked `Safe`; that is not done.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::inert_chirho::InertSetChirho;
use super::monad_chirho::TcSChirho;
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtLocChirho, CtOriginChirho, DelayedErrorChirho, EvBindChirho, EvVarChirho,
    HasGivenEqsChirho, ImplicationChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::monad_chirho::{FailedChirho, TcMChirho, TcResultChirho};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, TcLevelChirho, TyVarChirho, TyVarSetChirho, TypeChirho,
    ty_co_vars_of_type_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_wc_chirho;

impl TcSChirho<'_> {
    /// `simplifyTopWanteds`.
    fn simplify_top_wanteds_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let wanted_chirho =
            self.nest_chirho(|tcs_chirho| tcs_chirho.solve_wanteds_chirho(wanted_chirho))?;
        self.try_defaulting_chirho(wanted_chirho)
    }
}

impl TcMChirho<'_> {
    /// `captureTopConstraints`: what a failed action wanted is reported before it fails.
    pub fn capture_top_constraints_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, WantedConstraintsChirho)> {
        let (result_chirho, wanted_chirho) = self.try_capture_constraints_chirho(action_chirho);
        match result_chirho {
            Ok(value_chirho) => Ok((value_chirho, wanted_chirho)),
            Err(failed_chirho) => {
                self.simplify_top_chirho(wanted_chirho)?;
                Err(failed_chirho)
            }
        }
    }

    /// `simplifyTop`: solves what is left at the top and reports what cannot be solved. The
    /// evidence bindings belong to the module.
    pub fn simplify_top_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<Vec<EvBindChirho>> {
        let (residual_chirho, ev_binds_chirho) =
            self.run_tcs_chirho(|tcs_chirho| tcs_chirho.simplify_top_wanteds_chirho(wanted_chirho));
        let mut binds_chirho: Vec<EvBindChirho> = ev_binds_chirho
            .with_binds_chirho(|binds_chirho| binds_chirho.iter_chirho().cloned().collect());
        binds_chirho.extend(self.report_unsolved_chirho(residual_chirho?));
        Ok(binds_chirho)
    }

    /// `simplifyTopImplic`.
    pub fn simplify_top_implications_chirho(
        self,
        implications_chirho: Vec<ImplicationChirho>,
    ) -> TcResultChirho<()> {
        let binds_chirho = self.simplify_top_chirho(
            WantedConstraintsChirho::implications_chirho(implications_chirho),
        )?;
        debug_assert!(
            binds_chirho.is_empty(),
            "implications have their own bindings"
        );
        Ok(())
    }

    /// `pushLevelAndSolveEqualities`.
    pub fn push_level_and_solve_equalities_chirho<T>(
        self,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        let (level_chirho, wanted_chirho, value_chirho) =
            self.push_level_and_solve_equalities_x_chirho(action_chirho)?;
        self.report_unsolved_equalities_chirho(
            info_chirho,
            skolems_chirho,
            level_chirho,
            wanted_chirho,
        )?;
        Ok(value_chirho)
    }

    /// `pushLevelAndSolveEqualitiesX`.
    pub fn push_level_and_solve_equalities_x_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(TcLevelChirho, WantedConstraintsChirho, T)> {
        let (level_chirho, (wanted_chirho, value_chirho)) =
            self.push_level_chirho(|tc_chirho| {
                let (value_chirho, wanted_chirho) =
                    tc_chirho.capture_constraints_chirho(action_chirho)?;
                let wanted_chirho = tc_chirho.run_tcs_equalities_chirho(|tcs_chirho| {
                    tcs_chirho.simplify_top_wanteds_chirho(wanted_chirho)
                })?;
                Ok((wanted_chirho, value_chirho))
            })?;
        Ok((level_chirho, wanted_chirho, value_chirho))
    }

    /// `solveEqualities`: what cannot be solved yet goes on outside.
    pub fn solve_equalities_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        let (value_chirho, wanted_chirho) = self.capture_constraints_chirho(action_chirho)?;
        self.simplify_and_emit_flat_chirho(wanted_chirho)?;
        Ok(value_chirho)
    }

    /// `simplifyAndEmitFlatConstraints`.
    pub fn simplify_and_emit_flat_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<()> {
        let mut wanted_chirho = self.run_tcs_equalities_chirho(|tcs_chirho| {
            tcs_chirho.solve_wanteds_chirho(wanted_chirho)
        })?;
        zonk_wc_chirho(&mut wanted_chirho);
        let mut floated_chirho = (Vec::new(), Vec::new());
        if !float_kind_equalities_chirho(
            &wanted_chirho,
            &TyVarSetChirho::default(),
            &mut floated_chirho,
        ) {
            let level_chirho = self.level_chirho().push_chirho();
            let implication_chirho = self.build_tv_implication_chirho(
                &SkolemInfoAnonChirho::UnkSkolChirho,
                &[],
                level_chirho,
                wanted_chirho,
            );
            self.emit_implication_chirho(implication_chirho);
            return Err(FailedChirho);
        }
        let (simples_chirho, errors_chirho) = floated_chirho;
        let mut vars_chirho = TyVarSetChirho::default();
        for ct_chirho in &simples_chirho {
            vars_chirho.union_chirho(&ty_co_vars_of_type_chirho(ct_chirho.pred_chirho()));
        }
        self.promote_ty_var_set_chirho(&vars_chirho);
        for error_chirho in errors_chirho {
            self.emit_delayed_error_chirho(error_chirho);
        }
        self.emit_simples_chirho(simples_chirho);
        Ok(())
    }

    /// `reportUnsolvedEqualities`.
    pub fn report_unsolved_equalities_chirho(
        self,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        level_chirho: TcLevelChirho,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<()> {
        if wanted_chirho.is_empty_chirho() {
            return Ok(());
        }
        self.check_no_errs_chirho(|tc_chirho| {
            let implication_chirho = tc_chirho.build_tv_implication_chirho(
                info_chirho,
                skolems_chirho,
                level_chirho,
                wanted_chirho,
            );
            tc_chirho.report_all_unsolved_chirho(WantedConstraintsChirho::implications_chirho(
                vec![implication_chirho],
            ));
            Ok(())
        })
    }

    /// `simplifyAmbiguityCheck`.
    pub fn simplify_ambiguity_check_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<()> {
        let (residual_chirho, _) = self.run_tcs_chirho(|tcs_chirho| {
            let wanted_chirho = tcs_chirho.solve_wanteds_chirho(wanted_chirho)?;
            tcs_chirho.try_defaulting_for_ambiguity_check_chirho(wanted_chirho)
        });
        self.report_unsolved_chirho(residual_chirho?);
        Ok(())
    }

    /// `tcCheckGivens`: the inert set with these givens as well, unless they contradict.
    pub fn check_givens_chirho(
        self,
        inerts_chirho: InertSetChirho,
        givens_chirho: &[EvVarChirho],
    ) -> TcResultChirho<Option<InertSetChirho>> {
        let (consistent_chirho, inerts_chirho) =
            self.run_tcs_inerts_chirho(inerts_chirho, |tcs_chirho| {
                let loc_chirho = CtLocChirho::given_chirho(
                    TcLevelChirho::TOP_CHIRHO,
                    &SkolemInfoAnonChirho::UnkSkolChirho,
                    &self.ct_loc_env_chirho(),
                );
                tcs_chirho.solve_simple_givens_chirho(CtChirho::givens_chirho(
                    &loc_chirho,
                    givens_chirho,
                ))?;
                if !tcs_chirho.inert_insols_chirho().is_empty() {
                    return Ok(false);
                }
                // `try_harder`.
                let supers_chirho = tcs_chirho
                    .make_super_classes_chirho(tcs_chirho.take_pending_given_scs_chirho());
                tcs_chirho.solve_simple_givens_chirho(supers_chirho)?;
                Ok(tcs_chirho.inert_insols_chirho().is_empty())
            });
        Ok(consistent_chirho?.then_some(inerts_chirho))
    }

    /// `tcCheckWanteds`: whether all of these follow.
    pub fn check_wanteds_chirho(
        self,
        inerts_chirho: InertSetChirho,
        theta_chirho: &[PredTypeChirho],
    ) -> TcResultChirho<bool> {
        let wanted_chirho = WantedConstraintsChirho::simple_chirho(
            self.new_wanteds_chirho(&CtOriginChirho::PatCheckOriginChirho, theta_chirho),
        );
        let (solved_chirho, _) = self.run_tcs_inerts_chirho(inerts_chirho, |tcs_chirho| {
            Ok(tcs_chirho
                .solve_wanteds_chirho(wanted_chirho)?
                .is_solved_chirho())
        });
        solved_chirho
    }

    /// `tcNormalise`.
    pub fn normalise_chirho(
        self,
        inerts_chirho: InertSetChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<TypeChirho> {
        let loc_chirho = self.ct_loc_chirho(CtOriginChirho::PatCheckOriginChirho, None);
        self.run_tcs_inerts_chirho(inerts_chirho, |tcs_chirho| {
            tcs_chirho.rewrite_type_chirho(&loc_chirho, ty_chirho)
        })
        .0
    }
}

/// `floatKindEqualities`: takes the constraints out of the implications, or says no: if one is
/// insoluble, or mentions a skolem that an implication binds, or may need a given equality.
fn float_kind_equalities_chirho(
    wanted_chirho: &WantedConstraintsChirho,
    trapping_chirho: &TyVarSetChirho,
    floated_chirho: &mut (Vec<CtChirho>, Vec<DelayedErrorChirho>),
) -> bool {
    let floats_chirho = |ct_chirho: &CtChirho| {
        !ct_chirho.is_insoluble_chirho()
            && ty_co_vars_of_type_chirho(ct_chirho.pred_chirho())
                .is_disjoint_chirho(trapping_chirho)
    };
    if !wanted_chirho.wc_simple_chirho.iter().all(floats_chirho) {
        return false;
    }
    floated_chirho
        .0
        .extend(wanted_chirho.wc_simple_chirho.iter().cloned());
    floated_chirho
        .1
        .extend(wanted_chirho.wc_errors_chirho.iter().cloned());
    wanted_chirho
        .wc_impl_chirho
        .iter()
        .all(|implication_chirho| {
            let mut trapping_chirho = trapping_chirho.clone();
            for skolem_chirho in &implication_chirho.ic_skols_chirho {
                trapping_chirho.insert_chirho(*skolem_chirho);
            }
            let before_chirho = floated_chirho.0.len();
            !implication_chirho.ic_status_chirho.is_insoluble_chirho()
                && float_kind_equalities_chirho(
                    &implication_chirho.ic_wanted_chirho,
                    &trapping_chirho,
                    floated_chirho,
                )
                && (floated_chirho.0.len() == before_chirho
                    || implication_chirho.ic_given_eqs_chirho
                        != HasGivenEqsChirho::MaybeGivenEqsChirho)
        })
}
