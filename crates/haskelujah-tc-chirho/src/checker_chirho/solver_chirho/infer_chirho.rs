// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The type of a binding without a signature: which variables and constraints it is
//! generalised over. `simplifyInfer` of `compiler/GHC/Tc/Solver.hs`.
//!
//! GHC does not generalise over the coercion variables that types mention, nor over the type
//! variables of their kinds. Types here mention none.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::default_chirho::is_interactive_class_chirho;
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtLocChirho, CtOriginChirho, EvBindsVarChirho, EvVarChirho, HasGivenEqsChirho,
    ImplicationChirho, TcEvBindsChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::instance_chirho::close_wrt_fun_deps_chirho;
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho, TcRnMessageChirho};
use crate::checker_chirho::things_chirho::{
    PredChirho, box_eq_pred_chirho, classify_pred_type_chirho, could_be_ip_like_chirho,
    is_ip_class_chirho, mk_class_pred_chirho, mk_minimal_by_scs_chirho,
};
use crate::checker_chirho::types_chirho::{
    InvisTvBinderChirho, PredTypeChirho, SkolemInfoAnonChirho, SkolemInfoChirho, TcLevelChirho,
    TyVarChirho, TyVarSetChirho, TypeChirho, get_ty_var_maybe_chirho, mk_invis_fun_tys_chirho,
    mk_ty_var_ty_chirho, mk_ty_var_tys_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_types_chirho,
};
use crate::checker_chirho::utils_chirho::{
    CandidatesQTvsChirho, DefaultingChirho, NonStandardDefaultingChirho,
};
use crate::checker_chirho::zonk_chirho::{
    zonk_tc_ty_var_chirho, zonk_tc_type_chirho, zonk_tc_types_chirho, zonk_wc_chirho,
};

/// `InferMode`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InferModeChirho {
    /// The monomorphism restriction applies: quantify over no constraint.
    ApplyMRChirho,
    /// In GHCi, with the restriction off: not over the constraints that defaulting is for.
    EagerDefaultingChirho,
    NoRestrictionsChirho,
}

/// `TcIdSigInst`: a signature with new variables, without the signature itself.
#[derive(Clone, Debug)]
pub struct TcIdSigInstChirho {
    pub sig_inst_skols_chirho: Vec<(NameChirho, InvisTvBinderChirho)>,
    pub sig_inst_theta_chirho: Vec<PredTypeChirho>,
    pub sig_inst_tau_chirho: TypeChirho,
    /// The named wildcards of a partial signature.
    pub sig_inst_wcs_chirho: Vec<(NameChirho, TyVarChirho)>,
    /// The variable for the wildcard among its constraints, if it has one.
    pub sig_inst_wcx_chirho: Option<TypeChirho>,
}

/// What `simplifyInfer` gives.
#[derive(Clone, Debug)]
pub struct InferredChirho {
    /// The variables to quantify over, skolems by now.
    pub qtvs_chirho: Vec<TyVarChirho>,
    /// The dictionaries to abstract over.
    pub givens_chirho: Vec<EvVarChirho>,
    pub binds_chirho: TcEvBindsChirho,
    /// There is a definite error in the right-hand sides.
    pub insoluble_chirho: bool,
}

/// What the bindings are, to every step of the inference.
#[derive(Clone, Copy)]
struct GroupChirho<'e> {
    top_level_chirho: bool,
    rhs_level_chirho: TcLevelChirho,
    mode_chirho: InferModeChirho,
    /// Partial signatures only.
    psigs_chirho: &'e [TcIdSigInstChirho],
    name_taus_chirho: &'e [(NameChirho, TypeChirho)],
}

/// What `getSeedTys` gives.
struct SeedsChirho {
    psig_qtvs_chirho: Vec<TyVarChirho>,
    psig_theta_chirho: Vec<PredTypeChirho>,
    taus_chirho: Vec<TypeChirho>,
}

impl TcMChirho<'_> {
    /// `simplifyInfer`. `psigs` are the partial signatures among those of the bindings.
    pub fn simplify_infer_chirho(
        self,
        top_level_chirho: bool,
        rhs_level_chirho: TcLevelChirho,
        mode_chirho: InferModeChirho,
        psigs_chirho: &[TcIdSigInstChirho],
        name_taus_chirho: &[(NameChirho, TypeChirho)],
        mut wanted_chirho: WantedConstraintsChirho,
    ) -> TcResultChirho<InferredChirho> {
        let group_chirho = GroupChirho {
            top_level_chirho,
            rhs_level_chirho,
            mode_chirho,
            psigs_chirho,
            name_taus_chirho,
        };
        let psig_theta_chirho: Vec<PredTypeChirho> = psigs_chirho
            .iter()
            .flat_map(|sig_chirho| sig_chirho.sig_inst_theta_chirho.iter().copied())
            .collect();
        if wanted_chirho.is_empty_chirho() {
            let mut types_chirho: Vec<TypeChirho> = psigs_chirho
                .iter()
                .flat_map(|sig_chirho| &sig_chirho.sig_inst_skols_chirho)
                .map(|(_, binder_chirho)| mk_ty_var_ty_chirho(binder_chirho.var_chirho))
                .collect();
            types_chirho.extend(psig_theta_chirho);
            types_chirho.extend(name_taus_chirho.iter().map(|(_, tau_chirho)| *tau_chirho));
            let candidates_chirho = self.candidate_q_ty_vars_of_types_chirho(&types_chirho)?;
            let info_chirho = SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::InferSkolChirho(
                name_taus_chirho.to_vec(),
            ));
            let qtvs_chirho = self.quantify_ty_vars_chirho(
                info_chirho,
                NonStandardDefaultingChirho::DefaultNonStandardTyVarsChirho,
                &candidates_chirho,
            );
            return Ok(InferredChirho {
                qtvs_chirho,
                givens_chirho: Vec::new(),
                binds_chirho: TcEvBindsChirho::empty_chirho(),
                insoluble_chirho: false,
            });
        }
        let ev_binds_chirho = EvBindsVarChirho::new_chirho();
        // Note [Add signature contexts as wanteds].
        let mut all_wanted_chirho = WantedConstraintsChirho::simple_chirho(
            self.new_wanteds_chirho(&CtOriginChirho::AnnOriginChirho, &psig_theta_chirho),
        );
        all_wanted_chirho.append_chirho(wanted_chirho);
        wanted_chirho = self.run_tcs_with_chirho(&ev_binds_chirho, |tcs_chirho| {
            tcs_chirho.set_level_chirho(rhs_level_chirho, |tcs_chirho| {
                tcs_chirho.solve_wanteds_chirho(all_wanted_chirho)
            })
        })?;
        zonk_wc_chirho(&mut wanted_chirho);
        let insoluble_chirho = wanted_chirho.is_insoluble_chirho();
        // Note [Quantification with errors].
        let nothing_chirho = WantedConstraintsChirho::default();
        let info_chirho = SkolemInfoChirho::open_chirho();
        let (qtvs_chirho, theta_chirho) = self.decide_quantification_chirho(
            group_chirho,
            info_chirho,
            if insoluble_chirho {
                &nothing_chirho
            } else {
                &wanted_chirho
            },
        )?;
        let givens_chirho = self.new_ev_vars_chirho(&theta_chirho);
        let anon_chirho = info_chirho.tell_chirho(SkolemInfoAnonChirho::InferSkolChirho(
            name_taus_chirho
                .iter()
                .map(|(name_chirho, tau_chirho)| {
                    (
                        *name_chirho,
                        mk_invis_fun_tys_chirho(&theta_chirho, *tau_chirho),
                    )
                })
                .collect(),
        ));
        // `emitResidualConstraints`.
        if !wanted_chirho.is_empty_chirho() {
            self.emit_implication_chirho(ImplicationChirho {
                ic_skols_chirho: qtvs_chirho.clone(),
                ic_given_chirho: givens_chirho.clone(),
                ic_wanted_chirho: wanted_chirho,
                ic_given_eqs_chirho: HasGivenEqsChirho::MaybeGivenEqsChirho,
                ..self.new_implication_chirho(
                    rhs_level_chirho,
                    anon_chirho,
                    ev_binds_chirho.clone(),
                )
            });
        }
        Ok(InferredChirho {
            qtvs_chirho,
            givens_chirho,
            binds_chirho: TcEvBindsChirho::TcEvBindsChirho(ev_binds_chirho),
            insoluble_chirho,
        })
    }

    /// `decideQuantification`, after Note [Deciding quantification].
    fn decide_quantification_chirho(
        self,
        group_chirho: GroupChirho<'_>,
        info_chirho: SkolemInfoChirho,
        wanted_chirho: &WantedConstraintsChirho,
    ) -> TcResultChirho<(Vec<TyVarChirho>, Vec<PredTypeChirho>)> {
        let candidates_chirho = self.decide_and_promote_chirho(group_chirho, wanted_chirho);
        let candidates_chirho =
            self.default_and_simplify_chirho(group_chirho.rhs_level_chirho, candidates_chirho)?;
        let qtvs_chirho =
            self.decide_quantified_ty_vars_chirho(group_chirho, info_chirho, &candidates_chirho)?;
        let candidates_chirho = zonk_tc_types_chirho(&candidates_chirho);
        let inferred_chirho = pick_quantifiable_preds_chirho(
            &TyVarSetChirho::from(qtvs_chirho.as_slice()),
            &candidates_chirho,
        );
        if group_chirho.psigs_chirho.is_empty() {
            return Ok((qtvs_chirho, inferred_chirho));
        }
        let annotated_chirho = minimal_chirho(&get_seeds_chirho(group_chirho).psig_theta_chirho);
        // Note [Quantification and partial signatures].
        let extra_chirho = group_chirho
            .psigs_chirho
            .iter()
            .all(|sig_chirho| sig_chirho.sig_inst_wcx_chirho.is_some());
        let mut theta_chirho = annotated_chirho;
        if extra_chirho {
            let more_chirho = self.find_inferred_diff_chirho(&theta_chirho, inferred_chirho)?;
            theta_chirho.extend(more_chirho);
        }
        Ok((qtvs_chirho, theta_chirho))
    }

    /// `findInferredDiff`: what is inferred and does not follow from the signature.
    fn find_inferred_diff_chirho(
        self,
        annotated_chirho: &[PredTypeChirho],
        inferred_chirho: Vec<PredTypeChirho>,
    ) -> TcResultChirho<Vec<PredTypeChirho>> {
        if annotated_chirho.is_empty() {
            return Ok(inferred_chirho);
        }
        let (_, residual_chirho) = self.push_level_chirho(|tc_chirho| {
            let givens_chirho = tc_chirho.new_ev_vars_chirho(annotated_chirho);
            let wanteds_chirho =
                tc_chirho.new_wanteds_chirho(&CtOriginChirho::AnnOriginChirho, &inferred_chirho);
            let loc_chirho = CtLocChirho::given_chirho(
                TcLevelChirho::TOP_CHIRHO,
                &SkolemInfoAnonChirho::UnkSkolChirho,
                &tc_chirho.ct_loc_env_chirho(),
            );
            tc_chirho
                .run_tcs_chirho(|tcs_chirho| {
                    tcs_chirho.solve_simple_givens_chirho(CtChirho::givens_chirho(
                        &loc_chirho,
                        &givens_chirho,
                    ))?;
                    tcs_chirho.solve_simple_wanteds_chirho(
                        wanteds_chirho
                            .into_iter()
                            .map(CtChirho::CNonCanonicalChirho)
                            .collect(),
                    )
                })
                .0
        })?;
        Ok(residual_chirho
            .wc_simple_chirho
            .iter()
            .map(|ct_chirho| boxed_pred_chirho(ct_chirho.pred_chirho()))
            .collect())
    }

    /// `decideAndPromoteTyVars`: the variables that stay monomorphic go to the outer level;
    /// the constraints that may be quantified over are left.
    fn decide_and_promote_chirho(
        self,
        group_chirho: GroupChirho<'_>,
        wanted_chirho: &WantedConstraintsChirho,
    ) -> Vec<PredTypeChirho> {
        let seeds_chirho = get_seeds_chirho(group_chirho);
        let (cts_chirho, fixed_chirho) = wanted_chirho.approximate_chirho(false);
        let can_quantify_chirho: Vec<PredTypeChirho> =
            cts_chirho.iter().map(CtChirho::pred_chirho).collect();
        let (post_mr_chirho, restricted_chirho) =
            self.apply_mr_chirho(group_chirho.mode_chirho, can_quantify_chirho.clone());

        // Note [decideAndPromoteTyVars].
        let is_outer_chirho = |var_chirho: &TyVarChirho| {
            var_chirho.is_tc_ty_var_chirho()
                && group_chirho
                    .rhs_level_chirho
                    .strictly_deeper_than_chirho(var_chirho.level_chirho())
        };
        let mut without_mr_chirho: TyVarSetChirho =
            ty_co_vars_of_types_chirho(&can_quantify_chirho)
                .iter_chirho()
                .chain(fixed_chirho.iter_chirho())
                .filter(is_outer_chirho)
                .collect();
        if !group_chirho.top_level_chirho {
            without_mr_chirho.union_chirho(&fixed_chirho);
        }
        let mut with_mr_chirho = without_mr_chirho.clone();
        with_mr_chirho.union_chirho(&ty_co_vars_of_types_chirho(&restricted_chirho));

        let determined_chirho = |vars_chirho: &TyVarSetChirho, preds_chirho: &[PredTypeChirho]| {
            let mut closed_chirho = close_wrt_fun_deps_chirho(preds_chirho, vars_chirho);
            for var_chirho in &seeds_chirho.psig_qtvs_chirho {
                closed_chirho.remove_chirho(*var_chirho);
            }
            closed_chirho
        };
        let with_mr_det_chirho = determined_chirho(&with_mr_chirho, &post_mr_chirho);
        let without_mr_det_chirho = determined_chirho(&without_mr_chirho, &can_quantify_chirho);
        if group_chirho.mode_chirho == InferModeChirho::ApplyMRChirho
            && !with_mr_det_chirho.is_subset_chirho(&without_mr_det_chirho)
        {
            // `-Wmonomorphism-restriction`.
            self.add_warning_chirho(TcRnMessageChirho::MonomorphicBindingsChirho(
                group_chirho
                    .name_taus_chirho
                    .iter()
                    .map(|(name_chirho, _)| *name_chirho)
                    .collect(),
            ));
        }
        self.promote_ty_var_set_chirho(&with_mr_det_chirho);
        if !group_chirho.top_level_chirho {
            return post_mr_chirho;
        }
        // At the top level the defaulting of a variable that became monomorphic only through
        // a functional dependency can still make the constraint come out.
        let mut newly_mono_chirho = with_mr_det_chirho;
        newly_mono_chirho.minus_chirho(&with_mr_chirho);
        post_mr_chirho
            .into_iter()
            .filter(|pred_chirho| !pred_mentions_chirho(&newly_mono_chirho, *pred_chirho))
            .collect()
    }

    /// `applyMR`: the constraints that may still be quantified over, and the others.
    fn apply_mr_chirho(
        self,
        mode_chirho: InferModeChirho,
        candidates_chirho: Vec<PredTypeChirho>,
    ) -> (Vec<PredTypeChirho>, Vec<PredTypeChirho>) {
        match mode_chirho {
            InferModeChirho::NoRestrictionsChirho => (candidates_chirho, Vec::new()),
            InferModeChirho::ApplyMRChirho => (Vec::new(), candidates_chirho),
            InferModeChirho::EagerDefaultingChirho => {
                let strings_chirho = self.xopt_chirho(ExtensionChirho::OverloadedStringsChirho);
                candidates_chirho.into_iter().partition(|pred_chirho| {
                    match classify_pred_type_chirho(*pred_chirho) {
                        PredChirho::ClassPredChirho(class_chirho, _) => {
                            !is_interactive_class_chirho(strings_chirho, class_chirho)
                        }
                        _ => true,
                    }
                })
            }
        }
    }

    /// `defaultTyVarsAndSimplify`.
    fn default_and_simplify_chirho(
        self,
        rhs_level_chirho: TcLevelChirho,
        candidates_chirho: Vec<PredTypeChirho>,
    ) -> TcResultChirho<Vec<PredTypeChirho>> {
        let CandidatesQTvsChirho {
            dv_kvs_chirho,
            dv_tvs_chirho,
        } = self.candidate_q_ty_vars_of_types_chirho(&candidates_chirho)?;
        let default_tv_chirho = DefaultingChirho::NonStandardDefaultingChirho(
            NonStandardDefaultingChirho::DefaultNonStandardTyVarsChirho,
        );
        let default_kv_chirho = if self.xopt_chirho(ExtensionChirho::PolyKindsChirho) {
            default_tv_chirho
        } else {
            DefaultingChirho::DefaultKindVarsChirho
        };
        for var_chirho in dv_kvs_chirho.elems_chirho() {
            self.default_ty_var_chirho(default_kv_chirho, *var_chirho);
        }
        for var_chirho in dv_tvs_chirho.elems_chirho() {
            if !dv_kvs_chirho.contains_chirho(*var_chirho) {
                self.default_ty_var_chirho(default_tv_chirho, *var_chirho);
            }
        }
        if candidates_chirho.is_empty() {
            return Ok(candidates_chirho);
        }
        let clones_chirho =
            self.new_wanteds_chirho(&CtOriginChirho::DefaultOriginChirho, &candidates_chirho);
        let residual_chirho = self.set_level_chirho(rhs_level_chirho, |tc_chirho| {
            tc_chirho.simplify_wanteds_chirho(clones_chirho)
        })?;
        Ok(residual_chirho
            .wc_simple_chirho
            .iter()
            .map(CtChirho::pred_chirho)
            .collect())
    }

    /// `decideQuantifiedTyVars`.
    fn decide_quantified_ty_vars_chirho(
        self,
        group_chirho: GroupChirho<'_>,
        info_chirho: SkolemInfoChirho,
        candidates_chirho: &[PredTypeChirho],
    ) -> TcResultChirho<Vec<TyVarChirho>> {
        let seeds_chirho = get_seeds_chirho(group_chirho);
        let mut types_chirho = mk_ty_var_tys_chirho(&seeds_chirho.psig_qtvs_chirho);
        types_chirho.extend(&seeds_chirho.psig_theta_chirho);
        let mut seed_vars_chirho = ty_co_vars_of_types_chirho(&types_chirho);
        seed_vars_chirho.union_chirho(&ty_co_vars_of_types_chirho(&seeds_chirho.taus_chirho));
        let grown_chirho = grow_theta_ty_vars_chirho(candidates_chirho, seed_vars_chirho);
        // The order of the types is that of the quantified variables: Note [Promote
        // annotated type variables] and Note [Inferring kinds for type variables].
        types_chirho.extend(candidates_chirho);
        types_chirho.extend(&seeds_chirho.taus_chirho);
        let mut found_chirho = self.candidate_q_ty_vars_of_types_chirho(&types_chirho)?;
        found_chirho.retain_chirho(|var_chirho| grown_chirho.contains_chirho(var_chirho));
        Ok(self.quantify_ty_vars_chirho(
            info_chirho,
            NonStandardDefaultingChirho::DefaultNonStandardTyVarsChirho,
            &found_chirho,
        ))
    }
}

/// `getSeedTys`.
fn get_seeds_chirho(group_chirho: GroupChirho<'_>) -> SeedsChirho {
    let sigs_chirho = || group_chirho.psigs_chirho.iter();
    SeedsChirho {
        psig_qtvs_chirho: sigs_chirho()
            .flat_map(|sig_chirho| &sig_chirho.sig_inst_skols_chirho)
            .filter_map(|(_, binder_chirho)| {
                get_ty_var_maybe_chirho(zonk_tc_ty_var_chirho(binder_chirho.var_chirho))
            })
            .collect(),
        psig_theta_chirho: sigs_chirho()
            .flat_map(|sig_chirho| &sig_chirho.sig_inst_theta_chirho)
            .map(|pred_chirho| zonk_tc_type_chirho(*pred_chirho))
            .collect(),
        taus_chirho: group_chirho
            .name_taus_chirho
            .iter()
            .map(|(_, tau_chirho)| zonk_tc_type_chirho(*tau_chirho))
            .collect(),
    }
}

/// `predMentions`.
fn pred_mentions_chirho(vars_chirho: &TyVarSetChirho, pred_chirho: PredTypeChirho) -> bool {
    ty_co_vars_of_type_chirho(pred_chirho).intersects_chirho(vars_chirho)
}

fn minimal_chirho(theta_chirho: &[PredTypeChirho]) -> Vec<PredTypeChirho> {
    mk_minimal_by_scs_chirho(|pred_chirho: &PredTypeChirho| *pred_chirho, theta_chirho)
}

/// An equality as the class constraint that a signature has for it.
fn boxed_pred_chirho(pred_chirho: PredTypeChirho) -> PredTypeChirho {
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) => {
            match box_eq_pred_chirho(rel_chirho, left_chirho, right_chirho) {
                Some((class_chirho, args_chirho)) => {
                    mk_class_pred_chirho(class_chirho, &args_chirho)
                }
                None => pred_chirho,
            }
        }
        _ => pred_chirho,
    }
}

/// `pickQuantifiablePreds`, after Note [Constraints we do not quantify over].
fn pick_quantifiable_preds_chirho(
    qtvs_chirho: &TyVarSetChirho,
    theta_chirho: &[PredTypeChirho],
) -> Vec<PredTypeChirho> {
    let picked_chirho: Vec<PredTypeChirho> = theta_chirho
        .iter()
        .filter_map(|pred_chirho| {
            let mentions_chirho = pred_mentions_chirho(qtvs_chirho, *pred_chirho);
            match classify_pred_type_chirho(*pred_chirho) {
                PredChirho::ClassPredChirho(class_chirho, _)
                    if is_ip_class_chirho(class_chirho) =>
                {
                    Some(*pred_chirho)
                }
                PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho)
                    if mentions_chirho =>
                {
                    box_eq_pred_chirho(rel_chirho, left_chirho, right_chirho).map(
                        |(class_chirho, args_chirho)| {
                            mk_class_pred_chirho(class_chirho, &args_chirho)
                        },
                    )
                }
                _ => mentions_chirho.then_some(*pred_chirho),
            }
        })
        .collect();
    minimal_chirho(&picked_chirho)
}

/// `growThetaTyVars`: these variables and those that share a constraint with one of them,
/// over and over. An implicit parameter's always count.
pub fn grow_theta_ty_vars_chirho(
    theta_chirho: &[PredTypeChirho],
    mut vars_chirho: TyVarSetChirho,
) -> TyVarSetChirho {
    let mut others_chirho: Vec<TyVarSetChirho> = Vec::new();
    for pred_chirho in theta_chirho {
        let free_chirho = ty_co_vars_of_type_chirho(*pred_chirho);
        if could_be_ip_like_chirho(*pred_chirho) {
            vars_chirho.union_chirho(&free_chirho);
        } else {
            others_chirho.push(free_chirho);
        }
    }
    loop {
        let before_chirho = others_chirho.len();
        others_chirho.retain(|free_chirho| {
            let touches_chirho = free_chirho.intersects_chirho(&vars_chirho);
            if touches_chirho {
                vars_chirho.union_chirho(free_chirho);
            }
            !touches_chirho
        });
        if others_chirho.len() == before_chirho {
            return vars_chirho;
        }
    }
}
