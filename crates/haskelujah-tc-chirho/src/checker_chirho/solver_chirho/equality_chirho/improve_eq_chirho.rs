// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What inert constraints and the equations of type families do for a canonical equality:
//! discharge it, or say that arguments are equal. The end of
//! `compiler/GHC/Tc/Solver/Equality.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtFlavourRoleChirho, CtLocChirho, CtOriginChirho, EqCtChirho,
    EvExprChirho, EvTermChirho, InteractingCtChirho, IrredCtChirho, ReductionChirho,
    RewriterSetChirho, SwapFlagChirho, eq_can_rewrite_fr_chirho,
};
use crate::checker_chirho::environment_chirho::{
    TypeEqnChirho, apartness_check_chirho, family_instances_chirho,
    tc_unify_ty_for_injectivity_chirho, try_interact_inert_fam_chirho, try_interact_top_fam_chirho,
};
use crate::checker_chirho::instance_chirho::{ClsInstResultChirho, FunDepEqnChirho, OneInstChirho};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::solver_chirho::evidence_chirho::inst_flexi_x_chirho;
use crate::checker_chirho::solver_chirho::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, ClassChirho, CoAxBranchChirho, CoAxiomChirho, EqRelChirho, InjectivityChirho,
    PredChirho, TyConChirho, box_eq_pred_chirho, classify_pred_type_chirho, mk_class_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    TyVarChirho, TyVarSetChirho, TypeChirho, eq_type_chirho, tc_split_ty_con_app_maybe_chirho,
    ty_co_vars_of_type_chirho,
};
use crate::checker_chirho::utils_chirho::UnifyEnvChirho;

impl TcSChirho<'_> {
    /// `tryInertEqs`.
    pub(in crate::checker_chirho::solver_chirho) fn try_inert_eqs_chirho(
        self,
        eq_chirho: &EqCtChirho,
    ) -> StageChirho<()> {
        let Some(known_chirho) = self.discharged_by_chirho(eq_chirho) else {
            return Ok(());
        };
        self.set_ev_bind_if_wanted_chirho(
            &eq_chirho.eq_ev_chirho,
            true,
            EvTermChirho::coercion_chirho(known_chirho.coercion_chirho()),
        );
        Err(StopChirho::SolvedChirho)
    }

    /// `inertsEqsCanDischarge`: an inert equality between the same types, either way round,
    /// that is no worse than this one.
    fn discharged_by_chirho(self, eq_chirho: &EqCtChirho) -> Option<CtEvidenceChirho> {
        let evidence_chirho = &eq_chirho.eq_ev_chirho;
        let role_chirho: CtFlavourRoleChirho =
            (evidence_chirho.flavour_chirho(), eq_chirho.eq_eq_rel_chirho);
        let not_rewritten_chirho = evidence_chirho.rewriters_chirho().is_empty_chirho();
        // Note [Combining equalities].
        let beats_chirho = |other_chirho: &EqCtChirho| {
            let other_role_chirho = other_chirho.flavour_role_chirho();
            let more_visible_chirho = evidence_chirho.origin_chirho().is_visible_chirho()
                && !other_chirho
                    .eq_ev_chirho
                    .origin_chirho()
                    .is_visible_chirho();
            let prefer_wanted_chirho = more_visible_chirho
                || (not_rewritten_chirho
                    && !other_chirho
                        .eq_ev_chirho
                        .rewriters_chirho()
                        .is_empty_chirho());
            eq_can_rewrite_fr_chirho(other_role_chirho, role_chirho)
                && !(prefer_wanted_chirho
                    && eq_can_rewrite_fr_chirho(role_chirho, other_role_chirho))
        };
        self.with_inerts_chirho(|inerts_chirho| {
            let find_chirho = |lhs_chirho: CanEqLhsChirho, rhs_chirho: TypeChirho| {
                inerts_chirho
                    .inert_cans_chirho
                    .find_eq_chirho(lhs_chirho)
                    .iter()
                    .find(|other_chirho| {
                        eq_type_chirho(other_chirho.eq_rhs_chirho, rhs_chirho)
                            && beats_chirho(other_chirho)
                    })
                    .map(|other_chirho| other_chirho.eq_ev_chirho.clone())
            };
            find_chirho(eq_chirho.eq_lhs_chirho, eq_chirho.eq_rhs_chirho).or_else(|| {
                find_chirho(
                    CanEqLhsChirho::new_chirho(eq_chirho.eq_rhs_chirho)?,
                    eq_chirho.eq_lhs_chirho.type_chirho(),
                )
            })
        })
    }

    /// `tryQCsIrredEqCt`.
    pub(in crate::checker_chirho::solver_chirho) fn try_qcs_irred_eq_chirho(
        self,
        irred_chirho: &IrredCtChirho,
    ) -> StageChirho<()> {
        match classify_pred_type_chirho(irred_chirho.ir_ev_chirho.pred_chirho()) {
            PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) => self
                .look_up_eq_in_qcis_chirho(
                    &irred_chirho.ir_ev_chirho,
                    rel_chirho,
                    left_chirho,
                    right_chirho,
                ),
            _ => unreachable!("{irred_chirho:?} is no equality"),
        }
    }

    /// `tryQCsEqCt`.
    pub(in crate::checker_chirho::solver_chirho) fn try_qcs_eq_chirho(
        self,
        eq_chirho: &EqCtChirho,
    ) -> StageChirho<()> {
        self.look_up_eq_in_qcis_chirho(
            &eq_chirho.eq_ev_chirho,
            eq_chirho.eq_eq_rel_chirho,
            eq_chirho.eq_lhs_chirho.type_chirho(),
            eq_chirho.eq_rhs_chirho,
        )
    }

    /// `lookup_eq_in_qcis`: a quantified given may have an equality as its body, in the class
    /// `~`, `~~` or `Coercible`.
    fn look_up_eq_in_qcis_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StageChirho<()> {
        if evidence_chirho.is_given_chirho()
            || self.ev_binds_chirho().is_co_chirho()
            || self.with_inerts_chirho(|inerts_chirho| {
                inerts_chirho.inert_cans_chirho.inert_qcis_chirho.is_empty()
            })
        {
            return Ok(());
        }
        for (swapped_chirho, first_chirho, second_chirho) in [
            (SwapFlagChirho::NotSwappedChirho, left_chirho, right_chirho),
            (SwapFlagChirho::IsSwappedChirho, right_chirho, left_chirho),
        ] {
            let Some((class_chirho, args_chirho)) =
                box_eq_pred_chirho(rel_chirho, first_chirho, second_chirho)
            else {
                return Ok(());
            };
            let found_chirho = self.match_local_inst_chirho(
                mk_class_pred_chirho(class_chirho, &args_chirho),
                evidence_chirho.loc_chirho(),
            );
            let ClsInstResultChirho::OneInstChirho(instance_chirho) = found_chirho else {
                continue;
            };
            let evidence_chirho = if swapped_chirho.is_swapped_chirho() {
                &self.rewrite_eq_evidence_chirho(
                    &RewriterSetChirho::default(),
                    evidence_chirho,
                    swapped_chirho,
                    ReductionChirho::refl_chirho(first_chirho),
                    ReductionChirho::refl_chirho(second_chirho),
                )
            } else {
                evidence_chirho
            };
            self.choose_instance_chirho(
                evidence_chirho,
                unboxed_chirho(class_chirho, args_chirho, instance_chirho),
            )?;
            return Err(StopChirho::SolvedChirho);
        }
        Ok(())
    }

    /// `tryFunDeps`: the arguments of an injective or a built-in family.
    pub(in crate::checker_chirho::solver_chirho) fn try_fun_deps_chirho(
        self,
        eq_chirho: &EqCtChirho,
    ) -> StageChirho<()> {
        let CanEqLhsChirho::TyFamLhsChirho(family_chirho, args_chirho) = eq_chirho.eq_lhs_chirho
        else {
            return Ok(());
        };
        if eq_chirho.eq_eq_rel_chirho != EqRelChirho::NomEqChirho {
            return Ok(());
        }
        let local_chirho =
            self.improve_local_fun_eqs_chirho(family_chirho, args_chirho, eq_chirho)?;
        let top_chirho = self.improve_top_fun_eqs_chirho(family_chirho, args_chirho, eq_chirho)?;
        if local_chirho || top_chirho {
            return StopChirho::again_chirho(CtChirho::CNonCanonicalChirho(
                eq_chirho.eq_ev_chirho.clone(),
            ));
        }
        Ok(())
    }

    /// `improveTopFunEqs`: with the equations of the family.
    fn improve_top_fun_eqs_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
        eq_chirho: &EqCtChirho,
    ) -> TcResultChirho<bool> {
        let evidence_chirho = &eq_chirho.eq_ev_chirho;
        if evidence_chirho.is_given_chirho() {
            // `improveGivenTopFunEqs`: Note [Improvement from built-in type families].
            if family_chirho.is_built_in_syn_fam_ty_con_chirho() {
                self.emit_family_givens_chirho(
                    evidence_chirho.loc_chirho(),
                    try_interact_top_fam_chirho(
                        family_chirho,
                        args_chirho,
                        eq_chirho.eq_rhs_chirho,
                    ),
                    evidence_chirho,
                );
            }
            return Ok(false);
        }
        // `improve_wanted_top_fun_eqs`.
        let equations_chirho = if family_chirho.is_built_in_syn_fam_ty_con_chirho() {
            try_interact_top_fam_chirho(family_chirho, args_chirho, eq_chirho.eq_rhs_chirho)
        } else if let InjectivityChirho::InjectiveChirho(injective_chirho) =
            family_chirho.ty_con_injectivity_info_chirho()
        {
            let mut equations_chirho = Vec::new();
            // `improve_injective_wanted_famfam`.
            if let Some((other_chirho, other_args_chirho)) =
                tc_split_ty_con_app_maybe_chirho(eq_chirho.eq_rhs_chirho)
                && other_chirho == family_chirho
            {
                equations_chirho.extend(injectivity_equations_chirho(
                    &injective_chirho,
                    args_chirho,
                    other_args_chirho,
                ));
            }
            equations_chirho.extend(self.improve_injective_top_chirho(
                &injective_chirho,
                family_chirho,
                args_chirho,
                eq_chirho.eq_rhs_chirho,
            ));
            equations_chirho
        } else {
            Vec::new()
        };
        if equations_chirho.is_empty() {
            return Ok(false);
        }
        Ok(self.unify_fun_deps_chirho(
            evidence_chirho,
            EqRelChirho::NomEqChirho,
            |tc_chirho, env_chirho| {
                let env_chirho = UnifyEnvChirho {
                    u_loc_chirho: env_chirho.u_loc_chirho.bump_depth_chirho(),
                    ..env_chirho.clone()
                };
                for (left_chirho, right_chirho) in equations_chirho.iter().rev() {
                    tc_chirho.u_type_chirho(&env_chirho, *left_chirho, *right_chirho);
                }
            },
        ))
    }

    /// `improve_injective_wanted_top`: with every equation whose result may be this one.
    fn improve_injective_top_chirho(
        self,
        injective_chirho: &[bool],
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
        rhs_chirho: TypeChirho,
    ) -> Vec<TypeEqnChirho> {
        let axioms_chirho: Vec<CoAxiomChirho> = if family_chirho.is_open_type_family_ty_con_chirho()
        {
            family_instances_chirho(
                &self.tc_chirho.gbl_chirho.tcg_fam_inst_env_chirho,
                family_chirho,
            )
            .into_iter()
            .map(|instance_chirho| instance_chirho.axiom_chirho())
            .collect()
        } else {
            family_chirho
                .closed_syn_family_axiom_maybe_chirho()
                .into_iter()
                .collect()
        };
        let one_chirho = |axiom_chirho: CoAxiomChirho,
                          branch_chirho: &CoAxBranchChirho|
         -> Option<Vec<TypeEqnChirho>> {
            let mut in_scope_chirho: TyVarSetChirho = ty_co_vars_of_type_chirho(rhs_chirho);
            in_scope_chirho.union_chirho(&TyVarSetChirho::from(
                branch_chirho.cab_tvs_chirho.as_slice(),
            ));
            let subst_chirho = tc_unify_ty_for_injectivity_chirho(
                false,
                in_scope_chirho.into(),
                branch_chirho.cab_rhs_chirho,
                rhs_chirho,
            )?;
            let rest_chirho: Vec<TyVarChirho> = branch_chirho
                .cab_tvs_chirho
                .iter()
                .copied()
                .filter(|var_chirho| !subst_chirho.contains_chirho(*var_chirho))
                .collect();
            let subst_chirho = inst_flexi_x_chirho(self.tc_chirho, subst_chirho, &rest_chirho);
            let lhs_chirho = subst_chirho.subst_tys_chirho(&branch_chirho.cab_lhs_chirho);
            apartness_check_chirho(axiom_chirho, branch_chirho, &lhs_chirho)
                .then(|| injectivity_equations_chirho(injective_chirho, &lhs_chirho, args_chirho))
        };
        axioms_chirho
            .into_iter()
            .flat_map(|axiom_chirho| {
                axiom_chirho
                    .branches_chirho()
                    .iter()
                    .map(move |branch_chirho| (axiom_chirho, branch_chirho))
            })
            .filter_map(|(axiom_chirho, branch_chirho)| one_chirho(axiom_chirho, branch_chirho))
            .flatten()
            .collect()
    }

    /// `improveLocalFunEqs`: with the inert equalities of the same family.
    fn improve_local_fun_eqs_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
        eq_chirho: &EqCtChirho,
    ) -> TcResultChirho<bool> {
        let built_in_chirho = family_chirho.is_built_in_syn_fam_ty_con_chirho();
        let injectivity_chirho = match family_chirho.ty_con_injectivity_info_chirho() {
            InjectivityChirho::InjectiveChirho(injective_chirho) => Some(injective_chirho),
            InjectivityChirho::NotInjectiveChirho => None,
        };
        if !built_in_chirho && injectivity_chirho.is_none() {
            return Ok(false);
        }
        let evidence_chirho = &eq_chirho.eq_ev_chirho;
        let others_chirho: Vec<(CtEvidenceChirho, &'static [TypeChirho])> = self
            .with_inerts_chirho(|inerts_chirho| {
                inerts_chirho
                    .inert_cans_chirho
                    .inert_funeqs_chirho
                    .of_con_chirho(family_chirho)
                    .flatten()
                    .filter(|other_chirho| {
                        other_chirho.eq_eq_rel_chirho == EqRelChirho::NomEqChirho
                            && eq_type_chirho(other_chirho.eq_rhs_chirho, eq_chirho.eq_rhs_chirho)
                    })
                    .filter_map(|other_chirho| match other_chirho.eq_lhs_chirho {
                        CanEqLhsChirho::TyFamLhsChirho(_, args_chirho) => {
                            Some((other_chirho.eq_ev_chirho.clone(), args_chirho))
                        }
                        CanEqLhsChirho::TyVarLhsChirho(_) => None,
                    })
                    .collect()
            });
        if evidence_chirho.is_given_chirho() {
            // `improveGivenLocalFunEqs`.
            for (other_chirho, other_args_chirho) in others_chirho {
                if built_in_chirho && other_chirho.is_given_chirho() {
                    let co_chirho = evidence_chirho
                        .coercion_chirho()
                        .and_chirho(&other_chirho.coercion_chirho());
                    let equations_chirho = try_interact_inert_fam_chirho(
                        family_chirho,
                        args_chirho,
                        other_args_chirho,
                    );
                    self.emit_new_givens_chirho(
                        other_chirho.loc_chirho(),
                        equations_chirho
                            .into_iter()
                            .map(|(left_chirho, right_chirho)| {
                                (
                                    EqRelChirho::NomEqChirho,
                                    left_chirho,
                                    right_chirho,
                                    co_chirho.clone(),
                                )
                            })
                            .collect(),
                    );
                }
            }
            return Ok(false);
        }
        // `improveWantedLocalFunEqs`.
        let equations_chirho: Vec<FunDepEqnChirho<(CtLocChirho, RewriterSetChirho)>> =
            others_chirho
                .iter()
                .filter_map(|(other_chirho, other_args_chirho)| {
                    let fd_eqs_chirho = match &injectivity_chirho {
                        Some(injective_chirho) if !built_in_chirho => injectivity_equations_chirho(
                            injective_chirho,
                            args_chirho,
                            other_args_chirho,
                        ),
                        _ => try_interact_inert_fam_chirho(
                            family_chirho,
                            args_chirho,
                            other_args_chirho,
                        ),
                    };
                    if fd_eqs_chirho.is_empty() {
                        return None;
                    }
                    let origin_chirho = CtOriginChirho::InjTFOrigin1Chirho(Box::new([
                        interacting_chirho(evidence_chirho),
                        interacting_chirho(other_chirho),
                    ]));
                    let mut loc_chirho = evidence_chirho
                        .loc_chirho()
                        .with_origin_chirho(origin_chirho);
                    loc_chirho.ctl_depth_chirho = loc_chirho
                        .ctl_depth_chirho
                        .max(other_chirho.loc_chirho().ctl_depth_chirho);
                    Some(FunDepEqnChirho {
                        fd_qtvs_chirho: Vec::new(),
                        fd_eqs_chirho,
                        fd_loc_chirho: (loc_chirho, other_chirho.rewriters_chirho()),
                    })
                })
                .collect();
        Ok(self.emit_fun_dep_wanteds_chirho(evidence_chirho, &equations_chirho))
    }

    /// Givens that follow from one of a built-in family.
    fn emit_family_givens_chirho(
        self,
        loc_chirho: &CtLocChirho,
        equations_chirho: Vec<TypeEqnChirho>,
        from_chirho: &CtEvidenceChirho,
    ) {
        let co_chirho = from_chirho.coercion_chirho();
        self.emit_new_givens_chirho(
            loc_chirho,
            equations_chirho
                .into_iter()
                .map(|(left_chirho, right_chirho)| {
                    (
                        EqRelChirho::NomEqChirho,
                        left_chirho,
                        right_chirho,
                        co_chirho.clone(),
                    )
                })
                .collect(),
        );
    }
}

/// `mk_eq_ev`: the equality inside the dictionary that the instance gives.
fn unboxed_chirho(
    class_chirho: ClassChirho,
    args_chirho: Vec<TypeChirho>,
    instance_chirho: OneInstChirho,
) -> OneInstChirho {
    let make_chirho = instance_chirho.cir_mk_ev_chirho;
    OneInstChirho {
        cir_mk_ev_chirho: Box::new(move |parts_chirho| {
            let [selector_chirho] = class_chirho.class_sc_sel_ids_chirho() else {
                unreachable!("{class_chirho:?} has one superclass");
            };
            match make_chirho(parts_chirho) {
                EvTermChirho::EvExprChirho(dict_chirho) => {
                    EvExprChirho::id_app_chirho(*selector_chirho, &args_chirho, [dict_chirho])
                        .into()
                }
                other_chirho => unreachable!("{other_chirho:?} is no quantified given"),
            }
        }),
        ..instance_chirho
    }
}

/// `mkInjectivityEqns`.
fn injectivity_equations_chirho(
    injective_chirho: &[bool],
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> Vec<TypeEqnChirho> {
    injective_chirho
        .iter()
        .zip(left_chirho.iter().zip(right_chirho))
        .filter(|(injective_chirho, _)| **injective_chirho)
        .map(|(_, (left_chirho, right_chirho))| (*left_chirho, *right_chirho))
        .collect()
}

fn interacting_chirho(evidence_chirho: &CtEvidenceChirho) -> InteractingCtChirho {
    InteractingCtChirho {
        pred_chirho: evidence_chirho.pred_chirho(),
        origin_chirho: Rc::clone(evidence_chirho.origin_chirho()),
        span_chirho: evidence_chirho.loc_chirho().span_chirho(),
    }
}
