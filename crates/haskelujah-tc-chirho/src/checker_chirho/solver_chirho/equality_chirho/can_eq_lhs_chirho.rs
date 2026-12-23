// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! An equality with a variable or a type family's application on one side: which way round it
//! goes, whether the variable is solved by it, and whether it may be inert.
//! `canEqCanLHS` and what follows it in `compiler/GHC/Tc/Solver/Equality.hs`.
//!
//! Where GHC casts a type because its kind is only equal to the one that is needed, types here
//! stay as they are: they are compared without their casts in GHC as well. The kinds have to
//! be equal under the givens all the same, and the evidence keeps what showed it.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::canonical_chirho::CanonicalEqChirho;
use crate::checker_chirho::constraint_chirho::{
    CheckTyEqResultChirho, CoercionChirho, CtChirho, CtEvidenceChirho, CtIrredReasonChirho,
    CtLocChirho, EqCtChirho, EvTermChirho, ReductionChirho, RewriterSetChirho, SwapFlagChirho,
    rewriter_set_from_cts_chirho,
};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::solver_chirho::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::things_chirho::{CanEqLhsChirho, EqRelChirho, mk_nom_eq_pred_chirho};
use crate::checker_chirho::types_chirho::{
    KindChirho, TyVarChirho, TypeChirho, TypeNodeChirho, eq_type_chirho, mk_ty_var_ty_chirho,
    ty_co_vars_of_types_chirho, type_kind_chirho,
};
use crate::checker_chirho::utils_chirho::{
    SimpleUnifyResultChirho, TyEqCheckerChirho, TyEqFlagsChirho, UnifyCheckCallerChirho,
    UnifyEnvChirho, simple_unify_check_chirho, swap_over_ty_vars_chirho,
};

/// `do_not_prevent_rewriting`: problems that keep a variable from being solved, though the
/// equality may still be used.
const DO_NOT_PREVENT_REWRITING_CHIRHO: CheckTyEqResultChirho =
    CheckTyEqResultChirho::SKOLEM_ESCAPE_CHIRHO.and_chirho(CheckTyEqResultChirho::CONCRETE_CHIRHO);

/// An equality whose left-hand side is known. With `IsSwapped`, the constraint has the sides
/// the other way round.
struct LhsEqChirho {
    evidence_chirho: CtEvidenceChirho,
    rel_chirho: EqRelChirho,
    swapped_chirho: SwapFlagChirho,
}

impl TcSChirho<'_> {
    /// `canEqCanLHS`. Of each side the second type is the one that was written.
    pub(in crate::checker_chirho::solver_chirho) fn can_eq_can_lhs_chirho(
        self,
        evidence_chirho: CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        swapped_chirho: SwapFlagChirho,
        left_chirho: (CanEqLhsChirho, TypeChirho),
        right_chirho: (TypeChirho, TypeChirho),
    ) -> StageChirho<CanonicalEqChirho> {
        let eq_chirho = LhsEqChirho {
            evidence_chirho,
            rel_chirho,
            swapped_chirho,
        };
        let kinds_chirho = (
            left_chirho.0.kind_chirho(),
            type_kind_chirho(right_chirho.0),
        );
        if eq_type_chirho(kinds_chirho.0, kinds_chirho.1) {
            self.eq_same_kind_chirho(eq_chirho, left_chirho, right_chirho)
        } else {
            self.eq_hetero_chirho(eq_chirho, left_chirho, right_chirho, kinds_chirho)
        }
    }

    /// `canEqCanLHSHetero`.
    fn eq_hetero_chirho(
        self,
        eq_chirho: LhsEqChirho,
        left_chirho: (CanEqLhsChirho, TypeChirho),
        right_chirho: (TypeChirho, TypeChirho),
        (kind_chirho, other_kind_chirho): (KindChirho, KindChirho),
    ) -> StageChirho<CanonicalEqChirho> {
        // The givens may say that the kinds are equal.
        if let Some(co_chirho) = self.kinds_by_givens_chirho(
            eq_chirho.evidence_chirho.loc_chirho(),
            kind_chirho,
            other_kind_chirho,
        )? {
            let eq_chirho = self.oriented_chirho(
                &eq_chirho,
                left_chirho.1,
                ReductionChirho::new_chirho(co_chirho, right_chirho.1),
            );
            return self.eq_same_kind_chirho(eq_chirho, left_chirho, right_chirho);
        }
        let (first_kind_chirho, second_kind_chirho) = eq_chirho
            .swapped_chirho
            .un_swap_chirho(kind_chirho, other_kind_chirho);
        let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = &eq_chirho.evidence_chirho else {
            // The kinds' equality is taken in first, so that whatever is rewritten with this
            // one later finds the kinds equal.
            let loc_chirho = eq_chirho
                .evidence_chirho
                .loc_chirho()
                .kind_eq_chirho(left_chirho.0.type_chirho(), right_chirho.0);
            let kinds_chirho = self.new_given_chirho(
                loc_chirho,
                mk_nom_eq_pred_chirho(first_kind_chirho, second_kind_chirho),
                EvTermChirho::coercion_chirho(eq_chirho.evidence_chirho.coercion_chirho()),
            );
            let co_chirho = kinds_chirho.coercion_chirho();
            self.solve_one_chirho(CtChirho::CNonCanonicalChirho(kinds_chirho))?;
            if self
                .kinds_by_givens_chirho(
                    eq_chirho.evidence_chirho.loc_chirho(),
                    kind_chirho,
                    other_kind_chirho,
                )?
                .is_some()
            {
                return StopChirho::again_chirho(CtChirho::CNonCanonicalChirho(
                    eq_chirho.evidence_chirho,
                ));
            }
            // They contradict each other; the equality of the kinds says so.
            let eq_chirho = self.oriented_chirho(
                &eq_chirho,
                left_chirho.1,
                ReductionChirho::new_chirho(co_chirho, right_chirho.1),
            );
            return self.eq_same_kind_chirho(eq_chirho, left_chirho, right_chirho);
        };
        let unified_chirho = self.wrap_unifier_chirho(
            &eq_chirho.evidence_chirho,
            EqRelChirho::NomEqChirho,
            |tc_chirho, env_chirho| {
                let env_chirho = UnifyEnvChirho {
                    u_loc_chirho: env_chirho
                        .u_loc_chirho
                        .kind_eq_chirho(left_chirho.0.type_chirho(), right_chirho.0),
                    ..env_chirho.clone()
                };
                tc_chirho.u_type_chirho(&env_chirho, first_kind_chirho, second_kind_chirho)
            },
        );
        if !unified_chirho.vars_chirho.is_empty() {
            return StopChirho::again_chirho(CtChirho::CNonCanonicalChirho(
                eq_chirho.evidence_chirho,
            ));
        }
        if unified_chirho.deferred_chirho.is_empty() {
            return self.eq_same_kind_chirho(eq_chirho, left_chirho, right_chirho);
        }
        // It waits for the equality of the kinds, which `fill_coercion_hole` notices.
        let (first_chirho, second_chirho) = eq_chirho
            .swapped_chirho
            .un_swap_chirho(left_chirho.1, right_chirho.1);
        let (evidence_chirho, co_chirho) = self.new_wanted_eq_chirho(
            &wanted_chirho.ctev_loc_chirho.bump_depth_chirho(),
            &wanted_chirho
                .ctev_rewriters_chirho
                .union_chirho(&rewriter_set_from_cts_chirho(
                    &unified_chirho.deferred_chirho,
                )),
            eq_chirho.rel_chirho,
            first_chirho,
            second_chirho,
        );
        self.check_reduction_depth_chirho(
            evidence_chirho.loc_chirho(),
            evidence_chirho.pred_chirho(),
        )?;
        self.set_wanted_eq_chirho(
            wanted_chirho.ctev_dest_chirho,
            unified_chirho.result_chirho.and_chirho(&co_chirho),
        );
        self.finish_with_irred_chirho(
            CtIrredReasonChirho::HeteroKindsReasonChirho,
            evidence_chirho,
        )
    }

    /// The evidence that two kinds are equal, if the givens alone say so.
    fn kinds_by_givens_chirho(
        self,
        loc_chirho: &CtLocChirho,
        left_chirho: KindChirho,
        right_chirho: KindChirho,
    ) -> TcResultChirho<Option<CoercionChirho>> {
        let left_chirho = self.rewrite_with_givens_chirho(loc_chirho, left_chirho)?;
        let right_chirho = self.rewrite_with_givens_chirho(loc_chirho, right_chirho)?;
        Ok(
            eq_type_chirho(left_chirho.rd_type_chirho, right_chirho.rd_type_chirho).then(|| {
                left_chirho
                    .rd_co_chirho
                    .and_chirho(&right_chirho.rd_co_chirho)
            }),
        )
    }

    /// The equality with its sides in this order, the right one after a reduction.
    fn oriented_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        left_chirho: TypeChirho,
        right_chirho: ReductionChirho,
    ) -> LhsEqChirho {
        LhsEqChirho {
            evidence_chirho: self.rewrite_eq_evidence_chirho(
                &RewriterSetChirho::default(),
                &eq_chirho.evidence_chirho,
                eq_chirho.swapped_chirho,
                ReductionChirho::refl_chirho(left_chirho),
                right_chirho,
            ),
            rel_chirho: eq_chirho.rel_chirho,
            swapped_chirho: SwapFlagChirho::NotSwappedChirho,
        }
    }

    /// `canEqCanLHSHomo`.
    fn eq_same_kind_chirho(
        self,
        eq_chirho: LhsEqChirho,
        (lhs_chirho, written_chirho): (CanEqLhsChirho, TypeChirho),
        (rhs_chirho, rhs_written_chirho): (TypeChirho, TypeChirho),
    ) -> StageChirho<CanonicalEqChirho> {
        match CanEqLhsChirho::new_chirho(rhs_chirho) {
            Some(other_chirho) => self.eq_two_lhs_chirho(
                eq_chirho,
                (lhs_chirho, written_chirho),
                (other_chirho, rhs_written_chirho),
            ),
            None => self.eq_finish_chirho(eq_chirho, lhs_chirho, rhs_written_chirho),
        }
    }

    /// `canEqCanLHS2`: which of the two goes to the left.
    fn eq_two_lhs_chirho(
        self,
        eq_chirho: LhsEqChirho,
        (lhs_chirho, written_chirho): (CanEqLhsChirho, TypeChirho),
        (other_chirho, other_written_chirho): (CanEqLhsChirho, TypeChirho),
    ) -> StageChirho<CanonicalEqChirho> {
        if lhs_chirho.eq_chirho(other_chirho) {
            return self.eq_reflexive_chirho(&eq_chirho.evidence_chirho);
        }
        // Note [Orienting TyVarLHS/TyFamLHS].
        let var_first_chirho = eq_chirho.evidence_chirho.is_wanted_chirho()
            && eq_chirho.rel_chirho == EqRelChirho::NomEqChirho;
        let swap_chirho = match (lhs_chirho, other_chirho) {
            (
                CanEqLhsChirho::TyVarLhsChirho(var_chirho),
                CanEqLhsChirho::TyVarLhsChirho(other_var_chirho),
            ) => swap_over_ty_vars_chirho(
                eq_chirho.evidence_chirho.is_given_chirho(),
                var_chirho,
                other_var_chirho,
            ),
            (CanEqLhsChirho::TyVarLhsChirho(_), CanEqLhsChirho::TyFamLhsChirho(..)) => {
                !var_first_chirho
            }
            (CanEqLhsChirho::TyFamLhsChirho(..), CanEqLhsChirho::TyVarLhsChirho(_)) => {
                var_first_chirho
            }
            (
                CanEqLhsChirho::TyFamLhsChirho(_, args_chirho),
                CanEqLhsChirho::TyFamLhsChirho(_, other_args_chirho),
            ) => {
                // Note [Orienting TyFamLHS/TyFamLHS].
                let level_chirho = self.level_chirho();
                let touchable_chirho = |args_chirho: &[TypeChirho]| {
                    ty_co_vars_of_types_chirho(args_chirho)
                        .iter_chirho()
                        .any(|var_chirho| var_chirho.is_touchable_at_chirho(level_chirho))
                };
                let (own_chirho, others_chirho) = (
                    touchable_chirho(args_chirho),
                    touchable_chirho(other_args_chirho),
                );
                (others_chirho && !own_chirho)
                    || (own_chirho == others_chirho
                        && types_size_chirho(other_args_chirho) > types_size_chirho(args_chirho))
            }
        };
        if swap_chirho {
            let mut eq_chirho = self.oriented_chirho(
                &eq_chirho,
                lhs_chirho.type_chirho(),
                ReductionChirho::refl_chirho(other_chirho.type_chirho()),
            );
            eq_chirho.swapped_chirho = SwapFlagChirho::IsSwappedChirho;
            self.eq_finish_chirho(eq_chirho, other_chirho, written_chirho)
        } else {
            self.eq_finish_chirho(eq_chirho, lhs_chirho, other_written_chirho)
        }
    }

    /// `canEqCanLHSFinish`, and `canEqCanLHSFinish_try_unification`.
    fn eq_finish_chirho(
        self,
        eq_chirho: LhsEqChirho,
        lhs_chirho: CanEqLhsChirho,
        rhs_chirho: TypeChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let CanEqLhsChirho::TyVarLhsChirho(var_chirho) = lhs_chirho else {
            return self.eq_finish_inert_chirho(&eq_chirho, lhs_chirho, rhs_chirho);
        };
        let may_unify_chirho = eq_chirho.rel_chirho == EqRelChirho::NomEqChirho
            && eq_chirho.evidence_chirho.is_wanted_chirho()
            && eq_chirho
                .evidence_chirho
                .rewriters_chirho()
                .is_empty_chirho();
        if !may_unify_chirho {
            return self.eq_finish_inert_chirho(&eq_chirho, lhs_chirho, rhs_chirho);
        }
        let given_eq_level_chirho = self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho.inert_cans_chirho.inert_given_eq_lvl_chirho
        });
        match simple_unify_check_chirho(
            UnifyCheckCallerChirho::UcSolverChirho,
            given_eq_level_chirho,
            var_chirho,
            rhs_chirho,
        ) {
            SimpleUnifyResultChirho::SucCanUnifyChirho => self.eq_unify_chirho(
                &eq_chirho,
                var_chirho,
                ReductionChirho::refl_chirho(rhs_chirho),
            ),
            SimpleUnifyResultChirho::SucCannotUnifyChirho => {
                match CanEqLhsChirho::new_family_chirho(rhs_chirho) {
                    Some(family_chirho) => {
                        Ok(self.eq_swap_and_finish_chirho(&eq_chirho, var_chirho, family_chirho))
                    }
                    None => self.eq_finish_inert_chirho(&eq_chirho, lhs_chirho, rhs_chirho),
                }
            }
            SimpleUnifyResultChirho::SucNotSureChirho => {
                let mut checker_chirho = TyEqCheckerChirho::new_chirho(self.tc_chirho);
                let flags_chirho = TyEqFlagsChirho::unifying_lhs_meta_ty_var_chirho(
                    &eq_chirho.evidence_chirho,
                    var_chirho,
                );
                match checker_chirho.check_ty_eq_rhs_chirho(&flags_chirho, rhs_chirho) {
                    Ok(reduction_chirho) => {
                        self.emit_work_chirho(checker_chirho.cts_chirho);
                        self.eq_unify_chirho(&eq_chirho, var_chirho, reduction_chirho)
                    }
                    Err(problem_chirho) => match CanEqLhsChirho::new_family_chirho(rhs_chirho) {
                        Some(family_chirho) => Ok(self.eq_swap_and_finish_chirho(
                            &eq_chirho,
                            var_chirho,
                            family_chirho,
                        )),
                        None if problem_chirho.has_only_chirho(DO_NOT_PREVENT_REWRITING_CHIRHO) => {
                            Ok(self.eq_inert_chirho(
                                &eq_chirho,
                                lhs_chirho,
                                ReductionChirho::refl_chirho(rhs_chirho),
                            ))
                        }
                        None => {
                            self.eq_irred_chirho(&eq_chirho, lhs_chirho, rhs_chirho, problem_chirho)
                        }
                    },
                }
            }
        }
    }

    /// `unify` in `canEqCanLHSFinish_try_unification`.
    fn eq_unify_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        var_chirho: TyVarChirho,
        rhs_chirho: ReductionChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let ty_chirho = rhs_chirho.rd_type_chirho;
        let evidence_chirho = if rhs_chirho.rd_co_chirho.is_refl_chirho() {
            eq_chirho.evidence_chirho.clone()
        } else {
            self.oriented_chirho(eq_chirho, mk_ty_var_ty_chirho(var_chirho), rhs_chirho)
                .evidence_chirho
        };
        self.unify_ty_var_chirho(var_chirho, ty_chirho);
        self.set_ev_bind_if_wanted_chirho(
            &evidence_chirho,
            true,
            EvTermChirho::coercion_chirho(CoercionChirho::ReflChirho),
        );
        self.kick_out_after_unification_chirho(&[var_chirho]);
        Err(StopChirho::SolvedChirho)
    }

    /// `canEqCanLHSFinish_no_unification`.
    fn eq_finish_inert_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        lhs_chirho: CanEqLhsChirho,
        rhs_chirho: TypeChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        match self.check_type_eq_chirho(
            &eq_chirho.evidence_chirho,
            eq_chirho.rel_chirho,
            lhs_chirho,
            rhs_chirho,
        ) {
            Ok(reduction_chirho) => {
                Ok(self.eq_inert_chirho(eq_chirho, lhs_chirho, reduction_chirho))
            }
            Err(problem_chirho)
                if problem_chirho.has_only_chirho(DO_NOT_PREVENT_REWRITING_CHIRHO) =>
            {
                Ok(self.eq_inert_chirho(
                    eq_chirho,
                    lhs_chirho,
                    ReductionChirho::refl_chirho(rhs_chirho),
                ))
            }
            Err(problem_chirho) => {
                self.eq_irred_chirho(eq_chirho, lhs_chirho, rhs_chirho, problem_chirho)
            }
        }
    }

    fn eq_inert_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        eq_lhs_chirho: CanEqLhsChirho,
        rhs_chirho: ReductionChirho,
    ) -> CanonicalEqChirho {
        let eq_rhs_chirho = rhs_chirho.rd_type_chirho;
        CanonicalEqChirho::Eq(EqCtChirho {
            eq_ev_chirho: self
                .oriented_chirho(eq_chirho, eq_lhs_chirho.type_chirho(), rhs_chirho)
                .evidence_chirho,
            eq_lhs_chirho,
            eq_rhs_chirho,
            eq_eq_rel_chirho: eq_chirho.rel_chirho,
        })
    }

    /// `swapAndFinish`: the family's application goes to the left, the variable stays.
    fn eq_swap_and_finish_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        var_chirho: TyVarChirho,
        family_chirho: CanEqLhsChirho,
    ) -> CanonicalEqChirho {
        let swapped_chirho = LhsEqChirho {
            evidence_chirho: eq_chirho.evidence_chirho.clone(),
            rel_chirho: eq_chirho.rel_chirho,
            swapped_chirho: eq_chirho.swapped_chirho.flip_chirho(),
        };
        self.eq_inert_chirho(
            &swapped_chirho,
            family_chirho,
            ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(var_chirho)),
        )
    }

    /// `tryIrredInstead`.
    fn eq_irred_chirho(
        self,
        eq_chirho: &LhsEqChirho,
        lhs_chirho: CanEqLhsChirho,
        rhs_chirho: TypeChirho,
        problem_chirho: CheckTyEqResultChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let evidence_chirho = self
            .oriented_chirho(
                eq_chirho,
                lhs_chirho.type_chirho(),
                ReductionChirho::refl_chirho(rhs_chirho),
            )
            .evidence_chirho;
        self.finish_with_irred_chirho(
            CtIrredReasonChirho::NonCanonicalReasonChirho(problem_chirho),
            evidence_chirho,
        )
    }
}

/// `typesSize`.
fn types_size_chirho(types_chirho: &[TypeChirho]) -> usize {
    types_chirho
        .iter()
        .map(|ty_chirho| type_size_chirho(*ty_chirho))
        .sum()
}

/// `typeSize`.
fn type_size_chirho(ty_chirho: TypeChirho) -> usize {
    match ty_chirho.node_chirho() {
        TypeNodeChirho::LitTyChirho(_) | TypeNodeChirho::TyVarTyChirho(_) => 1,
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            type_size_chirho(function_chirho) + type_size_chirho(argument_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => type_size_chirho(ft_arg_chirho) + type_size_chirho(ft_res_chirho),
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            type_size_chirho(binder_chirho.var_chirho.kind_chirho()) + type_size_chirho(body_chirho)
        }
        TypeNodeChirho::TyConAppChirho(_, args_chirho) => 1 + types_size_chirho(args_chirho),
    }
}
