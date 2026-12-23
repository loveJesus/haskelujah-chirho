// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The loop of the solver: simple constraints, then the implications under them, again for as
//! long as something was learnt. `compiler/GHC/Tc/Solver/Solve.hs`.
//!
//! There are no type-checker plugins, so that nothing runs where GHC calls them.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::convert::Infallible;

use super::evidence_chirho::MaybeNewChirho;
use super::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtIrredReasonChirho, DelayedErrorChirho, DictCtChirho,
    EvExprChirho, EvTermChirho, HoleSortChirho, ImplicationChirho, IrredCtChirho,
    WantedConstraintsChirho, take_pending_wanted_scs_chirho,
};
use crate::checker_chirho::monad_chirho::{
    FailedChirho, TcMChirho, TcResultChirho, TcRnMessageChirho,
};
use crate::checker_chirho::things_chirho::{PredChirho, classify_pred_type_chirho};
use crate::checker_chirho::zonk_chirho::zonk_wc_chirho;

impl TcMChirho<'_> {
    /// `simplifyWantedsTcM`.
    pub fn simplify_wanteds_chirho(
        self,
        wanted_chirho: Vec<CtEvidenceChirho>,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let (residual_chirho, _) = self.run_tcs_chirho(|tcs_chirho| {
            tcs_chirho.solve_wanteds_chirho(WantedConstraintsChirho::simple_chirho(wanted_chirho))
        });
        let mut residual_chirho = residual_chirho?;
        zonk_wc_chirho(&mut residual_chirho);
        Ok(residual_chirho)
    }
}

impl TcSChirho<'_> {
    /// `solveWanteds`.
    pub fn solve_wanteds_chirho(
        self,
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let errors_chirho = std::mem::take(&mut wanted_chirho.wc_errors_chirho);
        let mut residual_chirho = self.simplify_loop_chirho(wanted_chirho)?;
        residual_chirho.wc_errors_chirho = self.simplify_delayed_errors_chirho(errors_chirho)?;
        Ok(residual_chirho)
    }

    /// `simplify_loop` and `maybe_simplify_again`, after Note [The solveWanteds main loop].
    fn simplify_loop_chirho(
        self,
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let mut redo_implications_chirho = true;
        for iteration_chirho in 1u32.. {
            if wanted_chirho.is_solved_chirho() {
                return Ok(wanted_chirho);
            }
            let WantedConstraintsChirho {
                wc_simple_chirho,
                wc_impl_chirho,
                ..
            } = wanted_chirho;
            let (unified_chirho, simple_chirho) = self.report_unifications_chirho(|tcs_chirho| {
                tcs_chirho.solve_simple_wanteds_chirho(wc_simple_chirho)
            });
            wanted_chirho = simple_chirho?;
            wanted_chirho.wc_impl_chirho.extend(
                if redo_implications_chirho || unified_chirho > 0 {
                    self.solve_nested_implications_chirho(wc_impl_chirho)?
                } else {
                    wc_impl_chirho
                },
            );
            let unified_outside_chirho = self.reset_unification_flag_chirho();
            if iteration_chirho > self.tc_chirho.top_chirho.solver_iterations_chirho {
                self.tc_chirho.add_err_chirho(
                    TcRnMessageChirho::SimplifierTooManyIterationsChirho(wanted_chirho.clone()),
                );
                return Ok(wanted_chirho);
            }
            if unified_outside_chirho {
                redo_implications_chirho = true;
                continue;
            }
            if !wanted_chirho.super_classes_might_help_chirho() {
                return Ok(wanted_chirho);
            }
            let pending_given_chirho = self.take_pending_given_scs_chirho();
            let pending_wanted_chirho =
                take_pending_wanted_scs_chirho(&mut wanted_chirho.wc_simple_chirho);
            if pending_given_chirho.is_empty() && pending_wanted_chirho.is_empty() {
                return Ok(wanted_chirho);
            }
            redo_implications_chirho = !pending_given_chirho.is_empty();
            let new_given_chirho = self.make_super_classes_chirho(pending_given_chirho);
            let new_wanted_chirho = self.make_super_classes_chirho(pending_wanted_chirho);
            self.solve_simple_givens_chirho(new_given_chirho)?;
            wanted_chirho.wc_simple_chirho.extend(new_wanted_chirho);
        }
        unreachable!("the iterations are limited")
    }

    /// `solveNestedImplications`.
    fn solve_nested_implications_chirho(
        self,
        implications_chirho: Vec<ImplicationChirho>,
    ) -> TcResultChirho<Vec<ImplicationChirho>> {
        implications_chirho
            .into_iter()
            .map(|implication_chirho| self.solve_implication_chirho(implication_chirho))
            .collect()
    }

    /// `simplifyDelayedErrors`.
    fn simplify_delayed_errors_chirho(
        self,
        errors_chirho: Vec<DelayedErrorChirho>,
    ) -> TcResultChirho<Vec<DelayedErrorChirho>> {
        let mut left_chirho = Vec::with_capacity(errors_chirho.len());
        for error_chirho in errors_chirho {
            match error_chirho {
                DelayedErrorChirho::DeHoleChirho(mut hole_chirho) => {
                    if !matches!(
                        hole_chirho.hole_sort_chirho,
                        HoleSortChirho::ConstraintHoleChirho
                    ) {
                        hole_chirho.hole_ty_chirho = self.rewrite_type_chirho(
                            &hole_chirho.hole_loc_chirho,
                            hole_chirho.hole_ty_chirho,
                        )?;
                    }
                    left_chirho.push(DelayedErrorChirho::DeHoleChirho(hole_chirho));
                }
                DelayedErrorChirho::DeMultiplicityChirho(co_chirho, loc_chirho) => {
                    let co_chirho = co_chirho.zonk_chirho();
                    if !co_chirho.is_refl_chirho() {
                        left_chirho.push(DelayedErrorChirho::DeMultiplicityChirho(
                            co_chirho, loc_chirho,
                        ));
                    }
                }
                error_chirho @ DelayedErrorChirho::DeNotConcreteChirho { .. } => {
                    left_chirho.push(error_chirho)
                }
            }
        }
        Ok(left_chirho)
    }

    /// `solveSimpleGivens`: what they come to are the givens of everything inside.
    pub fn solve_simple_givens_chirho(self, givens_chirho: Vec<CtChirho>) -> TcResultChirho<()> {
        if givens_chirho.is_empty() {
            return Ok(());
        }
        self.solve_simples_chirho(givens_chirho)?;
        self.change_inerts_chirho(|inerts_chirho| {
            inerts_chirho.inert_givens_chirho = inerts_chirho.inert_cans_chirho.clone()
        });
        Ok(())
    }

    /// `solveSimpleWanteds`. The wanted constraints it leaves are not inert afterwards.
    pub fn solve_simple_wanteds_chirho(
        self,
        simples_chirho: Vec<CtChirho>,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        if simples_chirho.is_empty() {
            return Ok(WantedConstraintsChirho::default());
        }
        self.nest_chirho(|tcs_chirho| {
            tcs_chirho.solve_simples_chirho(simples_chirho)?;
            let (wc_simple_chirho, wc_impl_chirho) =
                tcs_chirho.solve_wanted_qcis_chirho(tcs_chirho.unsolved_inerts_chirho())?;
            Ok(WantedConstraintsChirho {
                wc_simple_chirho,
                wc_impl_chirho,
                ..WantedConstraintsChirho::default()
            })
        })
    }

    /// `solveSimples`.
    fn solve_simples_chirho(self, cts_chirho: Vec<CtChirho>) -> TcResultChirho<()> {
        self.emit_work_chirho(cts_chirho);
        while let Some(ct_chirho) =
            self.change_work_list_chirho(|list_chirho| list_chirho.pop_next_chirho())
        {
            self.solve_one_chirho(ct_chirho)?;
        }
        Ok(())
    }

    /// `solveOne`.
    pub(super) fn solve_one_chirho(self, mut ct_chirho: CtChirho) -> TcResultChirho<()> {
        loop {
            let Err(stop_chirho) = self.solve_ct_chirho(ct_chirho);
            match stop_chirho {
                StopChirho::StartAgainChirho(next_chirho) => ct_chirho = *next_chirho,
                StopChirho::SolvedChirho => return Ok(()),
                StopChirho::FailedChirho => {
                    return Err(FailedChirho);
                }
            }
        }
    }

    /// `solveCt`.
    fn solve_ct_chirho(self, ct_chirho: CtChirho) -> StageChirho<Infallible> {
        match ct_chirho {
            CtChirho::CNonCanonicalChirho(evidence_chirho) => self.solve_nc_chirho(evidence_chirho),
            CtChirho::CIrredCanChirho(irred_chirho) => {
                self.solve_nc_chirho(irred_chirho.ir_ev_chirho)
            }
            CtChirho::CEqCanChirho(eq_chirho) => self.solve_equality_chirho(
                eq_chirho.eq_ev_chirho,
                eq_chirho.eq_eq_rel_chirho,
                eq_chirho.eq_lhs_chirho.type_chirho(),
                eq_chirho.eq_rhs_chirho,
            ),
            CtChirho::CQuantCanChirho(mut instance_chirho) => {
                instance_chirho.qci_ev_chirho =
                    self.rewrite_evidence_chirho(instance_chirho.qci_ev_chirho)?;
                let pred_chirho =
                    classify_pred_type_chirho(instance_chirho.qci_ev_chirho.pred_chirho());
                let PredChirho::ForAllPredChirho(vars_chirho, theta_chirho, body_chirho) =
                    pred_chirho
                else {
                    unreachable!("{pred_chirho:?} was a quantified constraint");
                };
                instance_chirho.qci_tvs_chirho = vars_chirho;
                instance_chirho.qci_theta_chirho = theta_chirho;
                instance_chirho.qci_body_chirho = body_chirho;
                self.solve_for_all_chirho(instance_chirho)
            }
            CtChirho::CDictCanChirho(dict_chirho) => {
                let di_ev_chirho = self.rewrite_evidence_chirho(dict_chirho.di_ev_chirho)?;
                let pred_chirho = classify_pred_type_chirho(di_ev_chirho.pred_chirho());
                let PredChirho::ClassPredChirho(di_cls_chirho, di_tys_chirho) = pred_chirho else {
                    unreachable!("{pred_chirho:?} was a class constraint");
                };
                self.solve_dict_chirho(DictCtChirho {
                    di_ev_chirho,
                    di_cls_chirho,
                    di_tys_chirho,
                    di_pend_sc_chirho: dict_chirho.di_pend_sc_chirho,
                })
            }
        }
    }

    /// `solveNC`.
    fn solve_nc_chirho(self, evidence_chirho: CtEvidenceChirho) -> StageChirho<Infallible> {
        // Not rewritten before an equality is looked at: Note [Eager reflexivity check].
        if let PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) =
            classify_pred_type_chirho(evidence_chirho.pred_chirho())
        {
            return self.solve_equality_chirho(
                evidence_chirho,
                rel_chirho,
                left_chirho,
                right_chirho,
            );
        }
        let evidence_chirho = self.rewrite_evidence_chirho(evidence_chirho)?;
        match classify_pred_type_chirho(evidence_chirho.pred_chirho()) {
            PredChirho::ClassPredChirho(class_chirho, args_chirho) => {
                self.solve_dict_nc_chirho(evidence_chirho, class_chirho, args_chirho)
            }
            PredChirho::ForAllPredChirho(vars_chirho, theta_chirho, body_chirho) => self
                .solve_for_all_nc_chirho(evidence_chirho, vars_chirho, theta_chirho, body_chirho),
            PredChirho::IrredPredChirho(_) => self.solve_irred_chirho(IrredCtChirho {
                ir_ev_chirho: evidence_chirho,
                ir_reason_chirho: CtIrredReasonChirho::IrredShapeReasonChirho,
            }),
            PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) => {
                self.solve_equality_chirho(evidence_chirho, rel_chirho, left_chirho, right_chirho)
            }
        }
    }

    /// `rewriteEvidence`.
    fn rewrite_evidence_chirho(
        self,
        evidence_chirho: CtEvidenceChirho,
    ) -> StageChirho<CtEvidenceChirho> {
        let (reduction_chirho, new_rewriters_chirho) =
            self.rewrite_chirho(&evidence_chirho, evidence_chirho.pred_chirho())?;
        // `finish_rewrite`.
        let (co_chirho, pred_chirho) = (
            reduction_chirho.rd_co_chirho,
            reduction_chirho.rd_type_chirho,
        );
        if co_chirho.is_refl_chirho() {
            return Ok(evidence_chirho.with_pred_chirho(pred_chirho));
        }
        match &evidence_chirho {
            CtEvidenceChirho::CtGivenChirho(given_chirho) => Ok(self.new_given_chirho(
                given_chirho.ctev_loc_chirho.clone(),
                pred_chirho,
                EvTermChirho::cast_chirho(
                    EvExprChirho::VarChirho(given_chirho.ctev_evar_chirho),
                    &co_chirho,
                ),
            )),
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let rewriters_chirho = wanted_chirho
                    .ctev_rewriters_chirho
                    .union_chirho(&new_rewriters_chirho);
                let new_chirho = self.new_wanted_chirho(
                    &wanted_chirho.ctev_loc_chirho,
                    &rewriters_chirho,
                    pred_chirho,
                );
                self.set_wanted_ev_term_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    true,
                    EvTermChirho::cast_chirho(new_chirho.expr_chirho(), &co_chirho),
                );
                match new_chirho {
                    MaybeNewChirho::FreshChirho(evidence_chirho) => Ok(evidence_chirho),
                    MaybeNewChirho::CachedChirho(_) => Err(StopChirho::SolvedChirho),
                }
            }
        }
    }
}
