// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What happens to constraints that are still there at the end: variables of special kinds,
//! equalities, call stacks and the `default` rules. `compiler/GHC/Tc/Solver/Default.hs`,
//! and `tcGetDefaultTys` of `compiler/GHC/Tc/Utils/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho, UnitIdChirho,
    external_name_chirho,
};

use super::implication_chirho::set_implication_status_chirho;
use super::monad_chirho::TcSChirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtChirho, CtEvidenceChirho, CtLocChirho, CtOriginChirho, EvBindsVarChirho,
    EvCallStackChirho, EvExprChirho, EvTermChirho, EvVarChirho, ImplicationChirho,
    WantedConstraintsChirho, is_unsatisfiable_ct_maybe_chirho,
};
use crate::checker_chirho::environment_chirho::{lookup_id_chirho, tc_match_ty_kis_chirho};
use crate::checker_chirho::monad_chirho::{
    ClassDefaultsChirho, TcMChirho, TcResultChirho, TcRnMessageChirho,
};
use crate::checker_chirho::things_chirho::{
    ClassChirho, EqRelChirho, PredChirho, TyConKeyChirho, classify_pred_type_chirho,
    get_class_pred_tys_maybe_chirho, is_call_stack_pred_chirho, is_exception_context_pred_chirho,
    lifted_rep_ty_chirho, many_ty_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, SubstChirho, TyVarChirho, TyVarSetChirho, TypeChirho,
    close_over_kinds_chirho, eq_type_chirho, filter_out_invisible_types_chirho,
    get_ty_var_maybe_chirho, is_levity_ty_chirho, is_multiplicity_ty_chirho,
    is_runtime_rep_ty_chirho, mk_ty_var_tys_chirho, ty_co_vars_of_type_chirho, type_kind_chirho,
};
use crate::checker_chirho::utils_chirho::{
    TyEqCheckerChirho, TyEqFlagsChirho, check_top_shape_chirho,
};
use crate::checker_chirho::zonk_chirho::{
    zonk_tc_type_chirho, zonk_ty_vars_and_fv_list_chirho, zonk_wc_chirho,
};

impl TcSChirho<'_> {
    /// `tryDefaulting`.
    pub fn try_defaulting_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let wanted_chirho = self.try_ty_var_defaulting_chirho(wanted_chirho)?;
        let wanted_chirho = self.try_constraint_defaulting_chirho(wanted_chirho)?;
        let wanted_chirho = self.try_type_class_defaulting_chirho(wanted_chirho)?;
        self.try_unsatisfiable_givens_chirho(wanted_chirho)
    }

    /// `tryDefaultingForAmbiguityCheck`.
    pub fn try_defaulting_for_ambiguity_check_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let wanted_chirho = self.try_constraint_defaulting_chirho(wanted_chirho)?;
        self.try_unsatisfiable_givens_chirho(wanted_chirho)
    }

    /// `solveAgainIf`.
    fn solve_again_if_chirho(
        self,
        changed_chirho: bool,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        if changed_chirho {
            self.nest_chirho(|tcs_chirho| tcs_chirho.solve_wanteds_chirho(wanted_chirho))
        } else {
            Ok(wanted_chirho)
        }
    }

    /// `tryTyVarDefaulting`: Note [Top-level Defaulting Plan], step one.
    fn try_ty_var_defaulting_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        if wanted_chirho.is_empty_chirho() {
            return Ok(wanted_chirho);
        }
        let kept_chirho = wanted_chirho.non_defaultable_ty_vars_chirho();
        let mut changed_chirho = false;
        for var_chirho in zonk_ty_vars_and_fv_list_chirho(&wanted_chirho.vars_list_chirho()) {
            changed_chirho |= var_chirho.is_meta_ty_var_chirho()
                && !kept_chirho.contains_chirho(var_chirho)
                && self.default_ty_var_chirho(var_chirho);
        }
        self.solve_again_if_chirho(changed_chirho, wanted_chirho)
    }

    /// `defaultTyVarTcS`.
    fn default_ty_var_chirho(self, var_chirho: TyVarChirho) -> bool {
        let kind_chirho = var_chirho.kind_chirho();
        let ty_chirho = if var_chirho.is_ty_var_ty_var_chirho() {
            return false;
        } else if is_runtime_rep_ty_chirho(kind_chirho) {
            lifted_rep_ty_chirho()
        } else if is_levity_ty_chirho(kind_chirho) {
            ty_con_ty_chirho(TyConKeyChirho::LiftedKeyChirho)
        } else if is_multiplicity_ty_chirho(kind_chirho) {
            many_ty_chirho()
        } else {
            return false;
        };
        self.unify_ty_var_chirho(var_chirho, ty_chirho);
        true
    }

    /// `tryUnsatisfiableGivens`, after Note [Implementation of Unsatisfiable constraints],
    /// point C.
    fn try_unsatisfiable_givens_chirho(
        self,
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        let mut changed_chirho = false;
        self.use_unsatisfiable_givens_chirho(&mut wanted_chirho, &mut changed_chirho);
        self.solve_again_if_chirho(changed_chirho, wanted_chirho)
    }

    fn use_unsatisfiable_givens_chirho(
        self,
        wanted_chirho: &mut WantedConstraintsChirho,
        changed_chirho: &mut bool,
    ) {
        for implication_chirho in &mut wanted_chirho.wc_impl_chirho {
            if implication_chirho.ic_status_chirho.is_solved_chirho() {
                continue;
            }
            let given_chirho = implication_chirho
                .ic_given_chirho
                .iter()
                .find_map(|given_chirho| {
                    Some((
                        *given_chirho,
                        is_unsatisfiable_ct_maybe_chirho(given_chirho.type_chirho())?,
                    ))
                });
            if let Some((given_chirho, message_chirho)) = given_chirho {
                *changed_chirho = true;
                self.solve_using_unsatisfiable_chirho(
                    given_chirho,
                    message_chirho,
                    implication_chirho,
                );
            } else {
                self.use_unsatisfiable_givens_chirho(
                    &mut implication_chirho.ic_wanted_chirho,
                    changed_chirho,
                );
                set_implication_status_chirho(implication_chirho);
            }
        }
    }

    /// `solveImplicationUsingUnsatGiven`.
    fn solve_using_unsatisfiable_chirho(
        self,
        given_chirho: EvVarChirho,
        message_chirho: TypeChirho,
        implication_chirho: &mut ImplicationChirho,
    ) {
        if implication_chirho.ic_binds_chirho.is_co_chirho() {
            return;
        }
        let ImplicationChirho {
            ic_binds_chirho,
            ic_tclvl_chirho,
            ic_wanted_chirho,
            ..
        } = implication_chirho;
        self.nest_implic_chirho(ic_binds_chirho, *ic_tclvl_chirho, |tcs_chirho| {
            for ct_chirho in std::mem::take(&mut ic_wanted_chirho.wc_simple_chirho) {
                if let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = ct_chirho.evidence_chirho()
                {
                    let pred_chirho = wanted_chirho.ctev_pred_chirho;
                    let term_chirho = tcs_chirho.unsatisfiable_expr_chirho(
                        given_chirho,
                        message_chirho,
                        pred_chirho,
                    );
                    tcs_chirho.set_wanted_ev_term_chirho(
                        wanted_chirho.ctev_dest_chirho,
                        false,
                        term_chirho.into(),
                    );
                }
            }
            for inner_chirho in &mut ic_wanted_chirho.wc_impl_chirho {
                tcs_chirho.solve_using_unsatisfiable_chirho(
                    given_chirho,
                    message_chirho,
                    inner_chirho,
                );
            }
        });
        implication_chirho
            .ic_need_implic_chirho
            .ens_fvs_chirho
            .insert_chirho(given_chirho);
        set_implication_status_chirho(implication_chirho);
    }

    /// `unsatisfiableEvExpr`.
    fn unsatisfiable_expr_chirho(
        self,
        given_chirho: EvVarChirho,
        message_chirho: TypeChirho,
        pred_chirho: PredTypeChirho,
    ) -> EvExprChirho {
        if self.tc_chirho.gbl_chirho.tcg_mod_chirho
            == ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.TypeError")
        {
            return EvExprChirho::VarChirho(given_chirho);
        }
        EvExprChirho::UnsatisfiableChirho(given_chirho, message_chirho, pred_chirho)
    }

    /// `tryConstraintDefaulting`.
    fn try_constraint_defaulting_chirho(
        self,
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        if wanted_chirho.is_empty_chirho() {
            return Ok(wanted_chirho);
        }
        let (unified_chirho, ()) = self.report_unifications_chirho(|tcs_chirho| {
            tcs_chirho.default_constraints_chirho(&mut wanted_chirho)
        });
        self.solve_again_if_chirho(unified_chirho > 0, wanted_chirho)
    }

    fn default_constraints_chirho(self, wanted_chirho: &mut WantedConstraintsChirho) {
        wanted_chirho
            .wc_simple_chirho
            .retain(|ct_chirho| !self.default_constraint_chirho(ct_chirho));
        for implication_chirho in &mut wanted_chirho.wc_impl_chirho {
            if implication_chirho.ic_status_chirho.is_solved_chirho() {
                continue;
            }
            self.set_ev_binds_chirho(&implication_chirho.ic_binds_chirho, |tcs_chirho| {
                tcs_chirho.default_constraints_chirho(&mut implication_chirho.ic_wanted_chirho);
            });
            set_implication_status_chirho(implication_chirho);
        }
    }

    /// `tryCtDefaultingStrategy`: whether the constraint is solved now.
    fn default_constraint_chirho(self, ct_chirho: &CtChirho) -> bool {
        match classify_pred_type_chirho(ct_chirho.pred_chirho()) {
            PredChirho::ClassPredChirho(class_chirho, args_chirho) => {
                if is_call_stack_pred_chirho(class_chirho, args_chirho).is_some() {
                    // `defaultCallStack`.
                    self.solve_call_stack_chirho(
                        ct_chirho.evidence_chirho(),
                        &EvCallStackChirho::EvCsEmptyChirho,
                    );
                    return true;
                }
                is_exception_context_pred_chirho(class_chirho, args_chirho).is_some()
                    && self.default_exception_context_chirho(ct_chirho.evidence_chirho())
            }
            PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) => {
                self.default_nominal_eq_chirho(ct_chirho, left_chirho, right_chirho)
            }
            PredChirho::EqPredChirho(EqRelChirho::ReprEqChirho, left_chirho, right_chirho) => {
                // Coercible is tried as equality: Note [Defaulting equalities].
                if matches!(ct_chirho, CtChirho::CIrredCanChirho(irred_chirho) if irred_chirho.ir_reason_chirho.is_insoluble_chirho())
                {
                    return false;
                }
                let (left_chirho, right_chirho) = (
                    zonk_tc_type_chirho(left_chirho),
                    zonk_tc_type_chirho(right_chirho),
                );
                let unified_chirho = self.wrap_unifier_x_chirho(
                    ct_chirho.evidence_chirho(),
                    EqRelChirho::NomEqChirho,
                    |tc_chirho, env_chirho| {
                        tc_chirho.u_type_chirho(env_chirho, left_chirho, right_chirho)
                    },
                );
                let solved_chirho = unified_chirho.deferred_chirho.is_empty();
                if solved_chirho {
                    let term_chirho = EvTermChirho::coercion_chirho(unified_chirho.result_chirho);
                    self.set_ev_bind_if_wanted_chirho(
                        ct_chirho.evidence_chirho(),
                        true,
                        term_chirho,
                    );
                }
                solved_chirho
            }
            PredChirho::ForAllPredChirho(..) | PredChirho::IrredPredChirho(_) => false,
        }
    }

    /// `defaultExceptionContext`. The warning is one of `-Wdefaulted-exception-context`.
    fn default_exception_context_chirho(self, evidence_chirho: &CtEvidenceChirho) -> bool {
        let span_chirho = evidence_chirho.loc_chirho().span_chirho();
        self.tc_chirho
            .set_ct_loc_chirho(evidence_chirho.loc_chirho(), |tc_chirho| {
                tc_chirho.add_warning_chirho(TcRnMessageChirho::DefaultedExceptionContextChirho(
                    span_chirho,
                ));
            });
        let empty_chirho = lookup_id_chirho(external_name_chirho(
            ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Exception.Context"),
            OccNameChirho::var_chirho("emptyExceptionContext"),
        ));
        let empty_chirho = EvExprChirho::VarChirho(
            empty_chirho.expect("the empty exception context is in the library"),
        );
        self.set_ev_bind_if_wanted_chirho(
            evidence_chirho,
            true,
            empty_chirho
                .wrap_ip_chirho(evidence_chirho.pred_chirho())
                .into(),
        );
        true
    }

    /// `defaultEquality` for a nominal one: `a ~ F b` with nothing else to find out what `a`
    /// is.
    fn default_nominal_eq_chirho(
        self,
        ct_chirho: &CtChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> bool {
        let (left_chirho, right_chirho) = (
            zonk_tc_type_chirho(left_chirho),
            zonk_tc_type_chirho(right_chirho),
        );
        let (var_chirho, ty_chirho) = match (
            get_ty_var_maybe_chirho(left_chirho),
            get_ty_var_maybe_chirho(right_chirho),
        ) {
            (Some(var_chirho), _) => (var_chirho, right_chirho),
            (None, Some(var_chirho)) => (var_chirho, left_chirho),
            (None, None) => return false,
        };
        let shape_fits_chirho = var_chirho.meta_chirho().is_some_and(|meta_chirho| {
            check_top_shape_chirho(meta_chirho.mtv_info_chirho, ty_chirho)
        });
        if !shape_fits_chirho
            || !eq_type_chirho(var_chirho.kind_chirho(), type_kind_chirho(ty_chirho))
        {
            return false;
        }
        let mut checker_chirho = TyEqCheckerChirho::new_chirho(self.tc_chirho);
        if checker_chirho
            .check_ty_eq_rhs_chirho(&TyEqFlagsChirho::defaulting_chirho(var_chirho), ty_chirho)
            .is_err()
        {
            return false;
        }
        self.unify_ty_var_chirho(var_chirho, ty_chirho);
        let refl_chirho = EvTermChirho::coercion_chirho(CoercionChirho::ReflChirho);
        self.set_ev_bind_if_wanted_chirho(ct_chirho.evidence_chirho(), true, refl_chirho);
        true
    }

    /// `tryTypeClassDefaulting`, `applyDefaultingRules`.
    fn try_type_class_defaulting_chirho(
        self,
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<WantedConstraintsChirho> {
        if wanted_chirho.is_empty_chirho() || wanted_chirho.is_insoluble_chirho() {
            return Ok(wanted_chirho);
        }
        let defaults_chirho = self.tc_chirho.default_tys_chirho();
        zonk_wc_chirho(&mut wanted_chirho);
        let mut changed_chirho = false;
        for (var_chirho, group_chirho) in
            self.defaultable_groups_chirho(&defaults_chirho, &wanted_chirho)
        {
            changed_chirho |= self.disambiguate_chirho(
                &wanted_chirho,
                &defaults_chirho,
                var_chirho,
                &group_chirho,
            )?;
        }
        self.solve_again_if_chirho(changed_chirho, wanted_chirho)
    }

    /// `findDefaultableGroups`.
    fn defaultable_groups_chirho(
        self,
        defaults_chirho: &[ClassDefaultsChirho],
        wanted_chirho: &WantedConstraintsChirho,
    ) -> Vec<(TyVarChirho, Vec<CtChirho>)> {
        if defaults_chirho.is_empty() {
            return Vec::new();
        }
        let extended_chirho = self
            .tc_chirho
            .xopt_chirho(ExtensionChirho::ExtendedDefaultRulesChirho);
        let has_default_chirho = |class_chirho: ClassChirho| {
            defaults_chirho
                .iter()
                .any(|default| default.cd_class_chirho == class_chirho.name_chirho())
        };
        let mut others_chirho = TyVarSetChirho::default();
        let mut unary_chirho: Vec<(TyVarChirho, ClassChirho, CtChirho)> = Vec::new();
        for ct_chirho in wanted_chirho.approximate_chirho(true).0 {
            match unary_pred_chirho(ct_chirho.pred_chirho()) {
                Some((var_chirho, class_chirho)) => {
                    unary_chirho.push((var_chirho, class_chirho, ct_chirho))
                }
                None => {
                    others_chirho.union_chirho(&ty_co_vars_of_type_chirho(ct_chirho.pred_chirho()))
                }
            }
        }
        unary_chirho.sort_by_key(|(var_chirho, ..)| var_chirho.unique_chirho());
        unary_chirho
            .chunk_by(|(first_chirho, ..), (second_chirho, ..)| first_chirho == second_chirho)
            .filter(|group_chirho| {
                let var_chirho = group_chirho[0].0;
                let mut classes_chirho = group_chirho
                    .iter()
                    .map(|(_, class_chirho, _)| *class_chirho);
                // `isTyConableTyVar`.
                !var_chirho.is_ty_var_ty_var_chirho()
                    && (extended_chirho || !others_chirho.contains_chirho(var_chirho))
                    && classes_chirho.clone().any(has_default_chirho)
                    && (extended_chirho
                        || classes_chirho.all(|class_chirho| {
                            is_standard_chirho(class_chirho) || has_default_chirho(class_chirho)
                        }))
            })
            .map(|group_chirho| {
                let cts_chirho = group_chirho
                    .iter()
                    .map(|(.., ct_chirho)| ct_chirho.clone())
                    .collect();
                (group_chirho[0].0, cts_chirho)
            })
            .collect()
    }

    /// `disambigGroup`: for each class with defaults, the first of its types at which all
    /// constraints are solved; if these agree, the variable is that type.
    fn disambiguate_chirho(
        self,
        wanted_chirho: &WantedConstraintsChirho,
        defaults_chirho: &[ClassDefaultsChirho],
        var_chirho: TyVarChirho,
        group_chirho: &[CtChirho],
    ) -> TcResultChirho<bool> {
        let proposals_chirho: Vec<&ClassDefaultsChirho> = defaults_chirho
            .iter()
            .filter(|default| {
                group_chirho.iter().any(|ct_chirho| {
                    get_class_pred_tys_maybe_chirho(ct_chirho.pred_chirho()).is_some_and(
                        |(class_chirho, _)| class_chirho.name_chirho() == default.cd_class_chirho,
                    )
                })
            })
            .collect();
        if !proposals_chirho.is_empty() && var_chirho.solution_chirho().is_some() {
            let preds_chirho = wanted_chirho
                .wc_simple_chirho
                .iter()
                .map(CtChirho::pred_chirho)
                .collect();
            let problem_chirho =
                TcRnMessageChirho::InvalidDefaultedTyVarChirho(preds_chirho, vec![var_chirho]);
            return self.tc_chirho.fail_with_chirho(problem_chirho);
        }
        let level_chirho = self.level_chirho().push_chirho();
        let found_chirho = self.nest_implic_chirho(
            &EvBindsVarChirho::new_chirho(),
            level_chirho,
            |tcs_chirho| {
                let mut found_chirho: Vec<SubstChirho> = Vec::new();
                for proposal_chirho in proposals_chirho {
                    for ty_chirho in &proposal_chirho.cd_types_chirho {
                        if let Some(subst_chirho) =
                            tcs_chirho.try_default_chirho(var_chirho, *ty_chirho, group_chirho)?
                        {
                            found_chirho.push(subst_chirho);
                            break;
                        }
                    }
                }
                Ok(found_chirho)
            },
        )?;
        let Some((subst_chirho, others_chirho)) = found_chirho.split_first() else {
            return Ok(false);
        };
        let Some(chosen_chirho) = subst_chirho.lookup_ty_var_chirho(var_chirho) else {
            return Ok(false);
        };
        let agrees_chirho = |other_chirho: &SubstChirho| {
            other_chirho
                .lookup_ty_var_chirho(var_chirho)
                .is_some_and(|ty_chirho| eq_type_chirho(chosen_chirho, ty_chirho))
        };
        if !others_chirho.iter().all(agrees_chirho) {
            return Ok(false);
        }
        // `applyDefaultSubst`: the variables of its kind as well.
        for deep_chirho in
            close_over_kinds_chirho(&TyVarSetChirho::from([var_chirho].as_slice())).iter_chirho()
        {
            if deep_chirho.is_meta_ty_var_chirho()
                && deep_chirho.solution_chirho().is_none()
                && let Some(ty_chirho) = subst_chirho.lookup_ty_var_chirho(deep_chirho)
            {
                self.unify_ty_var_chirho(deep_chirho, ty_chirho);
            }
        }
        self.warn_defaulting_chirho(var_chirho, chosen_chirho, group_chirho);
        Ok(true)
    }

    /// `tryDefaultGroup`.
    fn try_default_chirho(
        self,
        var_chirho: TyVarChirho,
        ty_chirho: TypeChirho,
        group_chirho: &[CtChirho],
    ) -> TcResultChirho<Option<SubstChirho>> {
        let Some(subst_chirho) =
            tc_match_ty_kis_chirho(&mk_ty_var_tys_chirho(&[var_chirho]), &[ty_chirho])
        else {
            return Ok(None);
        };
        let loc_chirho = CtLocChirho::given_chirho(
            self.level_chirho(),
            &SkolemInfoAnonChirho::UnkSkolChirho,
            &self.tc_chirho.ct_loc_env_chirho(),
        );
        let cts_chirho = group_chirho
            .iter()
            .filter_map(|ct_chirho| match ct_chirho.evidence_chirho() {
                CtEvidenceChirho::CtWantedChirho(wanted_chirho) => Some(self.new_wanted_nc_chirho(
                    &loc_chirho,
                    &wanted_chirho.ctev_rewriters_chirho,
                    subst_chirho.subst_ty_unchecked_chirho(wanted_chirho.ctev_pred_chirho),
                )),
                CtEvidenceChirho::CtGivenChirho(_) => None,
            })
            .map(CtChirho::CNonCanonicalChirho)
            .collect();
        let residual_chirho = self.solve_simple_wanteds_chirho(cts_chirho)?;
        Ok(residual_chirho.is_empty_chirho().then_some(subst_chirho))
    }

    /// `warnDefaulting`, of `-Wtype-defaults`.
    fn warn_defaulting_chirho(
        self,
        var_chirho: TyVarChirho,
        ty_chirho: TypeChirho,
        group_chirho: &[CtChirho],
    ) {
        let preds_chirho = group_chirho
            .iter()
            .filter(|ct_chirho| {
                !matches!(
                    &**ct_chirho.evidence_chirho().origin_chirho(),
                    CtOriginChirho::WantedSuperclassOriginChirho(..)
                )
            })
            .map(CtChirho::pred_chirho)
            .collect();
        self.tc_chirho.set_ct_loc_chirho(
            group_chirho[0].evidence_chirho().loc_chirho(),
            |tc_chirho| {
                tc_chirho.add_warning_chirho(TcRnMessageChirho::WarnDefaultingChirho(
                    preds_chirho,
                    Some(var_chirho),
                    ty_chirho,
                ));
            },
        );
    }
}

/// `find_unary`: a class with one visible argument, which is a variable to be found out.
fn unary_pred_chirho(pred_chirho: PredTypeChirho) -> Option<(TyVarChirho, ClassChirho)> {
    let (class_chirho, args_chirho) = get_class_pred_tys_maybe_chirho(pred_chirho)?;
    let [ty_chirho] =
        filter_out_invisible_types_chirho(class_chirho.class_ty_con_chirho(), args_chirho)[..]
    else {
        return None;
    };
    let var_chirho = get_ty_var_maybe_chirho(ty_chirho)
        .filter(|var_chirho| var_chirho.is_meta_ty_var_chirho())?;
    Some((var_chirho, class_chirho))
}

/// The names of classes, by the module they are declared in.
const CLASSES_CHIRHO: &[(&str, &[&str])] = &[
    ("GHC.Internal.Classes", &["Eq", "Ord"]),
    ("GHC.Internal.Enum", &["Enum", "Bounded"]),
    ("GHC.Internal.Ix", &["Ix"]),
    ("GHC.Internal.Show", &["Show"]),
    ("GHC.Internal.Read", &["Read"]),
    ("GHC.Internal.Num", &["Num"]),
    (
        "GHC.Internal.Real",
        &["Real", "Integral", "Fractional", "RealFrac"],
    ),
    ("GHC.Internal.Float", &["Floating", "RealFloat"]),
    (
        "GHC.Internal.Base",
        &[
            "Functor",
            "Monad",
            "MonadPlus",
            "Semigroup",
            "Monoid",
            "Applicative",
            "Alternative",
        ],
    ),
    ("GHC.Internal.Control.Monad.Fail", &["MonadFail"]),
    ("GHC.Internal.Data.String", &["IsString"]),
    ("GHC.Internal.Data.Foldable", &["Foldable"]),
    ("GHC.Internal.Data.Traversable", &["Traversable"]),
];

/// The name of one of the classes above.
fn standard_name_chirho(text_chirho: &str) -> NameChirho {
    let module_chirho = CLASSES_CHIRHO
        .iter()
        .find(|(_, classes_chirho)| classes_chirho.contains(&text_chirho))
        .map(|(module_chirho, _)| *module_chirho);
    external_name_chirho(
        ModuleChirho::new_chirho(
            INTERNAL_UNIT_CHIRHO,
            module_chirho.expect("a class of the table"),
        ),
        OccNameChirho::new_chirho(NameSpaceChirho::TcClsNameChirho, text_chirho),
    )
}

fn is_one_of_chirho(class_chirho: ClassChirho, names_chirho: &[&str]) -> bool {
    names_chirho
        .iter()
        .any(|name_chirho| class_chirho.name_chirho() == standard_name_chirho(name_chirho))
}

/// `standardClassKeys`. GHC has the classes of the package `random` there too, by names that
/// nothing has any more.
fn is_standard_chirho(class_chirho: ClassChirho) -> bool {
    CLASSES_CHIRHO
        .iter()
        .any(|(_, names_chirho)| is_one_of_chirho(class_chirho, names_chirho))
}

/// `isInteractiveClass`.
pub(super) fn is_interactive_class_chirho(
    overloaded_strings_chirho: bool,
    class_chirho: ClassChirho,
) -> bool {
    const NUMERIC_CHIRHO: &[&str] = &[
        "Num",
        "Real",
        "Integral",
        "Fractional",
        "Floating",
        "RealFrac",
        "RealFloat",
    ];
    const INTERACTIVE_CHIRHO: &[&str] = &["Show", "Eq", "Ord", "Foldable", "Traversable"];
    is_one_of_chirho(class_chirho, NUMERIC_CHIRHO)
        || is_one_of_chirho(class_chirho, INTERACTIVE_CHIRHO)
        || (overloaded_strings_chirho && is_one_of_chirho(class_chirho, &["IsString"]))
}

impl TcMChirho<'_> {
    /// `tcGetDefaultTys`: the declared defaults over the built-in ones, by the name of the
    /// class.
    pub fn default_tys_chirho(self) -> Vec<ClassDefaultsChirho> {
        let declared_chirho = &self.gbl_chirho.tcg_default_chirho;
        if self.gbl_chirho.tcg_mod_chirho.unit_chirho == UnitIdChirho(INTERNAL_UNIT_CHIRHO.into()) {
            return declared_chirho.to_vec();
        }
        let integer_chirho = ty_con_ty_chirho(TyConKeyChirho::IntegerKeyChirho);
        let double_chirho = ty_con_ty_chirho(TyConKeyChirho::DoubleKeyChirho);
        let unit_chirho = ty_con_ty_chirho(TyConKeyChirho::UnitKeyChirho);
        let mut built_in_chirho = vec![("Num", vec![integer_chirho, double_chirho])];
        if self.xopt_chirho(ExtensionChirho::ExtendedDefaultRulesChirho) {
            built_in_chirho.extend([
                (
                    "Foldable",
                    vec![ty_con_ty_chirho(TyConKeyChirho::ListKeyChirho)],
                ),
                ("Show", vec![unit_chirho, integer_chirho, double_chirho]),
                ("Eq", vec![unit_chirho, integer_chirho, double_chirho]),
            ]);
        }
        if self.xopt_chirho(ExtensionChirho::OverloadedStringsChirho) {
            built_in_chirho.push((
                "IsString",
                vec![ty_con_ty_chirho(TyConKeyChirho::StringKeyChirho)],
            ));
        }
        let mut all_defaults_chirho: Vec<ClassDefaultsChirho> = built_in_chirho
            .into_iter()
            .map(|(class_chirho, cd_types_chirho)| ClassDefaultsChirho {
                cd_class_chirho: standard_name_chirho(class_chirho),
                cd_types_chirho,
            })
            .filter(|built_in_chirho| {
                declared_chirho
                    .iter()
                    .all(|default| default.cd_class_chirho != built_in_chirho.cd_class_chirho)
            })
            .collect();
        all_defaults_chirho.extend(declared_chirho.iter().cloned());
        all_defaults_chirho
    }
}
