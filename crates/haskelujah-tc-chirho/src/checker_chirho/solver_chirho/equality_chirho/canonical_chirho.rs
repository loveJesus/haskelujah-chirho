// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Makes an equality canonical: a variable or a type family's application on the left, or
//! nothing more to be done. `compiler/GHC/Tc/Solver/Equality.hs`, up to the left-hand side.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::convert::Infallible;

use haskelujah_syntax_chirho::hs_chirho::RoleChirho;

use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtChirho, CtEvidenceChirho, CtIrredReasonChirho, EqCtChirho, EvBindsVarChirho,
    EvTermChirho, ImplicationChirho, IrredCtChirho, ReductionChirho, RewriterSetChirho,
    SwapFlagChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::solver_chirho::inert_chirho::KickOutSpecChirho;
use crate::checker_chirho::solver_chirho::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, EqRelChirho, TyConChirho, mk_nom_eq_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, FunTyFlagChirho, SkolemInfoAnonChirho, SkolemInfoChirho, SubstChirho,
    TypeChirho, TypeNodeChirho, binder_vars_chirho, core_view_chirho, eq_type_chirho,
    is_for_all_ty_chirho, mk_app_ty_chirho, mk_fun_ty_chirho, mk_ty_con_app_chirho,
    mk_ty_var_ty_chirho, split_for_all_ty_maybe_chirho, split_pi_ty_maybe_chirho,
    split_ty_con_app_no_view_maybe_chirho, tc_split_app_ty_maybe_chirho,
    tc_split_ty_con_app_maybe_chirho, ty_co_vars_of_types_chirho, type_kind_chirho,
};
use crate::checker_chirho::utils_chirho::UnifyEnvChirho;

/// What canonicalising an equality leaves.
pub enum CanonicalEqChirho {
    IrredChirho(IrredCtChirho),
    Eq(EqCtChirho),
}

/// One side of an equality: with its synonyms expanded, and as it was written.
#[derive(Clone, Copy)]
struct SideChirho {
    ty_chirho: TypeChirho,
    written_chirho: TypeChirho,
}

impl From<TypeChirho> for SideChirho {
    fn from(ty_chirho: TypeChirho) -> Self {
        Self {
            ty_chirho,
            written_chirho: ty_chirho,
        }
    }
}

impl TcSChirho<'_> {
    /// `solveEquality`.
    pub fn solve_equality_chirho(
        self,
        evidence_chirho: CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StageChirho<Infallible> {
        let (left_chirho, right_chirho) = match zonk_eq_types_chirho(left_chirho, right_chirho) {
            Ok(_) => return self.eq_reflexive_chirho(&evidence_chirho),
            Err(sides_chirho) => sides_chirho,
        };
        match self.can_eq_nc_chirho(
            false,
            evidence_chirho,
            rel_chirho,
            left_chirho.into(),
            right_chirho.into(),
        )? {
            CanonicalEqChirho::IrredChirho(irred_chirho) => {
                self.try_qcs_irred_eq_chirho(&irred_chirho)?;
                self.solve_irred_chirho(irred_chirho)
            }
            CanonicalEqChirho::Eq(eq_chirho) => {
                self.try_inert_eqs_chirho(&eq_chirho)?;
                self.try_fun_deps_chirho(&eq_chirho)?;
                self.try_qcs_eq_chirho(&eq_chirho)?;
                self.add_inert_eq_chirho(eq_chirho);
                Err(StopChirho::SolvedChirho)
            }
        }
    }

    /// `updInertEqs`.
    fn add_inert_eq_chirho(self, eq_chirho: EqCtChirho) {
        self.kick_out_rewritable_chirho(
            KickOutSpecChirho::KoAfterAddingChirho(eq_chirho.eq_lhs_chirho),
            eq_chirho.flavour_role_chirho(),
        );
        let level_chirho = self.level_chirho();
        self.change_cans_chirho(|cans_chirho| cans_chirho.add_eq_chirho(level_chirho, eq_chirho));
    }

    /// `can_eq_nc`. Before anything is rewritten the types are compared as they are, which
    /// often is enough: Note [Eager reflexivity check] and Note [Unsolved equalities].
    fn can_eq_nc_chirho(
        self,
        rewritten_chirho: bool,
        evidence_chirho: CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        left_chirho: SideChirho,
        right_chirho: SideChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        if let (
            TypeNodeChirho::TyConAppChirho(con_chirho, []),
            TypeNodeChirho::TyConAppChirho(other_chirho, []),
        ) = (
            left_chirho.ty_chirho.node_chirho(),
            right_chirho.ty_chirho.node_chirho(),
        ) && con_chirho == other_chirho
        {
            return self.eq_reflexive_chirho(&evidence_chirho);
        }
        if let Some(ty_chirho) = core_view_chirho(left_chirho.ty_chirho) {
            return self.can_eq_nc_chirho(
                rewritten_chirho,
                evidence_chirho,
                rel_chirho,
                SideChirho {
                    ty_chirho,
                    ..left_chirho
                },
                right_chirho,
            );
        }
        if let Some(ty_chirho) = core_view_chirho(right_chirho.ty_chirho) {
            return self.can_eq_nc_chirho(
                rewritten_chirho,
                evidence_chirho,
                rel_chirho,
                left_chirho,
                SideChirho {
                    ty_chirho,
                    ..right_chirho
                },
            );
        }
        if rel_chirho == EqRelChirho::ReprEqChirho {
            // Before newtypes are unwrapped: Note [Eager reflexivity check].
            if rewritten_chirho && eq_type_chirho(left_chirho.ty_chirho, right_chirho.ty_chirho) {
                return self.eq_reflexive_chirho(&evidence_chirho);
            }
            if let Some(inner_chirho) = self
                .tc_chirho
                .top_normalise_new_type_maybe_chirho(left_chirho.ty_chirho)
            {
                return self.can_eq_newtype_chirho(
                    evidence_chirho,
                    SwapFlagChirho::NotSwappedChirho,
                    left_chirho,
                    inner_chirho,
                    right_chirho,
                );
            }
            if let Some(inner_chirho) = self
                .tc_chirho
                .top_normalise_new_type_maybe_chirho(right_chirho.ty_chirho)
            {
                return self.can_eq_newtype_chirho(
                    evidence_chirho,
                    SwapFlagChirho::IsSwappedChirho,
                    right_chirho,
                    inner_chirho,
                    left_chirho,
                );
            }
        }
        if let (TypeNodeChirho::LitTyChirho(_), TypeNodeChirho::LitTyChirho(_)) = (
            left_chirho.ty_chirho.node_chirho(),
            right_chirho.ty_chirho.node_chirho(),
        ) && left_chirho.ty_chirho.same_chirho(right_chirho.ty_chirho)
        {
            return self.eq_reflexive_chirho(&evidence_chirho);
        }
        if let Some((flag_chirho, parts_chirho, other_parts_chirho)) =
            both_fun_tys_chirho(left_chirho.ty_chirho, right_chirho.ty_chirho)
        {
            return self.decompose_fun_ty_chirho(
                &evidence_chirho,
                rel_chirho,
                flag_chirho,
                parts_chirho,
                other_parts_chirho,
            );
        }
        if let (Some((con_chirho, args_chirho)), Some((other_chirho, other_args_chirho))) = (
            tc_split_ty_con_app_maybe_chirho(left_chirho.ty_chirho),
            tc_split_ty_con_app_maybe_chirho(right_chirho.ty_chirho),
        ) && !con_chirho.is_type_family_ty_con_chirho()
            && !other_chirho.is_type_family_ty_con_chirho()
        {
            let role_chirho = rel_chirho.role_chirho();
            let generative_chirho = con_chirho.is_generative_ty_con_chirho(role_chirho)
                && other_chirho.is_generative_ty_con_chirho(role_chirho);
            if rewritten_chirho || generative_chirho {
                return self.can_ty_con_app_chirho(
                    &evidence_chirho,
                    rel_chirho,
                    generative_chirho,
                    (left_chirho.ty_chirho, con_chirho, args_chirho),
                    (right_chirho.ty_chirho, other_chirho, other_args_chirho),
                );
            }
        }
        if is_for_all_ty_chirho(left_chirho.ty_chirho)
            && is_for_all_ty_chirho(right_chirho.ty_chirho)
        {
            return self.can_eq_for_all_chirho(
                &evidence_chirho,
                rel_chirho,
                left_chirho.ty_chirho,
                right_chirho.ty_chirho,
            );
        }
        if !rewritten_chirho {
            let (left_chirho, left_rewriters_chirho) =
                self.rewrite_chirho(&evidence_chirho, left_chirho.written_chirho)?;
            let (right_chirho, right_rewriters_chirho) =
                self.rewrite_chirho(&evidence_chirho, right_chirho.written_chirho)?;
            let sides_chirho = (left_chirho.rd_type_chirho, right_chirho.rd_type_chirho);
            let evidence_chirho = self.rewrite_eq_evidence_chirho(
                &left_rewriters_chirho.union_chirho(&right_rewriters_chirho),
                &evidence_chirho,
                SwapFlagChirho::NotSwappedChirho,
                left_chirho,
                right_chirho,
            );
            return self.can_eq_nc_chirho(
                true,
                evidence_chirho,
                rel_chirho,
                sides_chirho.0.into(),
                sides_chirho.1.into(),
            );
        }
        if rel_chirho == EqRelChirho::NomEqChirho
            && let (Some(parts_chirho), Some(other_parts_chirho)) = (
                tc_split_app_ty_maybe_chirho(left_chirho.ty_chirho),
                tc_split_app_ty_maybe_chirho(right_chirho.ty_chirho),
            )
        {
            return self.can_eq_app_chirho(&evidence_chirho, parts_chirho, other_parts_chirho);
        }
        if let Some(lhs_chirho) = CanEqLhsChirho::new_chirho(left_chirho.ty_chirho) {
            return self.can_eq_can_lhs_chirho(
                evidence_chirho,
                rel_chirho,
                SwapFlagChirho::NotSwappedChirho,
                (lhs_chirho, left_chirho.written_chirho),
                (right_chirho.ty_chirho, right_chirho.written_chirho),
            );
        }
        if let Some(lhs_chirho) = CanEqLhsChirho::new_chirho(right_chirho.ty_chirho) {
            return self.can_eq_can_lhs_chirho(
                evidence_chirho,
                rel_chirho,
                SwapFlagChirho::IsSwappedChirho,
                (lhs_chirho, right_chirho.written_chirho),
                (left_chirho.ty_chirho, left_chirho.written_chirho),
            );
        }
        self.finish_with_irred_chirho(
            match rel_chirho {
                EqRelChirho::ReprEqChirho => CtIrredReasonChirho::ReprEqReasonChirho,
                EqRelChirho::NomEqChirho => CtIrredReasonChirho::ShapeMismatchReasonChirho,
            },
            evidence_chirho,
        )
    }

    /// `can_eq_newtype_nc`: `unwrapped` is what the newtype `ty` stands for.
    fn can_eq_newtype_chirho(
        self,
        evidence_chirho: CtEvidenceChirho,
        swapped_chirho: SwapFlagChirho,
        newtype_chirho: SideChirho,
        unwrapped_chirho: TypeChirho,
        other_chirho: SideChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let loc_chirho = evidence_chirho.loc_chirho().clone();
        self.check_reduction_depth_chirho(&loc_chirho, newtype_chirho.ty_chirho)?;
        let deeper_chirho = evidence_chirho.with_loc_chirho(loc_chirho.bump_depth_chirho());
        let evidence_chirho = self.rewrite_eq_evidence_chirho(
            &Default::default(),
            &deeper_chirho,
            swapped_chirho,
            ReductionChirho::new_chirho(CoercionChirho::axiom_chirho(), unwrapped_chirho),
            ReductionChirho::refl_chirho(other_chirho.written_chirho),
        );
        self.can_eq_nc_chirho(
            false,
            evidence_chirho,
            EqRelChirho::ReprEqChirho,
            unwrapped_chirho.into(),
            other_chirho,
        )
    }

    /// `can_eq_app`: of two applications the functions are equal and the arguments are.
    fn can_eq_app_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        (left_fun_chirho, left_arg_chirho): (TypeChirho, TypeChirho),
        (right_fun_chirho, right_arg_chirho): (TypeChirho, TypeChirho),
    ) -> StageChirho<CanonicalEqChirho> {
        match evidence_chirho {
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let unified_chirho = self.wrap_unifier_chirho(
                    evidence_chirho,
                    EqRelChirho::NomEqChirho,
                    |tc_chirho, env_chirho| {
                        let arg_env_chirho = UnifyEnvChirho {
                            u_loc_chirho: env_chirho
                                .u_loc_chirho
                                .adjust_chirho(is_next_arg_visible_chirho(left_fun_chirho), false),
                            ..env_chirho.clone()
                        };
                        let arg_co_chirho = tc_chirho.u_type_chirho(
                            &arg_env_chirho,
                            left_arg_chirho,
                            right_arg_chirho,
                        );
                        let fun_co_chirho =
                            tc_chirho.u_type_chirho(env_chirho, left_fun_chirho, right_fun_chirho);
                        fun_co_chirho.and_chirho(&arg_co_chirho)
                    },
                );
                self.set_wanted_eq_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    unified_chirho.result_chirho,
                );
                Err(StopChirho::SolvedChirho)
            }
            CtEvidenceChirho::CtGivenChirho(_)
                if is_for_all_ty_chirho(type_kind_chirho(left_fun_chirho))
                    != is_for_all_ty_chirho(type_kind_chirho(right_fun_chirho)) =>
            {
                self.eq_hard_failure_chirho(
                    evidence_chirho,
                    mk_app_ty_chirho(left_fun_chirho, left_arg_chirho),
                    mk_app_ty_chirho(right_fun_chirho, right_arg_chirho),
                )
            }
            CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                let co_chirho = CoercionChirho::co_var_chirho(given_chirho.ctev_evar_chirho);
                let part_chirho = |left_chirho, right_chirho| {
                    self.new_given_chirho(
                        given_chirho.ctev_loc_chirho.clone(),
                        mk_nom_eq_pred_chirho(left_chirho, right_chirho),
                        EvTermChirho::coercion_chirho(co_chirho.clone()),
                    )
                };
                let functions_chirho = part_chirho(left_fun_chirho, right_fun_chirho);
                self.emit_work_nc_chirho([part_chirho(left_arg_chirho, right_arg_chirho)]);
                StopChirho::again_chirho(CtChirho::CNonCanonicalChirho(functions_chirho))
            }
        }
    }

    /// `canTyConApp`.
    fn can_ty_con_app_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        both_generative_chirho: bool,
        (left_chirho, con_chirho, args_chirho): (TypeChirho, TyConChirho, &[TypeChirho]),
        (right_chirho, other_chirho, other_args_chirho): (TypeChirho, TyConChirho, &[TypeChirho]),
    ) -> StageChirho<CanonicalEqChirho> {
        if con_chirho == other_chirho && args_chirho.len() == other_args_chirho.len() {
            // Note [Decomposing newtype equalities].
            let can_decompose_chirho = con_chirho
                .is_injective_ty_con_chirho(rel_chirho.role_chirho())
                || (evidence_chirho.is_wanted_chirho()
                    && !self.with_inerts_chirho(|inerts_chirho| {
                        inerts_chirho
                            .inert_cans_chirho
                            .given_newtype_repr_eq_chirho(con_chirho)
                    }));
            if can_decompose_chirho {
                return self.decompose_ty_con_app_chirho(
                    evidence_chirho,
                    rel_chirho,
                    con_chirho,
                    args_chirho,
                    other_args_chirho,
                );
            }
            return self.eq_soft_failure_chirho(
                CtIrredReasonChirho::ReprEqReasonChirho,
                evidence_chirho,
                left_chirho,
                right_chirho,
            );
        }
        if rel_chirho == EqRelChirho::NomEqChirho || both_generative_chirho {
            self.eq_hard_failure_chirho(evidence_chirho, left_chirho, right_chirho)
        } else {
            self.eq_soft_failure_chirho(
                CtIrredReasonChirho::ReprEqReasonChirho,
                evidence_chirho,
                left_chirho,
                right_chirho,
            )
        }
    }

    /// `canDecomposableTyConAppOK`.
    fn decompose_ty_con_app_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
        other_args_chirho: &[TypeChirho],
    ) -> StageChirho<CanonicalEqChirho> {
        let roles_chirho = || con_chirho.ty_con_roles_x_chirho(rel_chirho.role_chirho());
        let pairs_chirho = || {
            args_chirho
                .iter()
                .copied()
                .zip(other_args_chirho.iter().copied())
        };
        match evidence_chirho {
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let unified_chirho = self.wrap_unifier_chirho(
                    evidence_chirho,
                    rel_chirho,
                    |tc_chirho, env_chirho| {
                        let binders_chirho = con_chirho.ty_con_binders_chirho();
                        let parts_chirho: Vec<CoercionChirho> = roles_chirho()
                            .zip(pairs_chirho())
                            .enumerate()
                            .map(
                                |(place_chirho, (u_role_chirho, (left_chirho, right_chirho)))| {
                                    let u_loc_chirho = match binders_chirho.get(place_chirho) {
                                        Some(binder_chirho) => env_chirho
                                            .u_loc_chirho
                                            .ty_con_binder_chirho(*binder_chirho),
                                        None => env_chirho.u_loc_chirho.clone(),
                                    };
                                    let env_chirho = UnifyEnvChirho {
                                        u_role_chirho,
                                        u_loc_chirho,
                                        ..env_chirho.clone()
                                    };
                                    tc_chirho.u_type_chirho(&env_chirho, left_chirho, right_chirho)
                                },
                            )
                            .collect();
                        CoercionChirho::all_chirho(&parts_chirho)
                    },
                );
                self.set_wanted_eq_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    unified_chirho.result_chirho,
                );
            }
            CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                let co_chirho = CoercionChirho::co_var_chirho(given_chirho.ctev_evar_chirho);
                let parts_chirho = roles_chirho()
                    .zip(pairs_chirho())
                    .filter(|(role_chirho, _)| *role_chirho != RoleChirho::PhantomChirho)
                    .map(|(role_chirho, (left_chirho, right_chirho))| {
                        (
                            EqRelChirho::of_role_chirho(role_chirho),
                            left_chirho,
                            right_chirho,
                            co_chirho.clone(),
                        )
                    })
                    .collect();
                self.emit_new_givens_chirho(&given_chirho.ctev_loc_chirho, parts_chirho);
            }
        }
        Err(StopChirho::SolvedChirho)
    }

    /// `canDecomposableFunTy`. Each side is the multiplicity, the argument and the result.
    fn decompose_fun_ty_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        _flag_chirho: FunTyFlagChirho,
        left_chirho: [TypeChirho; 3],
        right_chirho: [TypeChirho; 3],
    ) -> StageChirho<CanonicalEqChirho> {
        let rels_chirho = [EqRelChirho::NomEqChirho, rel_chirho, rel_chirho];
        match evidence_chirho {
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let unified_chirho = self.wrap_unifier_chirho(
                    evidence_chirho,
                    rel_chirho,
                    |tc_chirho, env_chirho| {
                        let mut all_parts_chirho = CoercionChirho::ReflChirho;
                        for place_chirho in 0..3 {
                            let env_chirho = UnifyEnvChirho {
                                u_role_chirho: rels_chirho[place_chirho].role_chirho(),
                                u_loc_chirho: if place_chirho == 0 {
                                    env_chirho.u_loc_chirho.to_invisible_chirho()
                                } else {
                                    env_chirho.u_loc_chirho.clone()
                                },
                                ..env_chirho.clone()
                            };
                            let part_chirho = tc_chirho.u_type_chirho(
                                &env_chirho,
                                left_chirho[place_chirho],
                                right_chirho[place_chirho],
                            );
                            all_parts_chirho = all_parts_chirho.and_chirho(&part_chirho);
                        }
                        all_parts_chirho
                    },
                );
                self.set_wanted_eq_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    unified_chirho.result_chirho,
                );
            }
            CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                let co_chirho = CoercionChirho::co_var_chirho(given_chirho.ctev_evar_chirho);
                let parts_chirho = (0..3)
                    .map(|place_chirho| {
                        (
                            rels_chirho[place_chirho],
                            left_chirho[place_chirho],
                            right_chirho[place_chirho],
                            co_chirho.clone(),
                        )
                    })
                    .collect();
                self.emit_new_givens_chirho(&given_chirho.ctev_loc_chirho, parts_chirho);
            }
        }
        Err(StopChirho::SolvedChirho)
    }

    /// `can_eq_nc_forall`: the bodies are equal for new constants, which an implication of
    /// its own has to show.
    fn can_eq_for_all_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = evidence_chirho else {
            // Note [Decomposing polytype equality]: a given one is of no use.
            return Err(StopChirho::SolvedChirho);
        };
        let (binders_chirho, phi_chirho, other_binders_chirho, other_phi_chirho) =
            split_for_alls_chirho(left_chirho, right_chirho);
        let visible_alike_chirho = binders_chirho.iter().zip(&other_binders_chirho).all(
            |(binder_chirho, other_chirho)| {
                binder_chirho
                    .flag_chirho
                    .eq_vis_chirho(other_chirho.flag_chirho)
            },
        );
        if rel_chirho == EqRelChirho::NomEqChirho && !visible_alike_chirho {
            return self.eq_hard_failure_chirho(evidence_chirho, left_chirho, right_chirho);
        }
        let info_chirho =
            SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::UnifyForAllSkolChirho(phi_chirho));
        let mut subst_chirho =
            SubstChirho::empty_chirho(ty_co_vars_of_types_chirho(&[left_chirho, right_chirho]));
        let skolems_chirho = self.tc_chirho.tc_inst_skol_ty_vars_x_chirho(
            info_chirho,
            false,
            &mut subst_chirho,
            &binder_vars_chirho(&binders_chirho),
        );
        let phi_chirho = subst_chirho.subst_ty_chirho(phi_chirho);
        let (level_chirho, (all_co_chirho, wanteds_chirho)) =
            self.push_level_chirho(|tcs_chirho| {
                tcs_chirho.unify_for_all_body_chirho(
                    evidence_chirho,
                    rel_chirho,
                    |tc_chirho, env_chirho| {
                        let mut other_subst_chirho =
                            SubstChirho::empty_chirho(subst_chirho.in_scope_chirho.clone());
                        let mut kinds_chirho = CoercionChirho::ReflChirho;
                        let kind_env_chirho = UnifyEnvChirho {
                            u_role_chirho: RoleChirho::NominalChirho,
                            ..env_chirho.clone()
                        };
                        for (skolem_chirho, binder_chirho) in
                            skolems_chirho.iter().zip(&other_binders_chirho)
                        {
                            let other_kind_chirho = other_subst_chirho
                                .subst_ty_chirho(binder_chirho.var_chirho.kind_chirho());
                            let kind_co_chirho = tc_chirho.u_type_chirho(
                                &kind_env_chirho,
                                skolem_chirho.kind_chirho(),
                                other_kind_chirho,
                            );
                            other_subst_chirho.extend_and_in_scope_chirho(
                                binder_chirho.var_chirho,
                                mk_ty_var_ty_chirho(*skolem_chirho),
                            );
                            kinds_chirho = kinds_chirho.and_chirho(&kind_co_chirho);
                        }
                        let body_chirho = tc_chirho.u_type_chirho(
                            env_chirho,
                            phi_chirho,
                            other_subst_chirho.subst_ty_unchecked_chirho(other_phi_chirho),
                        );
                        kinds_chirho.and_chirho(&body_chirho)
                    },
                )
            });
        let implication_chirho = ImplicationChirho {
            ic_skols_chirho: skolems_chirho,
            ic_warn_inaccessible_chirho: false,
            ic_wanted_chirho: WantedConstraintsChirho {
                wc_simple_chirho: wanteds_chirho,
                ..WantedConstraintsChirho::default()
            },
            ..ImplicationChirho::new_chirho(
                level_chirho,
                info_chirho.anon_chirho(),
                wanted_chirho.ctev_loc_chirho.ctl_env_chirho.clone(),
                EvBindsVarChirho::new_co_chirho(),
            )
        };
        if self.try_solve_implication_chirho(implication_chirho)? {
            self.set_wanted_eq_chirho(wanted_chirho.ctev_dest_chirho, all_co_chirho.zonk_chirho());
            return Err(StopChirho::SolvedChirho);
        }
        self.eq_soft_failure_chirho(
            CtIrredReasonChirho::IrredShapeReasonChirho,
            evidence_chirho,
            left_chirho,
            right_chirho,
        )
    }

    /// `canEqSoftFailure`: it may be solved later on.
    fn eq_soft_failure_chirho(
        self,
        reason_chirho: CtIrredReasonChirho,
        evidence_chirho: &CtEvidenceChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let (left_chirho, left_rewriters_chirho) =
            self.rewrite_chirho(evidence_chirho, left_chirho)?;
        let (right_chirho, right_rewriters_chirho) =
            self.rewrite_chirho(evidence_chirho, right_chirho)?;
        let evidence_chirho = self.rewrite_eq_evidence_chirho(
            &left_rewriters_chirho.union_chirho(&right_rewriters_chirho),
            evidence_chirho,
            SwapFlagChirho::NotSwappedChirho,
            left_chirho,
            right_chirho,
        );
        self.finish_with_irred_chirho(reason_chirho, evidence_chirho)
    }

    /// `canEqHardFailure`: it never will be.
    fn eq_hard_failure_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        let (left_chirho, left_rewriters_chirho) =
            self.rewrite_for_errors_chirho(evidence_chirho, left_chirho)?;
        let (right_chirho, right_rewriters_chirho) =
            self.rewrite_for_errors_chirho(evidence_chirho, right_chirho)?;
        let evidence_chirho = self.rewrite_eq_evidence_chirho(
            &left_rewriters_chirho.union_chirho(&right_rewriters_chirho),
            evidence_chirho,
            SwapFlagChirho::NotSwappedChirho,
            left_chirho,
            right_chirho,
        );
        self.finish_with_irred_chirho(
            CtIrredReasonChirho::ShapeMismatchReasonChirho,
            evidence_chirho,
        )
    }

    /// `finishCanWithIrred`.
    pub(in crate::checker_chirho::solver_chirho) fn finish_with_irred_chirho(
        self,
        ir_reason_chirho: CtIrredReasonChirho,
        ir_ev_chirho: CtEvidenceChirho,
    ) -> StageChirho<CanonicalEqChirho> {
        if ir_reason_chirho.is_insoluble_chirho() {
            self.try_early_abort_chirho()?;
        }
        Ok(CanonicalEqChirho::IrredChirho(IrredCtChirho {
            ir_ev_chirho,
            ir_reason_chirho,
        }))
    }

    /// `canEqReflexive`.
    pub(in crate::checker_chirho::solver_chirho) fn eq_reflexive_chirho<T>(
        self,
        evidence_chirho: &CtEvidenceChirho,
    ) -> StageChirho<T> {
        self.set_ev_bind_if_wanted_chirho(
            evidence_chirho,
            true,
            EvTermChirho::coercion_chirho(CoercionChirho::ReflChirho),
        );
        Err(StopChirho::SolvedChirho)
    }

    /// `rewriteEqEvidence`: the constraint between what the two sides were reduced to. With
    /// `IsSwapped`, the old constraint has them the other way round.
    pub(in crate::checker_chirho::solver_chirho) fn rewrite_eq_evidence_chirho(
        self,
        new_rewriters_chirho: &RewriterSetChirho,
        old_chirho: &CtEvidenceChirho,
        swapped_chirho: SwapFlagChirho,
        left_chirho: ReductionChirho,
        right_chirho: ReductionChirho,
    ) -> CtEvidenceChirho {
        let pred_chirho =
            old_chirho.eq_pred_like_chirho(left_chirho.rd_type_chirho, right_chirho.rd_type_chirho);
        if !swapped_chirho.is_swapped_chirho()
            && left_chirho.rd_co_chirho.is_refl_chirho()
            && right_chirho.rd_co_chirho.is_refl_chirho()
        {
            return old_chirho.clone().with_pred_chirho(pred_chirho);
        }
        let around_chirho = left_chirho
            .rd_co_chirho
            .and_chirho(&right_chirho.rd_co_chirho);
        match old_chirho {
            CtEvidenceChirho::CtGivenChirho(given_chirho) => self.new_given_chirho(
                given_chirho.ctev_loc_chirho.clone(),
                pred_chirho,
                EvTermChirho::coercion_chirho(around_chirho.and_chirho(
                    &CoercionChirho::co_var_chirho(given_chirho.ctev_evar_chirho),
                )),
            ),
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let (evidence_chirho, co_chirho) = self.new_wanted_eq_chirho(
                    &wanted_chirho.ctev_loc_chirho,
                    &wanted_chirho
                        .ctev_rewriters_chirho
                        .union_chirho(new_rewriters_chirho),
                    old_chirho.eq_rel_chirho(),
                    left_chirho.rd_type_chirho,
                    right_chirho.rd_type_chirho,
                );
                self.set_wanted_eq_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    around_chirho.and_chirho(&co_chirho),
                );
                evidence_chirho
            }
        }
    }
}

/// `zonkEqTypes`: follows solved variables only as far as the two types agree. Gives the
/// type if they are the same, or else both of them.
fn zonk_eq_types_chirho(
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Result<TypeChirho, (TypeChirho, TypeChirho)> {
    if left_chirho.same_chirho(right_chirho) {
        return Ok(left_chirho);
    }
    let differ_chirho = Err((left_chirho, right_chirho));
    match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
        (TypeNodeChirho::TyVarTyChirho(var_chirho), _)
            if var_chirho.solution_chirho().is_some() =>
        {
            var_chirho
                .solution_chirho()
                .map_or(differ_chirho, |left_chirho| {
                    zonk_eq_types_chirho(left_chirho, right_chirho)
                })
        }
        (_, TypeNodeChirho::TyVarTyChirho(var_chirho))
            if var_chirho.solution_chirho().is_some() =>
        {
            var_chirho
                .solution_chirho()
                .map_or(differ_chirho, |right_chirho| {
                    zonk_eq_types_chirho(left_chirho, right_chirho)
                })
        }
        (TypeNodeChirho::TyVarTyChirho(_), _) | (_, TypeNodeChirho::TyVarTyChirho(_)) => {
            differ_chirho
        }
        (
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            },
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho: other_af_chirho,
                ft_mult_chirho: other_mult_chirho,
                ft_arg_chirho: other_arg_chirho,
                ft_res_chirho: other_res_chirho,
            },
        ) => {
            if ft_af_chirho != other_af_chirho || !eq_type_chirho(ft_mult_chirho, other_mult_chirho)
            {
                return differ_chirho;
            }
            combine_chirho(
                &[ft_arg_chirho, ft_res_chirho],
                &[other_arg_chirho, other_res_chirho],
                |parts_chirho| {
                    mk_fun_ty_chirho(
                        ft_af_chirho,
                        ft_mult_chirho,
                        parts_chirho[0],
                        parts_chirho[1],
                    )
                },
            )
        }
        (TypeNodeChirho::FunTyChirho { .. }, _) | (_, TypeNodeChirho::FunTyChirho { .. }) => {
            differ_chirho
        }
        _ => match (
            split_ty_con_app_no_view_maybe_chirho(left_chirho),
            split_ty_con_app_no_view_maybe_chirho(right_chirho),
        ) {
            (Some((con_chirho, args_chirho)), Some((other_chirho, other_args_chirho)))
                if con_chirho == other_chirho && args_chirho.len() == other_args_chirho.len() =>
            {
                combine_chirho(args_chirho, other_args_chirho, |parts_chirho| {
                    mk_ty_con_app_chirho(con_chirho, parts_chirho)
                })
            }
            _ => differ_chirho,
        },
    }
}

/// `combine_results`, and the type of the parts.
fn combine_chirho(
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
    make_chirho: impl Fn(&[TypeChirho]) -> TypeChirho,
) -> Result<TypeChirho, (TypeChirho, TypeChirho)> {
    let mut same_chirho = true;
    let (left_chirho, right_chirho): (Vec<TypeChirho>, Vec<TypeChirho>) = left_chirho
        .iter()
        .zip(right_chirho)
        .map(|(left_chirho, right_chirho)| {
            match zonk_eq_types_chirho(*left_chirho, *right_chirho) {
                Ok(ty_chirho) => (ty_chirho, ty_chirho),
                Err(sides_chirho) => {
                    same_chirho = false;
                    sides_chirho
                }
            }
        })
        .unzip();
    if same_chirho {
        Ok(make_chirho(&left_chirho))
    } else {
        Err((make_chirho(&left_chirho), make_chirho(&right_chirho)))
    }
}

/// Two functions of the same sort: of each the multiplicity, the argument and the result.
fn both_fun_tys_chirho(
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Option<(FunTyFlagChirho, [TypeChirho; 3], [TypeChirho; 3])> {
    let parts_chirho = |ty_chirho: TypeChirho| match ty_chirho.node_chirho() {
        TypeNodeChirho::FunTyChirho {
            ft_af_chirho,
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
        } => Some((ft_af_chirho, [ft_mult_chirho, ft_arg_chirho, ft_res_chirho])),
        _ => None,
    };
    let (flag_chirho, left_chirho) = parts_chirho(left_chirho)?;
    let (other_chirho, right_chirho) = parts_chirho(right_chirho)?;
    (flag_chirho == other_chirho).then_some((flag_chirho, left_chirho, right_chirho))
}

/// `split_foralls`: as many binders as both have.
fn split_for_alls_chirho(
    mut left_chirho: TypeChirho,
    mut right_chirho: TypeChirho,
) -> (
    Vec<ForAllTyBinderChirho>,
    TypeChirho,
    Vec<ForAllTyBinderChirho>,
    TypeChirho,
) {
    let mut binders_chirho = Vec::new();
    let mut others_chirho = Vec::new();
    while let (Some((binder_chirho, left_body_chirho)), Some((other_chirho, right_body_chirho))) = (
        split_for_all_ty_maybe_chirho(left_chirho),
        split_for_all_ty_maybe_chirho(right_chirho),
    ) {
        binders_chirho.push(binder_chirho);
        others_chirho.push(other_chirho);
        left_chirho = left_body_chirho;
        right_chirho = right_body_chirho;
    }
    (binders_chirho, left_chirho, others_chirho, right_chirho)
}

/// `isNextArgVisible`.
fn is_next_arg_visible_chirho(function_chirho: TypeChirho) -> bool {
    match split_pi_ty_maybe_chirho(type_kind_chirho(function_chirho)) {
        Some((binder_chirho, _)) => binder_chirho.is_visible_chirho(),
        None => true,
    }
}
