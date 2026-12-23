// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! New constraints and evidence in the solver, and calls of the unifier from it: the rest of
//! `compiler/GHC/Tc/Solver/Monad.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;

use super::monad_chirho::TcSChirho;
use crate::checker_chirho::constraint_chirho::{
    CheckTyEqResultChirho, CoercionChirho, CoercionHoleChirho, CtChirho, CtEvidenceChirho,
    CtIrredReasonChirho, CtLocChirho, CtOriginChirho, EvBindChirho, EvExprChirho, EvTermChirho,
    EvVarChirho, GivenCtChirho, IrredCtChirho, ReductionChirho, RewriterSetChirho, TcEvDestChirho,
};
use crate::checker_chirho::environment_chirho::reduce_ty_fam_app_maybe_chirho;
use crate::checker_chirho::instance_chirho::FunDepEqnChirho;
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho, TcRnMessageChirho};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, EqRelChirho, PredChirho, TyConChirho, classify_pred_type_chirho,
    mk_eq_pred_chirho, mk_nom_eq_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SubstChirho, TyVarChirho, TypeChirho, eq_type_chirho, mk_ty_var_ty_chirho,
    ty_co_vars_of_type_chirho,
};
use crate::checker_chirho::utils_chirho::{
    PuResultChirho, TyEqCheckerChirho, TyEqFamAppChirho, TyEqFlagsChirho, UnifyEnvChirho,
};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;
use haskelujah_syntax_chirho::hs_chirho::RoleChirho;

/// `MaybeNew`: a wanted constraint, or the evidence that was there already.
#[derive(Clone, Debug)]
pub enum MaybeNewChirho {
    FreshChirho(CtEvidenceChirho),
    CachedChirho(EvExprChirho),
}

impl MaybeNewChirho {
    /// `getEvExpr`.
    pub fn expr_chirho(&self) -> EvExprChirho {
        match self {
            Self::FreshChirho(evidence_chirho) => evidence_chirho.expr_chirho(),
            Self::CachedChirho(known_chirho) => known_chirho.clone(),
        }
    }

    /// `freshGoals`.
    pub fn fresh_chirho(self) -> Option<CtEvidenceChirho> {
        match self {
            Self::FreshChirho(evidence_chirho) => Some(evidence_chirho),
            Self::CachedChirho(_) => None,
        }
    }
}

/// What a call of the unifier gives: its result, the equalities it put off and the variables
/// it solved.
pub struct UnifiedChirho<T> {
    pub result_chirho: T,
    pub deferred_chirho: Vec<CtChirho>,
    pub vars_chirho: Vec<TyVarChirho>,
}

impl TcSChirho<'_> {
    /// `setWantedEq`.
    pub fn set_wanted_eq_chirho(self, dest_chirho: TcEvDestChirho, co_chirho: CoercionChirho) {
        match dest_chirho {
            TcEvDestChirho::HoleDestChirho(hole_chirho) => {
                self.ev_binds_chirho().add_co_use_chirho(co_chirho.clone());
                self.fill_coercion_hole_chirho(hole_chirho, co_chirho);
            }
            TcEvDestChirho::EvVarDestChirho(var_chirho) => {
                unreachable!("{var_chirho:?} is not for an equality")
            }
        }
    }

    /// `setWantedEvTerm`.
    pub fn set_wanted_ev_term_chirho(
        self,
        dest_chirho: TcEvDestChirho,
        canonical_chirho: bool,
        term_chirho: EvTermChirho,
    ) {
        match dest_chirho {
            TcEvDestChirho::HoleDestChirho(hole_chirho) => {
                match term_chirho.coercion_maybe_chirho() {
                    Some(co_chirho) => {
                        self.ev_binds_chirho().add_co_use_chirho(co_chirho.clone());
                        self.fill_coercion_hole_chirho(hole_chirho, co_chirho);
                    }
                    None => {
                        let var_chirho = hole_chirho.co_var_chirho();
                        self.ev_binds_chirho()
                            .add_bind_chirho(EvBindChirho::wanted_chirho(
                                var_chirho,
                                true,
                                term_chirho,
                            ));
                        self.fill_coercion_hole_chirho(
                            hole_chirho,
                            CoercionChirho::co_var_chirho(var_chirho),
                        );
                    }
                }
            }
            TcEvDestChirho::EvVarDestChirho(var_chirho) => {
                self.ev_binds_chirho()
                    .add_bind_chirho(EvBindChirho::wanted_chirho(
                        var_chirho,
                        canonical_chirho,
                        term_chirho,
                    ));
            }
        }
    }

    /// `setEvBindIfWanted`.
    pub fn set_ev_bind_if_wanted_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        canonical_chirho: bool,
        term_chirho: EvTermChirho,
    ) {
        if let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = evidence_chirho {
            self.set_wanted_ev_term_chirho(
                wanted_chirho.ctev_dest_chirho,
                canonical_chirho,
                term_chirho,
            );
        }
    }

    /// `fillCoercionHole`, and `kickOutAfterFillingCoercionHole`: equalities that waited for
    /// it may be solvable by unifying now.
    fn fill_coercion_hole_chirho(self, hole_chirho: CoercionHoleChirho, co_chirho: CoercionChirho) {
        hole_chirho.fill_chirho(co_chirho);
        let (kicked_chirho, waiting_chirho) = self.change_cans_chirho(|cans_chirho| {
            let kicked_chirho = cans_chirho.inert_eqs_chirho.partition_chirho(|eq_chirho| {
                match (&eq_chirho.eq_ev_chirho, eq_chirho.eq_lhs_chirho) {
                    (
                        CtEvidenceChirho::CtWantedChirho(wanted_chirho),
                        CanEqLhsChirho::TyVarLhsChirho(var_chirho),
                    ) => {
                        var_chirho.is_meta_ty_var_chirho()
                            && wanted_chirho
                                .ctev_rewriters_chirho
                                .contains_chirho(hole_chirho)
                    }
                    _ => false,
                }
            });
            // An equality that waits until its sides are of one kind.
            let waiting_chirho: Vec<IrredCtChirho> = cans_chirho
                .inert_irreds_chirho
                .iter()
                .filter(|irred_chirho| {
                    irred_chirho.ir_reason_chirho == CtIrredReasonChirho::HeteroKindsReasonChirho
                        && irred_chirho
                            .ir_ev_chirho
                            .rewriters_chirho()
                            .contains_chirho(hole_chirho)
                })
                .cloned()
                .collect();
            for irred_chirho in &waiting_chirho {
                cans_chirho.del_irred_chirho(irred_chirho);
            }
            (kicked_chirho, waiting_chirho)
        });
        if !kicked_chirho.is_empty() {
            self.change_work_list_chirho(|list_chirho| {
                list_chirho.push_rewritten_eqs_chirho(kicked_chirho)
            });
        }
        self.emit_work_chirho(
            waiting_chirho
                .into_iter()
                .map(CtChirho::CIrredCanChirho)
                .collect(),
        );
    }

    /// `newBoundEvVarId`.
    pub fn new_bound_ev_var_chirho(
        self,
        pred_chirho: PredTypeChirho,
        term_chirho: EvTermChirho,
    ) -> EvVarChirho {
        let var_chirho = self.tc_chirho.new_ev_var_chirho(pred_chirho);
        self.ev_binds_chirho()
            .add_bind_chirho(EvBindChirho::given_chirho(var_chirho, term_chirho));
        var_chirho
    }

    /// `newGivenEvVar`.
    pub fn new_given_chirho(
        self,
        ctev_loc_chirho: CtLocChirho,
        ctev_pred_chirho: PredTypeChirho,
        term_chirho: EvTermChirho,
    ) -> CtEvidenceChirho {
        CtEvidenceChirho::CtGivenChirho(GivenCtChirho {
            ctev_pred_chirho,
            ctev_evar_chirho: self.new_bound_ev_var_chirho(ctev_pred_chirho, term_chirho),
            ctev_loc_chirho,
        })
    }

    /// `emitNewGivens`: equalities between these types with this evidence.
    pub fn emit_new_givens_chirho(
        self,
        loc_chirho: &CtLocChirho,
        equalities_chirho: Vec<(EqRelChirho, TypeChirho, TypeChirho, CoercionChirho)>,
    ) {
        let givens_chirho: Vec<_> = equalities_chirho
            .into_iter()
            .filter(|(_, left_chirho, right_chirho, _)| {
                !eq_type_chirho(*left_chirho, *right_chirho)
            })
            .map(|(rel_chirho, left_chirho, right_chirho, co_chirho)| {
                self.new_given_chirho(
                    loc_chirho.clone(),
                    mk_eq_pred_chirho(rel_chirho, left_chirho, right_chirho),
                    EvTermChirho::coercion_chirho(co_chirho),
                )
            })
            .collect();
        self.emit_work_nc_chirho(givens_chirho);
    }

    /// `newWantedEq`.
    pub fn new_wanted_eq_chirho(
        self,
        loc_chirho: &CtLocChirho,
        rewriters_chirho: &RewriterSetChirho,
        rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> (CtEvidenceChirho, CoercionChirho) {
        let evidence_chirho = self.tc_chirho.new_wanted_with_chirho(
            loc_chirho.clone(),
            rewriters_chirho.clone(),
            mk_eq_pred_chirho(rel_chirho, left_chirho, right_chirho),
        );
        let co_chirho = evidence_chirho.coercion_chirho();
        (evidence_chirho, co_chirho)
    }

    /// `emitNewWantedEq`.
    pub fn emit_new_wanted_eq_chirho(
        self,
        loc_chirho: &CtLocChirho,
        rewriters_chirho: &RewriterSetChirho,
        rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        let (evidence_chirho, co_chirho) = self.new_wanted_eq_chirho(
            loc_chirho,
            rewriters_chirho,
            rel_chirho,
            left_chirho,
            right_chirho,
        );
        self.change_work_list_chirho(|list_chirho| {
            list_chirho.push_eq_chirho(
                rewriters_chirho,
                CtChirho::CNonCanonicalChirho(evidence_chirho),
            )
        });
        co_chirho
    }

    /// `newWantedNC`: without looking for one that is there already.
    pub fn new_wanted_nc_chirho(
        self,
        loc_chirho: &CtLocChirho,
        rewriters_chirho: &RewriterSetChirho,
        pred_chirho: PredTypeChirho,
    ) -> CtEvidenceChirho {
        self.tc_chirho.new_wanted_with_chirho(
            loc_chirho.clone(),
            rewriters_chirho.clone(),
            pred_chirho,
        )
    }

    /// `newWanted`.
    pub fn new_wanted_chirho(
        self,
        loc_chirho: &CtLocChirho,
        rewriters_chirho: &RewriterSetChirho,
        pred_chirho: PredTypeChirho,
    ) -> MaybeNewChirho {
        if let PredChirho::ClassPredChirho(class_chirho, args_chirho) =
            classify_pred_type_chirho(pred_chirho)
            && let Some(known_chirho) = self.with_inerts_chirho(|inerts_chirho| {
                inerts_chirho
                    .lookup_solved_dict_chirho(class_chirho, args_chirho)
                    .map(CtEvidenceChirho::expr_chirho)
            })
        {
            return MaybeNewChirho::CachedChirho(known_chirho);
        }
        MaybeNewChirho::FreshChirho(self.new_wanted_nc_chirho(
            loc_chirho,
            rewriters_chirho,
            pred_chirho,
        ))
    }

    /// `checkReductionDepth`.
    pub fn check_reduction_depth_chirho(
        self,
        loc_chirho: &CtLocChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<()> {
        if loc_chirho.ctl_depth_chirho <= self.tc_chirho.top_chirho.reduction_depth_chirho {
            return Ok(());
        }
        // `solverDepthError`.
        self.tc_chirho.set_ct_loc_chirho(loc_chirho, |tc_chirho| {
            tc_chirho.fail_with_chirho(TcRnMessageChirho::SolverDepthErrorChirho(
                zonk_tc_type_chirho(ty_chirho),
                loc_chirho.ctl_depth_chirho,
            ))
        })
    }

    /// `matchFam`.
    pub fn match_fam_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<ReductionChirho> {
        reduce_ty_fam_app_maybe_chirho(
            &self.tc_chirho.gbl_chirho.tcg_fam_inst_env_chirho,
            RoleChirho::NominalChirho,
            family_chirho,
            args_chirho,
        )
        .map(|ty_chirho| ReductionChirho::new_chirho(CoercionChirho::axiom_chirho(), ty_chirho))
    }

    /// `wrapUnifierX`.
    pub fn wrap_unifier_x_chirho<T>(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        unify_chirho: impl FnOnce(TcMChirho<'_>, &UnifyEnvChirho<'_>) -> T,
    ) -> UnifiedChirho<T> {
        let deferred_chirho = RefCell::default();
        let unified_chirho = RefCell::default();
        let result_chirho = unify_chirho(
            self.tc_chirho,
            &UnifyEnvChirho {
                u_role_chirho: rel_chirho.role_chirho(),
                u_loc_chirho: evidence_chirho.loc_chirho().clone(),
                u_rewriters_chirho: evidence_chirho.rewriters_chirho(),
                u_defer_chirho: &deferred_chirho,
                u_unified_chirho: Some(&unified_chirho),
            },
        );
        let vars_chirho: Vec<TyVarChirho> = unified_chirho.into_inner();
        self.count_unified_chirho(vars_chirho.len());
        UnifiedChirho {
            result_chirho,
            deferred_chirho: deferred_chirho.into_inner(),
            vars_chirho,
        }
    }

    /// `wrapUnifierTcS`: what is put off becomes work, and what the solved variables may
    /// change becomes work again. Gives the solved variables too.
    pub fn wrap_unifier_chirho<T>(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        unify_chirho: impl FnOnce(TcMChirho<'_>, &UnifyEnvChirho<'_>) -> T,
    ) -> UnifiedChirho<T> {
        let mut unified_chirho =
            self.wrap_unifier_x_chirho(evidence_chirho, rel_chirho, unify_chirho);
        let deferred_chirho = unified_chirho.deferred_chirho.clone();
        if !deferred_chirho.is_empty() {
            self.change_work_list_chirho(|list_chirho| {
                list_chirho.push_child_eqs_chirho(evidence_chirho, deferred_chirho)
            });
        }
        self.kick_out_after_unification_chirho(&unified_chirho.vars_chirho);
        unified_chirho
            .vars_chirho
            .sort_by_key(|var_chirho| var_chirho.unique_chirho());
        unified_chirho
    }

    /// `unifyForAllBody`: what is put off is for the caller.
    pub fn unify_for_all_body_chirho<T>(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        unify_chirho: impl FnOnce(TcMChirho<'_>, &UnifyEnvChirho<'_>) -> T,
    ) -> (T, Vec<CtChirho>) {
        let unified_chirho = self.wrap_unifier_x_chirho(evidence_chirho, rel_chirho, unify_chirho);
        self.kick_out_after_unification_chirho(&unified_chirho.vars_chirho);
        (unified_chirho.result_chirho, unified_chirho.deferred_chirho)
    }

    /// `emitFunDepWanteds`: unifies what functional dependencies say. Whether a variable of
    /// the constraint was solved.
    pub fn emit_fun_dep_wanteds_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        equations_chirho: &[FunDepEqnChirho<(CtLocChirho, RewriterSetChirho)>],
    ) -> bool {
        if equations_chirho.is_empty() {
            return false;
        }
        self.unify_fun_deps_chirho(
            evidence_chirho,
            EqRelChirho::NomEqChirho,
            |tc_chirho, env_chirho| {
                for equation_chirho in equations_chirho {
                    let (loc_chirho, rewriters_chirho) = &equation_chirho.fd_loc_chirho;
                    let env_chirho = UnifyEnvChirho {
                        u_loc_chirho: loc_chirho.clone(),
                        u_rewriters_chirho: env_chirho
                            .u_rewriters_chirho
                            .union_chirho(rewriters_chirho),
                        ..*env_chirho
                    };
                    let subst_chirho = inst_flexi_x_chirho(
                        tc_chirho,
                        SubstChirho::default(),
                        &equation_chirho.fd_qtvs_chirho,
                    );
                    for (left_chirho, right_chirho) in equation_chirho.fd_eqs_chirho.iter().rev() {
                        let left_chirho = if equation_chirho.fd_qtvs_chirho.is_empty() {
                            *left_chirho
                        } else {
                            let mut subst_chirho = subst_chirho.clone();
                            subst_chirho
                                .extend_in_scope_chirho(&ty_co_vars_of_type_chirho(*left_chirho));
                            subst_chirho.subst_ty_unchecked_chirho(*left_chirho)
                        };
                        tc_chirho.u_type_chirho(&env_chirho, left_chirho, *right_chirho);
                    }
                }
            },
        )
    }

    /// `unifyFunDeps`.
    pub fn unify_fun_deps_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        unify_chirho: impl FnOnce(TcMChirho<'_>, &UnifyEnvChirho<'_>),
    ) -> bool {
        let vars_chirho = self
            .wrap_unifier_chirho(evidence_chirho, rel_chirho, unify_chirho)
            .vars_chirho;
        if vars_chirho.is_empty() {
            return false;
        }
        let own_chirho = ty_co_vars_of_type_chirho(evidence_chirho.pred_chirho());
        vars_chirho
            .iter()
            .any(|var_chirho| own_chirho.contains_chirho(*var_chirho))
    }

    /// `checkTypeEq`: whether the equality may be inert, with the type families broken that
    /// would make it loop.
    pub fn check_type_eq_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        lhs_chirho: CanEqLhsChirho,
        rhs_chirho: TypeChirho,
    ) -> PuResultChirho {
        let problem_chirho = match rel_chirho {
            EqRelChirho::NomEqChirho => CheckTyEqResultChirho::INSOLUBLE_OCCURS_CHIRHO,
            EqRelChirho::ReprEqChirho => CheckTyEqResultChirho::SOLUBLE_OCCURS_CHIRHO,
        };
        let mut flags_chirho = TyEqFlagsChirho::not_unifying_chirho(lhs_chirho, problem_chirho);
        if evidence_chirho.is_given_chirho() {
            flags_chirho.tef_fam_app_chirho = TyEqFamAppChirho::BreakGivenChirho
                .unless_cyclic_chirho(evidence_chirho, rel_chirho);
        }
        let mut checker_chirho = TyEqCheckerChirho::new_chirho(self.tc_chirho);
        let reduction_chirho = checker_chirho.check_ty_eq_rhs_chirho(&flags_chirho, rhs_chirho)?;
        if evidence_chirho.is_given_chirho() {
            let loc_chirho = evidence_chirho.loc_chirho().with_origin_chirho(
                CtOriginChirho::CycleBreakerOriginChirho(evidence_chirho.origin_chirho().clone()),
            );
            let pairs_chirho = checker_chirho.cycle_breakers_chirho;
            let givens_chirho: Vec<_> = pairs_chirho
                .iter()
                .map(|(breaker_chirho, family_chirho)| {
                    // `given_term` is reflexivity: the breaker is the application in the end.
                    self.new_given_chirho(
                        loc_chirho.clone(),
                        mk_nom_eq_pred_chirho(*family_chirho, mk_ty_var_ty_chirho(*breaker_chirho)),
                        EvTermChirho::coercion_chirho(CoercionChirho::ReflChirho),
                    )
                })
                .collect();
            self.emit_work_nc_chirho(givens_chirho);
            self.change_inerts_chirho(|inerts_chirho| {
                inerts_chirho.add_cycle_breakers_chirho(pairs_chirho)
            });
        } else {
            self.emit_work_chirho(checker_chirho.cts_chirho);
        }
        Ok(reduction_chirho)
    }
}

/// `instFlexiXTcM`: a new variable for each, whose kind may be about those before it.
pub fn inst_flexi_x_chirho(
    tc_chirho: TcMChirho<'_>,
    mut subst_chirho: SubstChirho,
    vars_chirho: &[TyVarChirho],
) -> SubstChirho {
    tc_chirho.new_meta_ty_vars_x_chirho(&mut subst_chirho, vars_chirho);
    subst_chirho
}
