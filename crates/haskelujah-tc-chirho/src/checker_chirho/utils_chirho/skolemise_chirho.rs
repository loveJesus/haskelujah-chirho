// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Skolemisation of expected types and the implications that hold the skolems: the first
//! part of `compiler/GHC/Tc/Utils/Unify.hs`, with `topSkolemise` from `Instantiate.hs`, of
//! GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho};

use super::instantiate_chirho::empty_subst_for_chirho;
use super::subsumption_chirho::DeepSubsumptionChirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtOriginChirho, EvBindsVarChirho, EvVarChirho, HsWrapperChirho,
    ImplicationChirho, TcEvBindsChirho, WantedConstraintsChirho, check_telescope_skol_chirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::IdChirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, InvisTvBinderChirho, PredTypeChirho, ScaledChirho, SkolemInfoAnonChirho,
    SkolemInfoChirho, SubstChirho, TcLevelChirho, TyVarChirho, TypeChirho, UserTypeCtxtChirho,
    binder_vars_chirho, is_rho_ty_chirho, mk_scaled_function_tys_chirho, mk_ty_var_tys_chirho,
    tc_split_for_all_req_n_chirho, tc_split_fun_ty_maybe_chirho, tc_split_phi_ty_chirho,
    tc_split_sigma_ty_bndrs_chirho,
};

/// What `topSkolemise` and `deeplySkolemise` give: the wrapper, the names of the variables
/// with their skolems, the givens, and the type without foralls.
pub type SkolemisedChirho = (
    HsWrapperChirho,
    Vec<(NameChirho, InvisTvBinderChirho)>,
    Vec<EvVarChirho>,
    TypeChirho,
);

/// What `skolemiseRequired` gives: how many visible arguments are still wanted, the wrapper,
/// the names of the variables, their skolems, the givens, and the rest of the type.
pub type SkolemisedRequiredChirho = (
    usize,
    HsWrapperChirho,
    Vec<NameChirho>,
    Vec<ForAllTyBinderChirho>,
    Vec<EvVarChirho>,
    TypeChirho,
);

/// The arguments before the first forall or context, its variables, its constraints and the
/// rest.
type DeepSigmaChirho = (
    Vec<ScaledChirho>,
    Vec<InvisTvBinderChirho>,
    Vec<PredTypeChirho>,
    TypeChirho,
);

/// `tcDeepSplitSigmaTy_maybe`: the first forall or context to the right of the arrows.
fn tc_deep_split_sigma_ty_maybe_chirho(ty_chirho: TypeChirho) -> Option<DeepSigmaChirho> {
    if let Some((argument_chirho, result_chirho)) = tc_split_fun_ty_maybe_chirho(ty_chirho)
        && let Some((mut arguments_chirho, binders_chirho, theta_chirho, rho_chirho)) =
            tc_deep_split_sigma_ty_maybe_chirho(result_chirho)
    {
        arguments_chirho.insert(0, argument_chirho);
        return Some((arguments_chirho, binders_chirho, theta_chirho, rho_chirho));
    }
    let (binders_chirho, theta_chirho, rho_chirho) = tc_split_sigma_ty_bndrs_chirho(ty_chirho);
    (!binders_chirho.is_empty() || !theta_chirho.is_empty())
        .then(|| (Vec::new(), binders_chirho, theta_chirho, rho_chirho))
}

/// `isDeepRhoTy`.
pub fn is_deep_rho_ty_chirho(ty_chirho: TypeChirho) -> bool {
    is_rho_ty_chirho(ty_chirho)
        && tc_split_fun_ty_maybe_chirho(ty_chirho)
            .is_none_or(|(_, result_chirho)| is_deep_rho_ty_chirho(result_chirho))
}

/// `isRhoTyDS`.
pub fn is_rho_ty_ds_chirho(flag_chirho: DeepSubsumptionChirho, ty_chirho: TypeChirho) -> bool {
    match flag_chirho {
        DeepSubsumptionChirho::ShallowChirho => is_rho_ty_chirho(ty_chirho),
        DeepSubsumptionChirho::DeepChirho => is_deep_rho_ty_chirho(ty_chirho),
    }
}

impl TcMChirho<'_> {
    /// `topSkolemise`.
    pub fn top_skolemise_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        ty_chirho: TypeChirho,
    ) -> SkolemisedChirho {
        let mut subst_chirho = empty_subst_for_chirho(ty_chirho);
        let mut wrapper_chirho = HsWrapperChirho::WpHoleChirho;
        let mut named_chirho = Vec::new();
        let mut givens_chirho = Vec::new();
        let mut rest_chirho = ty_chirho;
        loop {
            let (binders_chirho, theta_chirho, inner_chirho) =
                tc_split_sigma_ty_bndrs_chirho(rest_chirho);
            if binders_chirho.is_empty() && theta_chirho.is_empty() {
                return (
                    wrapper_chirho,
                    named_chirho,
                    givens_chirho,
                    subst_chirho.subst_ty_chirho(rest_chirho),
                );
            }
            let skolems_chirho = self.tc_inst_skol_ty_var_bndrs_x_chirho(
                info_chirho,
                &mut subst_chirho,
                &binders_chirho,
            );
            let own_chirho = self.new_ev_vars_chirho(&subst_chirho.subst_tys_chirho(&theta_chirho));
            wrapper_chirho = wrapper_chirho
                .after_chirho(HsWrapperChirho::ty_lams_chirho(&binder_vars_chirho(
                    &skolems_chirho,
                )))
                .after_chirho(HsWrapperChirho::ev_lams_chirho(&own_chirho));
            named_chirho.extend(
                binders_chirho
                    .iter()
                    .map(|binder_chirho| binder_chirho.var_chirho.name_chirho())
                    .zip(skolems_chirho),
            );
            givens_chirho.extend(own_chirho);
            rest_chirho = inner_chirho;
        }
    }

    /// `skolemiseRequired`: goes under as many visible foralls as arguments are wanted.
    pub fn skolemise_required_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        wanted_chirho: usize,
        sigma_chirho: TypeChirho,
    ) -> SkolemisedRequiredChirho {
        let mut subst_chirho = empty_subst_for_chirho(sigma_chirho);
        let mut wrapper_chirho = HsWrapperChirho::WpHoleChirho;
        let mut wanted_chirho = wanted_chirho;
        let mut names_chirho = Vec::new();
        let mut skolems_chirho = Vec::new();
        let mut givens_chirho = Vec::new();
        let mut rest_chirho = sigma_chirho;
        loop {
            let (left_chirho, binders_chirho, inner_chirho) =
                tc_split_for_all_req_n_chirho(wanted_chirho, rest_chirho);
            if !binders_chirho.is_empty() {
                let new_chirho = self.tc_inst_skol_ty_var_bndrs_x_chirho(
                    info_chirho,
                    &mut subst_chirho,
                    &binders_chirho,
                );
                if left_chirho != wanted_chirho {
                    // `mkWpForAllCast`: a visible forall is applied like an invisible one.
                    wrapper_chirho = wrapper_chirho
                        .after_chirho(HsWrapperChirho::cast_chirho(CoercionChirho::axiom_chirho()));
                }
                wrapper_chirho = wrapper_chirho.after_chirho(HsWrapperChirho::ty_lams_chirho(
                    &binder_vars_chirho(&new_chirho),
                ));
                names_chirho.extend(
                    binders_chirho
                        .iter()
                        .map(|binder_chirho| binder_chirho.var_chirho.name_chirho()),
                );
                skolems_chirho.extend(new_chirho);
                wanted_chirho = left_chirho;
                rest_chirho = inner_chirho;
                continue;
            }
            let (theta_chirho, inner_chirho) = tc_split_phi_ty_chirho(rest_chirho);
            if theta_chirho.is_empty() {
                return (
                    wanted_chirho,
                    wrapper_chirho,
                    names_chirho,
                    skolems_chirho,
                    givens_chirho,
                    subst_chirho.subst_ty_chirho(rest_chirho),
                );
            }
            let own_chirho = self.new_ev_vars_chirho(&subst_chirho.subst_tys_chirho(&theta_chirho));
            wrapper_chirho =
                wrapper_chirho.after_chirho(HsWrapperChirho::ev_lams_chirho(&own_chirho));
            givens_chirho.extend(own_chirho);
            rest_chirho = inner_chirho;
        }
    }

    /// `newSysLocalIds`.
    fn new_sys_local_ids_chirho(
        self,
        text_chirho: &str,
        types_chirho: &[ScaledChirho],
    ) -> Vec<IdChirho> {
        types_chirho
            .iter()
            .map(|ty_chirho| {
                let name_chirho = self.new_sys_name_chirho(OccNameChirho::var_chirho(text_chirho));
                IdChirho::new_local_chirho(
                    name_chirho,
                    ty_chirho.scaled_mult_chirho,
                    ty_chirho.scaled_thing_chirho,
                )
            })
            .collect()
    }

    /// `deeplySkolemise`.
    pub fn deeply_skolemise_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        ty_chirho: TypeChirho,
    ) -> SkolemisedChirho {
        self.deeply_skolemise_go_chirho(info_chirho, empty_subst_for_chirho(ty_chirho), ty_chirho)
    }

    fn deeply_skolemise_go_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        mut subst_chirho: SubstChirho,
        ty_chirho: TypeChirho,
    ) -> SkolemisedChirho {
        let Some((arguments_chirho, binders_chirho, theta_chirho, rho_chirho)) =
            tc_deep_split_sigma_ty_maybe_chirho(ty_chirho)
        else {
            return (
                HsWrapperChirho::WpHoleChirho,
                Vec::new(),
                Vec::new(),
                subst_chirho.subst_ty_chirho(ty_chirho),
            );
        };
        let arguments_chirho = subst_chirho.subst_scaled_tys_chirho(&arguments_chirho);
        let ids_chirho = self.new_sys_local_ids_chirho("dk", &arguments_chirho);
        let skolems_chirho = self.tc_inst_skol_ty_var_bndrs_x_chirho(
            info_chirho,
            &mut subst_chirho,
            &binders_chirho,
        );
        let mut givens_chirho =
            self.new_ev_vars_chirho(&subst_chirho.subst_tys_chirho(&theta_chirho));
        let own_chirho = HsWrapperChirho::ty_lams_chirho(&binder_vars_chirho(&skolems_chirho))
            .after_chirho(HsWrapperChirho::ev_lams_chirho(&givens_chirho));
        let (inner_chirho, inner_named_chirho, inner_givens_chirho, rho_chirho) =
            self.deeply_skolemise_go_chirho(info_chirho, subst_chirho, rho_chirho);
        let mut named_chirho: Vec<_> = binders_chirho
            .iter()
            .map(|binder_chirho| binder_chirho.var_chirho.name_chirho())
            .zip(skolems_chirho)
            .collect();
        named_chirho.extend(inner_named_chirho);
        givens_chirho.extend(inner_givens_chirho);
        (
            HsWrapperChirho::eta_chirho(&ids_chirho, own_chirho.after_chirho(inner_chirho)),
            named_chirho,
            givens_chirho,
            mk_scaled_function_tys_chirho(&arguments_chirho, rho_chirho),
        )
    }

    /// `dsInstantiate`.
    pub fn ds_instantiate_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        ty_chirho: TypeChirho,
    ) -> (HsWrapperChirho, TypeChirho) {
        match self.deep_subsumption_chirho() {
            DeepSubsumptionChirho::ShallowChirho => {
                self.top_instantiate_chirho(origin_chirho, ty_chirho)
            }
            DeepSubsumptionChirho::DeepChirho => self.deeply_instantiate_chirho(
                origin_chirho,
                empty_subst_for_chirho(ty_chirho),
                ty_chirho,
            ),
        }
    }

    /// `deeplyInstantiate`.
    fn deeply_instantiate_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        mut subst_chirho: SubstChirho,
        ty_chirho: TypeChirho,
    ) -> (HsWrapperChirho, TypeChirho) {
        let Some((arguments_chirho, binders_chirho, theta_chirho, rho_chirho)) =
            tc_deep_split_sigma_ty_maybe_chirho(ty_chirho)
        else {
            return (
                HsWrapperChirho::WpHoleChirho,
                subst_chirho.subst_ty_chirho(ty_chirho),
            );
        };
        let new_chirho =
            self.new_meta_ty_vars_x_chirho(&mut subst_chirho, &binder_vars_chirho(&binders_chirho));
        let arguments_chirho = subst_chirho.subst_scaled_tys_chirho(&arguments_chirho);
        let ids_chirho = self.new_sys_local_ids_chirho("di", &arguments_chirho);
        let first_chirho = self.inst_call_chirho(
            origin_chirho,
            &mk_ty_var_tys_chirho(&new_chirho),
            &subst_chirho.subst_tys_chirho(&theta_chirho),
        );
        let (second_chirho, rho_chirho) =
            self.deeply_instantiate_chirho(origin_chirho, subst_chirho, rho_chirho);
        (
            HsWrapperChirho::eta_chirho(&ids_chirho, second_chirho.after_chirho(first_chirho)),
            mk_scaled_function_tys_chirho(&arguments_chirho, rho_chirho),
        )
    }

    /// `tcSkolemiseGeneral`: runs the action with the type skolemised, in an implication.
    pub fn tc_skolemise_general_chirho<T>(
        self,
        flag_chirho: DeepSubsumptionChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        top_chirho: TypeChirho,
        expected_chirho: TypeChirho,
        action_chirho: impl FnOnce(
            TcMChirho<'_>,
            &[(NameChirho, InvisTvBinderChirho)],
            TypeChirho,
        ) -> TcResultChirho<T>,
    ) -> TcResultChirho<(HsWrapperChirho, T)> {
        if is_rho_ty_ds_chirho(flag_chirho, expected_chirho) {
            if !self.implication_needed_chirho(&[], &[]) {
                return Ok((
                    HsWrapperChirho::WpHoleChirho,
                    action_chirho(self, &[], expected_chirho)?,
                ));
            }
            let info_chirho = SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::SigSkolChirho(
                ctxt_chirho,
                top_chirho,
                Vec::new(),
            ));
            let (binds_chirho, result_chirho) =
                self.check_constraints_chirho(info_chirho.anon_chirho(), &[], &[], |tc_chirho| {
                    action_chirho(tc_chirho, &[], expected_chirho)
                })?;
            return Ok((
                HsWrapperChirho::let_binds_chirho(binds_chirho),
                result_chirho,
            ));
        }
        let info_chirho = SkolemInfoChirho::open_chirho();
        let (wrapper_chirho, named_chirho, givens_chirho, rho_chirho) = match flag_chirho {
            DeepSubsumptionChirho::DeepChirho => {
                self.deeply_skolemise_chirho(info_chirho, expected_chirho)
            }
            DeepSubsumptionChirho::ShallowChirho => {
                self.top_skolemise_chirho(info_chirho, expected_chirho)
            }
        };
        let skolems_chirho: Vec<_> = named_chirho
            .iter()
            .map(|(name_chirho, binder_chirho)| (*name_chirho, binder_chirho.var_chirho))
            .collect();
        let vars_chirho: Vec<_> = skolems_chirho
            .iter()
            .map(|(_, var_chirho)| *var_chirho)
            .collect();
        let anon_chirho = info_chirho.tell_chirho(SkolemInfoAnonChirho::SigSkolChirho(
            ctxt_chirho,
            top_chirho,
            skolems_chirho,
        ));
        let (binds_chirho, result_chirho) = self.check_constraints_chirho(
            anon_chirho,
            &vars_chirho,
            &givens_chirho,
            |tc_chirho| action_chirho(tc_chirho, &named_chirho, rho_chirho),
        )?;
        Ok((
            wrapper_chirho.after_chirho(HsWrapperChirho::let_binds_chirho(binds_chirho)),
            result_chirho,
        ))
    }

    /// `tcSkolemise`.
    pub fn tc_skolemise_chirho<T>(
        self,
        flag_chirho: DeepSubsumptionChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        expected_chirho: TypeChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>, TypeChirho) -> TcResultChirho<T>,
    ) -> TcResultChirho<(HsWrapperChirho, T)> {
        self.tc_skolemise_general_chirho(
            flag_chirho,
            ctxt_chirho,
            expected_chirho,
            expected_chirho,
            |tc_chirho, _, rho_chirho| action_chirho(tc_chirho, rho_chirho),
        )
    }

    // Implications.

    /// `implicationNeeded`: at top level a deferred error needs a place for its binding.
    fn implication_needed_chirho(
        self,
        skolems_chirho: &[TyVarChirho],
        givens_chirho: &[EvVarChirho],
    ) -> bool {
        !skolems_chirho.is_empty()
            || !givens_chirho.is_empty()
            || (self.level_chirho().is_top_chirho() && self.top_chirho.defers_something_chirho())
    }

    /// `checkConstraints`.
    pub fn check_constraints_chirho<T>(
        self,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        givens_chirho: &[EvVarChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(TcEvBindsChirho, T)> {
        if !self.implication_needed_chirho(skolems_chirho, givens_chirho) {
            return Ok((TcEvBindsChirho::empty_chirho(), action_chirho(self)?));
        }
        let (level_chirho, wanted_chirho, result_chirho) =
            self.push_level_and_capture_chirho(action_chirho)?;
        let (implication_chirho, binds_chirho) = self.build_implication_for_chirho(
            level_chirho,
            info_chirho,
            skolems_chirho,
            givens_chirho,
            wanted_chirho,
        );
        if let Some(implication_chirho) = implication_chirho {
            self.emit_implication_chirho(implication_chirho);
        }
        Ok((binds_chirho, result_chirho))
    }

    /// `checkTvConstraints`: for the skolems of a type.
    pub fn check_tv_constraints_chirho<T>(
        self,
        info_chirho: SkolemInfoChirho,
        skolems_chirho: &[TyVarChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        let (level_chirho, wanted_chirho, result_chirho) =
            self.push_level_and_capture_chirho(action_chirho)?;
        self.emit_residual_tv_constraint_chirho(
            info_chirho.anon_chirho(),
            skolems_chirho,
            level_chirho,
            wanted_chirho,
        );
        Ok(result_chirho)
    }

    /// `emitResidualTvConstraint`.
    pub fn emit_residual_tv_constraint_chirho(
        self,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        level_chirho: TcLevelChirho,
        wanted_chirho: WantedConstraintsChirho,
    ) {
        if !wanted_chirho.is_empty_chirho() || check_telescope_skol_chirho(info_chirho) {
            self.emit_implication_chirho(self.build_tv_implication_chirho(
                info_chirho,
                skolems_chirho,
                level_chirho,
                wanted_chirho,
            ));
        }
    }

    /// `buildTvImplication`: only equalities can be solved in a type.
    pub fn build_tv_implication_chirho(
        self,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        level_chirho: TcLevelChirho,
        wanted_chirho: WantedConstraintsChirho,
    ) -> ImplicationChirho {
        let mut implication_chirho = self.new_implication_chirho(
            level_chirho,
            info_chirho,
            EvBindsVarChirho::new_co_chirho(),
        );
        implication_chirho.ic_skols_chirho = skolems_chirho.to_vec();
        implication_chirho.ic_wanted_chirho = wanted_chirho;
        debug_assert!(
            implication_chirho.is_well_formed_chirho(),
            "{implication_chirho:?}"
        );
        implication_chirho
    }

    /// `buildImplicationFor`: none when there is nothing in it.
    pub fn build_implication_for_chirho(
        self,
        level_chirho: TcLevelChirho,
        info_chirho: &'static SkolemInfoAnonChirho,
        skolems_chirho: &[TyVarChirho],
        givens_chirho: &[EvVarChirho],
        wanted_chirho: WantedConstraintsChirho,
    ) -> (Option<ImplicationChirho>, TcEvBindsChirho) {
        if wanted_chirho.is_empty_chirho() && givens_chirho.is_empty() {
            return (None, TcEvBindsChirho::empty_chirho());
        }
        let binds_chirho = EvBindsVarChirho::new_chirho();
        let mut implication_chirho =
            self.new_implication_chirho(level_chirho, info_chirho, binds_chirho.clone());
        implication_chirho.ic_skols_chirho = skolems_chirho.to_vec();
        implication_chirho.ic_given_chirho = givens_chirho.to_vec();
        implication_chirho.ic_wanted_chirho = wanted_chirho;
        debug_assert!(
            implication_chirho.is_well_formed_chirho(),
            "{implication_chirho:?}"
        );
        (
            Some(implication_chirho),
            TcEvBindsChirho::TcEvBindsChirho(binds_chirho),
        )
    }
}
