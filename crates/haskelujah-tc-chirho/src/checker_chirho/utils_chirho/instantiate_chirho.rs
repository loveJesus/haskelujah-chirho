// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Instantiation of polymorphic types with new variables, or with skolems:
//! `compiler/GHC/Tc/Utils/Instantiate.hs` of GHC 9.14.1, except what takes syntax and what
//! adds instances to the environment.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::concrete_chirho::ConcreteTyVarsChirho;
use super::meta_vars_chirho::{same_flags_chirho, skolem_details_chirho};
use crate::checker_chirho::constraint_chirho::{
    CtOriginChirho, FixedRuntimeRepOriginChirho, HsWrapperChirho, TypeOrKindChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    ClassChirho, DFunTypeChirho, EqRelChirho, IdChirho, tc_split_dfun_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    ClsInstOrQcChirho, InScopeSetChirho, InvisTvBinderChirho, KindChirho, PatersonSizeChirho,
    PredTypeChirho, SkolemInfoAnonChirho, SkolemInfoChirho, SubstChirho, TcLevelChirho,
    TyVarChirho, TypeChirho, VarBndrChirho, binder_vars_chirho, eq_type_chirho,
    invisible_bndr_count_chirho, mk_app_tys_chirho, mk_ty_var_ty_chirho, mk_ty_var_tys_chirho,
    split_for_all_invis_ty_binders_chirho, split_for_all_ty_binders_chirho,
    split_for_all_ty_maybe_chirho, tc_split_for_all_invis_ty_vars_chirho, tc_split_phi_ty_chirho,
    tc_split_sigma_ty_chirho, tc_split_some_for_all_ty_vars_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_types_chirho, type_kind_chirho,
};

/// `mkEmptySubst` with the free variables of the type in scope.
pub(super) fn empty_subst_for_chirho(ty_chirho: TypeChirho) -> SubstChirho {
    SubstChirho::empty_chirho(InScopeSetChirho::from(ty_co_vars_of_type_chirho(ty_chirho)))
}

/// `substConcreteTvOrigin`.
fn subst_concrete_tv_origin_chirho(
    subst_chirho: &SubstChirho,
    body_chirho: TypeChirho,
    origin_chirho: &'static FixedRuntimeRepOriginChirho,
) -> &'static FixedRuntimeRepOriginChirho {
    let mut subst_chirho = subst_chirho.clone();
    subst_chirho.subst_ty_var_bndrs_chirho(&binder_vars_chirho(
        &split_for_all_ty_binders_chirho(body_chirho).0,
    ));
    origin_chirho.with_type_chirho(subst_chirho.subst_ty_chirho(origin_chirho.frr_type_chirho()))
}

impl TcMChirho<'_> {
    // With new variables.

    /// `topInstantiate`.
    pub fn top_instantiate_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        sigma_chirho: TypeChirho,
    ) -> (HsWrapperChirho, TypeChirho) {
        let (vars_chirho, body_chirho) =
            tc_split_some_for_all_ty_vars_chirho(sigma_chirho, |flag_chirho| {
                flag_chirho.is_invisible_chirho()
            });
        let (theta_chirho, body_chirho) = tc_split_phi_ty_chirho(body_chirho);
        if vars_chirho.is_empty() && theta_chirho.is_empty() {
            return (HsWrapperChirho::WpHoleChirho, sigma_chirho);
        }
        let (_, first_chirho, body_chirho) = self.instantiate_sigma_chirho(
            origin_chirho,
            &Vec::new(),
            &vars_chirho,
            &theta_chirho,
            body_chirho,
        );
        let (second_chirho, rho_chirho) = self.top_instantiate_chirho(origin_chirho, body_chirho);
        (second_chirho.after_chirho(first_chirho), rho_chirho)
    }

    /// `instantiateSigma`.
    pub fn instantiate_sigma_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        concrete_chirho: &ConcreteTyVarsChirho,
        vars_chirho: &[TyVarChirho],
        theta_chirho: &[PredTypeChirho],
        body_chirho: TypeChirho,
    ) -> (Vec<TyVarChirho>, HsWrapperChirho, TypeChirho) {
        let mut scope_chirho = ty_co_vars_of_types_chirho(theta_chirho);
        scope_chirho.union_chirho(&ty_co_vars_of_type_chirho(body_chirho));
        let mut subst_chirho = SubstChirho::empty_chirho(InScopeSetChirho::from(scope_chirho));
        let mut waiting_chirho = Vec::new();
        let new_chirho: Vec<_> = vars_chirho
            .iter()
            .map(|var_chirho| {
                match concrete_chirho
                    .iter()
                    .find(|(name_chirho, _)| *name_chirho == var_chirho.name_chirho())
                {
                    Some((_, declared_chirho)) => {
                        // The type it is about mentions variables that come later.
                        let own_chirho = FixedRuntimeRepOriginChirho::without_type_chirho(
                            declared_chirho.frr_context_chirho,
                        );
                        waiting_chirho.push((own_chirho, *declared_chirho));
                        self.new_concrete_ty_var_x_chirho(
                            own_chirho,
                            &mut subst_chirho,
                            *var_chirho,
                        )
                    }
                    None => self.new_meta_ty_var_x_chirho(&mut subst_chirho, *var_chirho),
                }
            })
            .collect();
        for (own_chirho, declared_chirho) in waiting_chirho {
            own_chirho.set_type_chirho(
                subst_concrete_tv_origin_chirho(&subst_chirho, body_chirho, declared_chirho)
                    .frr_type_chirho(),
            );
        }
        let wrapper_chirho = self.inst_call_chirho(
            origin_chirho,
            &mk_ty_var_tys_chirho(&new_chirho),
            &subst_chirho.subst_tys_chirho(theta_chirho),
        );
        (
            new_chirho,
            wrapper_chirho,
            subst_chirho.subst_ty_chirho(body_chirho),
        )
    }

    /// `instTyVarsWith`: kinds that differ become wanted equalities.
    pub fn inst_ty_vars_with_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        vars_chirho: &[TyVarChirho],
        types_chirho: &[TypeChirho],
    ) -> SubstChirho {
        let mut subst_chirho = SubstChirho::default();
        for (var_chirho, ty_chirho) in vars_chirho.iter().zip(types_chirho) {
            let expected_chirho = subst_chirho.subst_ty_chirho(var_chirho.kind_chirho());
            let actual_chirho = type_kind_chirho(*ty_chirho);
            if !eq_type_chirho(expected_chirho, actual_chirho) {
                self.emit_wanted_eq_chirho(
                    origin_chirho.clone(),
                    TypeOrKindChirho::KindLevelChirho,
                    EqRelChirho::NomEqChirho,
                    actual_chirho,
                    expected_chirho,
                );
            }
            subst_chirho.extend_and_in_scope_chirho(*var_chirho, *ty_chirho);
        }
        subst_chirho
    }

    /// `instCall`.
    pub fn inst_call_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        types_chirho: &[TypeChirho],
        theta_chirho: &[PredTypeChirho],
    ) -> HsWrapperChirho {
        self.inst_call_constraints_chirho(origin_chirho, theta_chirho)
            .after_chirho(HsWrapperChirho::ty_apps_chirho(types_chirho))
    }

    /// `instCallConstraints`.
    pub fn inst_call_constraints_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        theta_chirho: &[PredTypeChirho],
    ) -> HsWrapperChirho {
        HsWrapperChirho::ev_apps_chirho(
            theta_chirho
                .iter()
                .map(|pred_chirho| self.emit_wanted_chirho(origin_chirho.clone(), *pred_chirho))
                .collect::<Vec<_>>(),
        )
    }

    /// `instDFunType`: the instance's types, new variables for those that matching did not
    /// fix, and its context.
    pub fn inst_dfun_type_chirho(
        self,
        dfun_chirho: IdChirho,
        types_chirho: &[Option<TypeChirho>],
    ) -> (Vec<TypeChirho>, Vec<PredTypeChirho>) {
        let (vars_chirho, theta_chirho, _) = tc_split_sigma_ty_chirho(dfun_chirho.type_chirho());
        let mut subst_chirho = empty_subst_for_chirho(dfun_chirho.type_chirho());
        let types_chirho = vars_chirho
            .iter()
            .zip(types_chirho)
            .map(|(var_chirho, ty_chirho)| match ty_chirho {
                Some(ty_chirho) => {
                    subst_chirho.extend_and_in_scope_chirho(*var_chirho, *ty_chirho);
                    *ty_chirho
                }
                None => mk_ty_var_ty_chirho(
                    self.new_meta_ty_var_x_chirho(&mut subst_chirho, *var_chirho),
                ),
            })
            .collect();
        (types_chirho, subst_chirho.subst_tys_chirho(&theta_chirho))
    }

    /// `tcInstInvisibleTyBinders`.
    pub fn tc_inst_invisible_ty_binders_chirho(
        self,
        ty_chirho: TypeChirho,
        kind_chirho: KindChirho,
    ) -> (TypeChirho, KindChirho) {
        let (args_chirho, kind_chirho) = self.tc_inst_invisible_ty_binders_n_chirho(
            invisible_bndr_count_chirho(kind_chirho),
            kind_chirho,
        );
        (mk_app_tys_chirho(ty_chirho, &args_chirho), kind_chirho)
    }

    /// `tcInstInvisibleTyBindersN`.
    pub fn tc_inst_invisible_ty_binders_n_chirho(
        self,
        count_chirho: usize,
        kind_chirho: KindChirho,
    ) -> (Vec<TypeChirho>, KindChirho) {
        let mut subst_chirho = empty_subst_for_chirho(kind_chirho);
        let mut args_chirho = Vec::new();
        let mut rest_chirho = kind_chirho;
        while args_chirho.len() < count_chirho
            && let Some((binder_chirho, body_chirho)) = split_for_all_ty_maybe_chirho(rest_chirho)
            && binder_chirho.flag_chirho.is_invisible_chirho()
        {
            args_chirho.push(mk_ty_var_ty_chirho(
                self.new_meta_ty_var_x_chirho(&mut subst_chirho, binder_chirho.var_chirho),
            ));
            rest_chirho = body_chirho;
        }
        (
            args_chirho,
            if count_chirho == 0 {
                kind_chirho
            } else {
                subst_chirho.subst_ty_chirho(rest_chirho)
            },
        )
    }

    /// `tcInstTypeBndrs`: variables that only stand for variables, for pattern synonyms and
    /// partial signatures.
    pub fn tc_inst_type_bndrs_chirho(
        self,
        poly_chirho: TypeChirho,
    ) -> (
        Vec<(NameChirho, InvisTvBinderChirho)>,
        Vec<PredTypeChirho>,
        TypeChirho,
    ) {
        let (binders_chirho, rho_chirho) = split_for_all_invis_ty_binders_chirho(poly_chirho);
        let (theta_chirho, tau_chirho) = tc_split_phi_ty_chirho(rho_chirho);
        let mut subst_chirho = SubstChirho::default();
        let new_chirho: Vec<_> = binders_chirho
            .iter()
            .map(|binder_chirho| {
                let var_chirho = self
                    .new_meta_ty_var_ty_var_x_chirho(&mut subst_chirho, binder_chirho.var_chirho);
                (
                    binder_chirho.var_chirho.name_chirho(),
                    binder_chirho.with_var_chirho(var_chirho),
                )
            })
            .collect();
        subst_chirho.extend_in_scope_chirho(&ty_co_vars_of_type_chirho(rho_chirho));
        (
            new_chirho,
            subst_chirho.subst_tys_chirho(&theta_chirho),
            subst_chirho.subst_ty_chirho(tau_chirho),
        )
    }

    // With skolems.

    /// `tcSkolDFunType`: the parts of an instance's type with skolems for its variables.
    pub fn tc_skol_dfun_type_chirho(
        self,
        dfun_type_chirho: TypeChirho,
    ) -> (
        &'static SkolemInfoAnonChirho,
        Vec<TyVarChirho>,
        Vec<PredTypeChirho>,
        ClassChirho,
        Vec<TypeChirho>,
    ) {
        let DFunTypeChirho {
            vars_chirho,
            theta_chirho,
            class_chirho,
            args_chirho,
        } = tc_split_dfun_ty_chirho(dfun_type_chirho);
        let info_chirho = SkolemInfoChirho::open_chirho();
        let mut subst_chirho = SubstChirho::default();
        let new_chirho =
            self.tc_inst_skol_ty_vars_x_chirho(info_chirho, true, &mut subst_chirho, &vars_chirho);
        let args_chirho = subst_chirho.subst_tys_chirho(args_chirho);
        let size_chirho = PatersonSizeChirho::of_class_pred_chirho(class_chirho, &args_chirho);
        let anon_chirho = info_chirho.tell_chirho(SkolemInfoAnonChirho::InstSkolChirho(
            ClsInstOrQcChirho::IsClsInstChirho,
            size_chirho,
        ));
        (
            anon_chirho,
            new_chirho,
            subst_chirho.subst_tys_chirho(&theta_chirho),
            class_chirho,
            args_chirho,
        )
    }

    /// `tcInstSkolTyVarsX`, and `tcInstSuperSkolTyVarsX` with `overlappable`: skolems one
    /// level deeper.
    pub fn tc_inst_skol_ty_vars_x_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        overlappable_chirho: bool,
        subst_chirho: &mut SubstChirho,
        vars_chirho: &[TyVarChirho],
    ) -> Vec<TyVarChirho> {
        self.tc_inst_skol_ty_vars_at_chirho(
            info_chirho,
            self.level_chirho().push_chirho(),
            overlappable_chirho,
            subst_chirho,
            vars_chirho,
        )
    }

    /// `tcInstSkolTyVarsAt`.
    pub fn tc_inst_skol_ty_vars_at_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        level_chirho: TcLevelChirho,
        overlappable_chirho: bool,
        subst_chirho: &mut SubstChirho,
        vars_chirho: &[TyVarChirho],
    ) -> Vec<TyVarChirho> {
        let details_chirho = skolem_details_chirho(info_chirho, level_chirho, overlappable_chirho);
        vars_chirho
            .iter()
            .map(|var_chirho| {
                let kind_chirho = subst_chirho.subst_ty_unchecked_chirho(var_chirho.kind_chirho());
                let new_chirho = TyVarChirho::new_tc_chirho(
                    self.new_name_chirho(var_chirho.name_chirho().occ_chirho()),
                    kind_chirho,
                    details_chirho,
                );
                subst_chirho.extend_with_clone_chirho(*var_chirho, new_chirho);
                new_chirho
            })
            .collect()
    }

    /// `tcInstSkolTyVars`.
    pub fn tc_inst_skol_ty_vars_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        vars_chirho: &[TyVarChirho],
    ) -> (SubstChirho, Vec<TyVarChirho>) {
        let mut subst_chirho = SubstChirho::default();
        let new_chirho =
            self.tc_inst_skol_ty_vars_x_chirho(info_chirho, false, &mut subst_chirho, vars_chirho);
        (subst_chirho, new_chirho)
    }

    /// `tcInstSkolTyVarBndrsX`.
    pub fn tc_inst_skol_ty_var_bndrs_x_chirho<F: Copy>(
        self,
        info_chirho: SkolemInfoChirho,
        subst_chirho: &mut SubstChirho,
        binders_chirho: &[VarBndrChirho<F>],
    ) -> Vec<VarBndrChirho<F>> {
        let new_chirho = self.tc_inst_skol_ty_vars_x_chirho(
            info_chirho,
            false,
            subst_chirho,
            &binder_vars_chirho(binders_chirho),
        );
        same_flags_chirho(binders_chirho, &new_chirho)
    }

    /// `tcSkolemiseInvisibleBndrs`: skolems of this level, under the same names.
    pub fn tc_skolemise_invisible_bndrs_chirho(
        self,
        info_chirho: SkolemInfoAnonChirho,
        ty_chirho: TypeChirho,
    ) -> (Vec<TyVarChirho>, TypeChirho) {
        let (vars_chirho, body_chirho) = tc_split_for_all_invis_ty_vars_chirho(ty_chirho);
        let details_chirho = skolem_details_chirho(
            SkolemInfoChirho::new_chirho(info_chirho),
            self.level_chirho(),
            false,
        );
        let mut subst_chirho = SubstChirho::default();
        let new_chirho = vars_chirho
            .iter()
            .map(|var_chirho| {
                let kind_chirho = subst_chirho.subst_ty_unchecked_chirho(var_chirho.kind_chirho());
                let new_chirho = TyVarChirho::new_tc_chirho(
                    var_chirho.name_chirho(),
                    kind_chirho,
                    details_chirho,
                );
                subst_chirho.extend_with_clone_chirho(*var_chirho, new_chirho);
                new_chirho
            })
            .collect();
        (
            new_chirho,
            subst_chirho.subst_ty_add_in_scope_chirho(body_chirho),
        )
    }
}

/// `tcSuperSkolTyVars`: skolems that instances may be chosen for although others could match.
pub fn tc_super_skol_ty_vars_chirho(
    level_chirho: TcLevelChirho,
    info_chirho: SkolemInfoChirho,
    vars_chirho: &[TyVarChirho],
) -> (SubstChirho, Vec<TyVarChirho>) {
    let details_chirho = skolem_details_chirho(info_chirho, level_chirho.push_chirho(), true);
    let mut subst_chirho = SubstChirho::default();
    let new_chirho = vars_chirho
        .iter()
        .map(|var_chirho| {
            let new_chirho = TyVarChirho::new_tc_chirho(
                var_chirho.name_chirho(),
                subst_chirho.subst_ty_unchecked_chirho(var_chirho.kind_chirho()),
                details_chirho,
            );
            subst_chirho.extend_with_clone_chirho(*var_chirho, new_chirho);
            new_chirho
        })
        .collect();
    (subst_chirho, new_chirho)
}
