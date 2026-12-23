// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Whether a given may solve a wanted, now or once more is known, and which instance does:
//! `matchClassInst` and `matchLocalInst` of `compiler/GHC/Tc/Solver/Dict.hs`, and
//! `mightEqualLater` of `compiler/GHC/Tc/Utils/Unify.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;

use crate::checker_chirho::constraint_chirho::{
    CtEvidenceChirho, CtLocChirho, EvExprChirho, EvVarChirho,
};
use crate::checker_chirho::environment_chirho::{
    MaybeApartReasonChirho, UnifyResultChirho, rule_match_ty_ki_chirho, tc_unify_tys_fg_chirho,
};
use crate::checker_chirho::instance_chirho::{
    ClsInstResultChirho, InstanceWhatChirho, OneInstChirho,
};
use crate::checker_chirho::monad_chirho::TcRnMessageChirho;
use crate::checker_chirho::solver_chirho::inert_chirho::{
    InertSetChirho, prohibited_super_class_solve_chirho,
};
use crate::checker_chirho::solver_chirho::monad_chirho::TcSChirho;
use crate::checker_chirho::things_chirho::{
    ClassChirho, is_c_tuple_class_chirho, mk_class_pred_chirho, trans_super_classes_chirho,
};
use crate::checker_chirho::types_chirho::{
    MetaInfoChirho, PredTypeChirho, SubstChirho, TyVarChirho, TyVarSetChirho, TypeChirho,
    any_free_vars_of_type_chirho, eq_type_chirho, get_ty_var_maybe_chirho,
};
use crate::checker_chirho::utils_chirho::{TyEqCheckerChirho, TyEqFlagsChirho};

/// `InstDFun`: a quantified given, at the types it is used at, and what it asks for.
struct LocalInstChirho {
    dfun_chirho: EvVarChirho,
    types_chirho: Vec<TypeChirho>,
    theta_chirho: Vec<PredTypeChirho>,
}

impl TcSChirho<'_> {
    /// `matchClassInst`: with quantified givens first, then instances.
    pub fn match_class_inst_chirho(
        self,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        loc_chirho: &CtLocChirho,
    ) -> ClsInstResultChirho {
        let pred_chirho = mk_class_pred_chirho(class_chirho, args_chirho);
        let delay_chirho = !self
            .tc_chirho
            .xopt_chirho(ExtensionChirho::IncoherentInstancesChirho)
            && !is_c_tuple_class_chirho(class_chirho)
            && self.has_matchable_given_dicts_chirho(loc_chirho, class_chirho, pred_chirho);
        if delay_chirho {
            // Note [Instance and Given overlap].
            return ClsInstResultChirho::NotSureChirho;
        }
        match self.match_local_inst_chirho(pred_chirho, loc_chirho) {
            ClsInstResultChirho::NoInstanceChirho => {
                let result_chirho = self.tc_chirho.match_global_inst_chirho(
                    self.mode_chirho().skip_overlappable_chirho,
                    class_chirho,
                    args_chirho,
                    Some(loc_chirho),
                );
                if let ClsInstResultChirho::OneInstChirho(found_chirho) = &result_chirho {
                    self.warn_custom_instance_chirho(
                        found_chirho.cir_what_chirho,
                        class_chirho,
                        args_chirho,
                        loc_chirho,
                    );
                }
                result_chirho
            }
            local_chirho => local_chirho,
        }
    }

    /// `noMatchableGivenDicts`, negated.
    fn has_matchable_given_dicts_chirho(
        self,
        loc_chirho: &CtLocChirho,
        class_chirho: ClassChirho,
        pred_chirho: PredTypeChirho,
    ) -> bool {
        self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .inert_dicts_chirho
                .of_con_chirho(class_chirho.class_ty_con_chirho())
                .any(|dict_chirho| match &dict_chirho.di_ev_chirho {
                    CtEvidenceChirho::CtGivenChirho(given_chirho) => self
                        .might_equal_later_chirho(
                            inerts_chirho,
                            (given_chirho.ctev_pred_chirho, &given_chirho.ctev_loc_chirho),
                            (pred_chirho, loc_chirho),
                        )
                        .is_some(),
                    CtEvidenceChirho::CtWantedChirho(_) => false,
                })
        })
    }

    /// `warn_custom_warn_instance`: an instance with a warning, used outside its module.
    fn warn_custom_instance_chirho(
        self,
        what_chirho: InstanceWhatChirho,
        class_chirho: ClassChirho,
        args_chirho: &[TypeChirho],
        loc_chirho: &CtLocChirho,
    ) {
        if let InstanceWhatChirho::TopLevInstanceChirho {
            iw_dfun_id_chirho,
            iw_warn_chirho: Some(warning_chirho),
            ..
        } = what_chirho
            && !iw_dfun_id_chirho
                .name_chirho()
                .is_local_or_from_chirho(self.tc_chirho.gbl_chirho.tcg_mod_chirho)
        {
            self.tc_chirho.set_ct_loc_chirho(loc_chirho, |tc_chirho| {
                tc_chirho.add_warning_chirho(TcRnMessageChirho::InstanceWarningChirho(
                    class_chirho,
                    args_chirho.to_vec(),
                    warning_chirho,
                ));
            });
        }
    }

    /// `matchLocalInst`: the quantified given that asks for least, if there is one.
    pub fn match_local_inst_chirho(
        self,
        body_chirho: PredTypeChirho,
        loc_chirho: &CtLocChirho,
    ) -> ClsInstResultChirho {
        let (matches_chirho, unifiers_chirho) = self.with_inerts_chirho(|inerts_chirho| {
            let mut matches_chirho = Vec::new();
            let mut unifiers_chirho = Vec::new();
            for instance_chirho in inerts_chirho.inert_cans_chirho.inert_qcis_chirho.iter() {
                let CtEvidenceChirho::CtGivenChirho(given_chirho) = &instance_chirho.qci_ev_chirho
                else {
                    continue;
                };
                let vars_chirho = TyVarSetChirho::from(instance_chirho.qci_tvs_chirho.as_slice());
                let types_chirho = |subst_chirho: &SubstChirho| -> Vec<Option<TypeChirho>> {
                    instance_chirho
                        .qci_tvs_chirho
                        .iter()
                        .map(|var_chirho| subst_chirho.lookup_ty_var_chirho(*var_chirho))
                        .collect()
                };
                if let Some(subst_chirho) = rule_match_ty_ki_chirho(
                    &vars_chirho,
                    instance_chirho.qci_body_chirho,
                    body_chirho,
                ) {
                    matches_chirho
                        .push((given_chirho.ctev_evar_chirho, types_chirho(&subst_chirho)));
                } else if let Some(subst_chirho) = self.might_equal_later_chirho(
                    inerts_chirho,
                    (
                        instance_chirho.qci_body_chirho,
                        &given_chirho.ctev_loc_chirho,
                    ),
                    (body_chirho, loc_chirho),
                ) {
                    unifiers_chirho
                        .push((given_chirho.ctev_evar_chirho, types_chirho(&subst_chirho)));
                }
            }
            (matches_chirho, unifiers_chirho)
        });
        if matches_chirho.is_empty() && unifiers_chirho.is_empty() {
            return ClsInstResultChirho::NoInstanceChirho;
        }
        let instantiate_chirho =
            |found_chirho: Vec<(EvVarChirho, Vec<Option<TypeChirho>>)>| -> Vec<LocalInstChirho> {
                found_chirho
                    .into_iter()
                    .map(|(dfun_chirho, types_chirho)| {
                        let (types_chirho, theta_chirho) = self
                            .tc_chirho
                            .inst_dfun_type_chirho(dfun_chirho, &types_chirho);
                        LocalInstChirho {
                            dfun_chirho,
                            types_chirho,
                            theta_chirho,
                        }
                    })
                    .collect()
            };
        let matches_chirho = instantiate_chirho(matches_chirho);
        let unifiers_chirho = instantiate_chirho(unifiers_chirho);
        match dominating_match_chirho(matches_chirho) {
            Some(best_chirho)
                if unifiers_chirho.iter().all(|other_chirho| {
                    implied_by_scs_chirho(&best_chirho.theta_chirho, &other_chirho.theta_chirho)
                }) =>
            {
                let LocalInstChirho {
                    dfun_chirho,
                    types_chirho,
                    theta_chirho,
                } = best_chirho;
                ClsInstResultChirho::OneInstChirho(OneInstChirho {
                    cir_new_theta_chirho: theta_chirho,
                    cir_mk_ev_chirho: Box::new(move |parts_chirho| {
                        EvExprChirho::id_app_chirho(dfun_chirho, &types_chirho, parts_chirho).into()
                    }),
                    cir_canonical_chirho: true,
                    cir_what_chirho: InstanceWhatChirho::LocalInstanceChirho,
                })
            }
            _ => ClsInstResultChirho::NotSureChirho,
        }
    }

    /// `mightEqualLater`: whether the given could be the wanted once variables are solved,
    /// after Note [What might equal later?].
    pub fn might_equal_later_chirho(
        self,
        inerts_chirho: &InertSetChirho,
        (given_chirho, given_loc_chirho): (PredTypeChirho, &CtLocChirho),
        (wanted_chirho, wanted_loc_chirho): (PredTypeChirho, &CtLocChirho),
    ) -> Option<SubstChirho> {
        if prohibited_super_class_solve_chirho(given_loc_chirho, wanted_loc_chirho) {
            return None;
        }
        let bind_tv_chirho = |var_chirho: TyVarChirho, rhs_chirho: TypeChirho| {
            var_chirho.meta_chirho().is_some_and(|meta_chirho| {
                ok_shape_chirho(
                    inerts_chirho,
                    var_chirho,
                    &meta_chirho.mtv_info_chirho,
                    rhs_chirho,
                )
            }) && TyEqCheckerChirho::new_chirho(self.tc_chirho)
                .check_ty_eq_rhs_chirho(
                    &TyEqFlagsChirho::pure_lhs_meta_ty_var_chirho(var_chirho),
                    rhs_chirho,
                )
                .is_ok()
        };
        let bind_fam_chirho = |_, args_chirho: &[TypeChirho], _| {
            args_chirho.iter().any(|arg_chirho| {
                any_free_vars_of_type_chirho(
                    &mut |var_chirho| mentions_meta_chirho(inerts_chirho, var_chirho),
                    *arg_chirho,
                )
            })
        };
        match tc_unify_tys_fg_chirho(
            &bind_fam_chirho,
            &bind_tv_chirho,
            &[given_chirho],
            &[wanted_chirho],
        ) {
            UnifyResultChirho::UnifiableChirho(subst_chirho) => Some(subst_chirho),
            UnifyResultChirho::MaybeApartChirho(MaybeApartReasonChirho::InfiniteChirho, _)
            | UnifyResultChirho::SurelyApartChirho => None,
            UnifyResultChirho::MaybeApartChirho(_, subst_chirho) => Some(subst_chirho),
        }
    }
}

/// `mentions_meta_ty_var`.
fn mentions_meta_chirho(inerts_chirho: &InertSetChirho, var_chirho: TyVarChirho) -> bool {
    match var_chirho.meta_chirho() {
        Some(meta_chirho)
            if matches!(
                meta_chirho.mtv_info_chirho,
                MetaInfoChirho::CycleBreakerTvChirho
            ) =>
        {
            any_free_vars_of_type_chirho(
                &mut |inner_chirho| mentions_meta_chirho(inerts_chirho, inner_chirho),
                inerts_chirho.lookup_cycle_breaker_chirho(var_chirho),
            )
        }
        Some(_) => true,
        None => false,
    }
}

/// `ok_shape`.
fn ok_shape_chirho(
    inerts_chirho: &InertSetChirho,
    var_chirho: TyVarChirho,
    info_chirho: &MetaInfoChirho,
    rhs_chirho: TypeChirho,
) -> bool {
    if matches!(info_chirho, MetaInfoChirho::TyVarTvChirho) {
        return get_ty_var_maybe_chirho(rhs_chirho).is_some_and(|rhs_chirho| {
            rhs_chirho.meta_chirho().is_none_or(|meta_chirho| {
                matches!(meta_chirho.mtv_info_chirho, MetaInfoChirho::TyVarTvChirho)
            })
        });
    }
    mentions_meta_chirho(inerts_chirho, var_chirho)
}

/// `dominatingMatch`: the one whose context every other's implies.
fn dominating_match_chirho(mut matches_chirho: Vec<LocalInstChirho>) -> Option<LocalInstChirho> {
    let best_chirho = (0..matches_chirho.len()).find(|place_chirho| {
        matches_chirho
            .iter()
            .enumerate()
            .all(|(other_place_chirho, other_chirho)| {
                other_place_chirho == *place_chirho
                    || implied_by_scs_chirho(
                        &matches_chirho[*place_chirho].theta_chirho,
                        &other_chirho.theta_chirho,
                    )
            })
    })?;
    Some(matches_chirho.swap_remove(best_chirho))
}

/// `impliedBySCs`: every constraint of the first is one of the second or above one.
fn implied_by_scs_chirho(implied_chirho: &[PredTypeChirho], by_chirho: &[PredTypeChirho]) -> bool {
    let mut all_by_chirho = by_chirho.to_vec();
    all_by_chirho.extend(
        by_chirho
            .iter()
            .flat_map(|pred_chirho| trans_super_classes_chirho(*pred_chirho)),
    );
    implied_chirho.iter().all(|pred_chirho| {
        all_by_chirho
            .iter()
            .any(|known_chirho| eq_type_chirho(*pred_chirho, *known_chirho))
    })
}
