// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Substitution of types for type variables: `compiler/GHC/Core/TyCo/Subst.hs`.
//!
//! GHC's rule for calling these holds here too: the in-scope set has every free variable of
//! what the variables are replaced by, and of the type outside the substitution's domain.
//! The checked functions assert the first half in a debug build.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::fvs_chirho::{
    no_free_vars_of_type_chirho, shallow_ty_co_vars_of_types_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_types_chirho,
};
use super::rep_chirho::{
    PredTypeChirho, ScaledChirho, TypeChirho, TypeFlagsChirho, TypeNodeChirho,
    mk_for_all_ty_chirho, mk_fun_ty_chirho, mk_ty_var_ty_chirho,
};
use super::sets_chirho::{InScopeSetChirho, TyVarEnvChirho, TyVarSetChirho};
use super::var_chirho::{TyVarChirho, VarBndrChirho};
use super::{get_ty_var_maybe_chirho, mk_app_ty_chirho, mk_ty_con_app_chirho};

pub type TvSubstEnvChirho = TyVarEnvChirho<TypeChirho>;

/// `Subst`, as far as types go.
#[derive(Clone, Default, Debug)]
pub struct SubstChirho {
    pub in_scope_chirho: InScopeSetChirho,
    pub tv_env_chirho: TvSubstEnvChirho,
}

impl SubstChirho {
    /// `mkTvSubst`.
    pub fn new_chirho(
        in_scope_chirho: impl Into<InScopeSetChirho>,
        tv_env_chirho: TvSubstEnvChirho,
    ) -> Self {
        Self {
            in_scope_chirho: in_scope_chirho.into(),
            tv_env_chirho,
        }
    }

    /// `mkEmptySubst`.
    pub fn empty_chirho(in_scope_chirho: impl Into<InScopeSetChirho>) -> Self {
        Self::new_chirho(in_scope_chirho, TvSubstEnvChirho::default())
    }

    /// `zipTvSubst`, `mkTvSubstPrs`: the in-scope set is the variables of the types.
    ///
    /// # Panics
    ///
    /// If there are more of the ones than of the others.
    pub fn zip_chirho(vars_chirho: &[TyVarChirho], types_chirho: &[TypeChirho]) -> Self {
        assert_eq!(
            vars_chirho.len(),
            types_chirho.len(),
            "zipTvSubst: {vars_chirho:?} {types_chirho:?}"
        );
        Self::new_chirho(
            shallow_ty_co_vars_of_types_chirho(types_chirho.iter().copied()),
            vars_chirho
                .iter()
                .copied()
                .zip(types_chirho.iter().copied())
                .collect(),
        )
    }

    /// `isEmptyTCvSubst`.
    pub fn is_empty_chirho(&self) -> bool {
        self.tv_env_chirho.is_empty_chirho()
    }

    /// `extendTvSubst`: the type's variables are in scope already.
    pub fn extend_chirho(&mut self, var_chirho: TyVarChirho, type_chirho: TypeChirho) {
        self.tv_env_chirho.insert_chirho(var_chirho, type_chirho);
    }

    /// `extendTvSubstAndInScope`.
    pub fn extend_and_in_scope_chirho(&mut self, var_chirho: TyVarChirho, type_chirho: TypeChirho) {
        self.in_scope_chirho
            .0
            .union_chirho(&ty_co_vars_of_type_chirho(type_chirho));
        self.extend_chirho(var_chirho, type_chirho);
    }

    /// `extendTvSubstWithClone`.
    pub fn extend_with_clone_chirho(&mut self, var_chirho: TyVarChirho, clone_chirho: TyVarChirho) {
        self.in_scope_chirho.insert_chirho(clone_chirho);
        self.extend_chirho(var_chirho, mk_ty_var_ty_chirho(clone_chirho));
    }

    /// `extendSubstInScopeSet`.
    pub fn extend_in_scope_chirho(&mut self, vars_chirho: &TyVarSetChirho) {
        self.in_scope_chirho.0.union_chirho(vars_chirho);
    }

    /// `elemSubst`.
    pub fn contains_chirho(&self, var_chirho: TyVarChirho) -> bool {
        self.tv_env_chirho.contains_chirho(var_chirho)
    }

    /// `lookupTyVar`.
    pub fn lookup_ty_var_chirho(&self, var_chirho: TyVarChirho) -> Option<TypeChirho> {
        self.tv_env_chirho.get_chirho(var_chirho).copied()
    }

    /// `getSubstRangeTyCoFVs`.
    pub fn range_vars_chirho(&self) -> TyVarSetChirho {
        shallow_ty_co_vars_of_types_chirho(self.tv_env_chirho.values_chirho().copied())
    }

    /// `composeTCvSubst`: the substitution that does `first` and then `self`.
    #[must_use]
    pub fn compose_chirho(&self, first_chirho: &Self) -> Self {
        let mut outer_chirho = self.clone();
        outer_chirho.extend_in_scope_chirho(&first_chirho.in_scope_chirho.0);
        let mut both_chirho = outer_chirho.clone();
        for (var_chirho, type_chirho) in first_chirho.tv_env_chirho.iter_chirho() {
            both_chirho.extend_chirho(var_chirho, outer_chirho.subst_ty_chirho(*type_chirho));
        }
        both_chirho
    }

    /// `unionSubst`: their domains have nothing in common.
    #[must_use]
    pub fn union_chirho(&self, other_chirho: &Self) -> Self {
        let mut both_chirho = self.clone();
        both_chirho.extend_in_scope_chirho(&other_chirho.in_scope_chirho.0);
        for (var_chirho, type_chirho) in other_chirho.tv_env_chirho.iter_chirho() {
            assert!(
                !self.contains_chirho(var_chirho),
                "unionSubst: {var_chirho:?}"
            );
            both_chirho.extend_chirho(var_chirho, *type_chirho);
        }
        both_chirho
    }

    /// `isValidTCvSubst`.
    pub fn is_valid_chirho(&self) -> bool {
        self.range_vars_chirho()
            .is_subset_chirho(&self.in_scope_chirho.0)
    }

    /// `substTy`.
    pub fn subst_ty_chirho(&self, type_chirho: TypeChirho) -> TypeChirho {
        debug_assert!(self.is_valid_chirho(), "substTy: {self:?} {type_chirho:?}");
        self.subst_ty_unchecked_chirho(type_chirho)
    }

    /// `substTyUnchecked`: for a substitution in the making, whose variables' kinds are not
    /// in scope yet.
    pub fn subst_ty_unchecked_chirho(&self, type_chirho: TypeChirho) -> TypeChirho {
        if self.is_empty_chirho() {
            return type_chirho;
        }
        self.walk_chirho(type_chirho)
    }

    /// `substTyAddInScope`.
    pub fn subst_ty_add_in_scope_chirho(&self, type_chirho: TypeChirho) -> TypeChirho {
        let mut subst_chirho = self.clone();
        subst_chirho.extend_in_scope_chirho(&ty_co_vars_of_type_chirho(type_chirho));
        subst_chirho.subst_ty_chirho(type_chirho)
    }

    fn walk_chirho(&self, type_chirho: TypeChirho) -> TypeChirho {
        if !type_chirho.has_any_chirho(TypeFlagsChirho::TY_VAR_CHIRHO) {
            return type_chirho;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                self.lookup_ty_var_chirho(var_chirho).unwrap_or(type_chirho)
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => mk_app_ty_chirho(
                self.walk_chirho(function_chirho),
                self.walk_chirho(argument_chirho),
            ),
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let new_chirho: Vec<_> = arguments_chirho
                    .iter()
                    .map(|argument_chirho| self.walk_chirho(*argument_chirho))
                    .collect();
                mk_ty_con_app_chirho(con_chirho, &new_chirho)
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => mk_fun_ty_chirho(
                ft_af_chirho,
                self.walk_chirho(ft_mult_chirho),
                self.walk_chirho(ft_arg_chirho),
                self.walk_chirho(ft_res_chirho),
            ),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let mut inside_chirho = self.clone();
                let var_chirho = inside_chirho.subst_ty_var_bndr_chirho(binder_chirho.var_chirho);
                mk_for_all_ty_chirho(
                    binder_chirho.with_var_chirho(var_chirho),
                    inside_chirho.subst_ty_unchecked_chirho(body_chirho),
                )
            }
            TypeNodeChirho::LitTyChirho(_) => type_chirho,
        }
    }

    /// `substTys`, `substTheta`.
    pub fn subst_tys_chirho(&self, types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
        types_chirho
            .iter()
            .map(|type_chirho| self.subst_ty_chirho(*type_chirho))
            .collect()
    }

    /// `substScaledTy`.
    pub fn subst_scaled_ty_chirho(&self, scaled_chirho: ScaledChirho) -> ScaledChirho {
        scaled_chirho.map_chirho(|type_chirho| self.subst_ty_chirho(type_chirho))
    }

    /// `substScaledTys`.
    pub fn subst_scaled_tys_chirho(&self, scaled_chirho: &[ScaledChirho]) -> Vec<ScaledChirho> {
        scaled_chirho
            .iter()
            .map(|scaled_chirho| self.subst_scaled_ty_chirho(*scaled_chirho))
            .collect()
    }

    /// `substTyVar`.
    pub fn subst_ty_var_chirho(&self, var_chirho: TyVarChirho) -> TypeChirho {
        self.lookup_ty_var_chirho(var_chirho)
            .unwrap_or_else(|| mk_ty_var_ty_chirho(var_chirho))
    }

    /// `substTyVars`, `substTyCoVars`.
    pub fn subst_ty_vars_chirho(&self, vars_chirho: &[TyVarChirho]) -> Vec<TypeChirho> {
        vars_chirho
            .iter()
            .map(|var_chirho| self.subst_ty_var_chirho(*var_chirho))
            .collect()
    }

    /// `substTyVarToTyVar`.
    ///
    /// # Panics
    ///
    /// If the substitution puts something else than a variable for it.
    pub fn subst_ty_var_to_ty_var_chirho(&self, var_chirho: TyVarChirho) -> TyVarChirho {
        match self.lookup_ty_var_chirho(var_chirho) {
            None => var_chirho,
            Some(type_chirho) => get_ty_var_maybe_chirho(type_chirho)
                .unwrap_or_else(|| panic!("substTyVarToTyVar: {type_chirho:?} for {var_chirho:?}")),
        }
    }

    /// `substTyVarBndr`: puts the substitution under the binder and gives the binder's
    /// variable there.
    pub fn subst_ty_var_bndr_chirho(&mut self, old_chirho: TyVarChirho) -> TyVarChirho {
        self.subst_ty_var_bndr_using_chirho(old_chirho, |subst_chirho, kind_chirho| {
            subst_chirho.subst_ty_unchecked_chirho(kind_chirho)
        })
    }

    /// `substTyVarBndrUsing`.
    pub fn subst_ty_var_bndr_using_chirho(
        &mut self,
        old_chirho: TyVarChirho,
        kind_with_chirho: impl FnOnce(&Self, TypeChirho) -> TypeChirho,
    ) -> TyVarChirho {
        let old_kind_chirho = old_chirho.kind_chirho();
        let no_kind_change_chirho = no_free_vars_of_type_chirho(old_kind_chirho);
        let new_chirho = if no_kind_change_chirho {
            self.in_scope_chirho.uniq_away_chirho(old_chirho)
        } else {
            let kind_chirho = kind_with_chirho(self, old_kind_chirho);
            self.in_scope_chirho
                .uniq_away_chirho(old_chirho.set_kind_chirho(kind_chirho))
        };
        if no_kind_change_chirho && new_chirho == old_chirho {
            self.tv_env_chirho.remove_chirho(old_chirho);
        } else {
            self.extend_chirho(old_chirho, mk_ty_var_ty_chirho(new_chirho));
        }
        self.in_scope_chirho.insert_chirho(new_chirho);
        new_chirho
    }

    /// `substTyVarBndrs`.
    pub fn subst_ty_var_bndrs_chirho(&mut self, vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
        vars_chirho
            .iter()
            .map(|var_chirho| self.subst_ty_var_bndr_chirho(*var_chirho))
            .collect()
    }

    /// `substTyVarBndrs` for variables with their flags.
    pub fn subst_bndrs_chirho<F: Copy>(
        &mut self,
        binders_chirho: &[VarBndrChirho<F>],
    ) -> Vec<VarBndrChirho<F>> {
        binders_chirho
            .iter()
            .map(|binder_chirho| {
                binder_chirho
                    .with_var_chirho(self.subst_ty_var_bndr_chirho(binder_chirho.var_chirho))
            })
            .collect()
    }
}

/// `substTyWith`.
pub fn subst_ty_with_chirho(
    vars_chirho: &[TyVarChirho],
    types_chirho: &[TypeChirho],
    type_chirho: TypeChirho,
) -> TypeChirho {
    SubstChirho::zip_chirho(vars_chirho, types_chirho).subst_ty_chirho(type_chirho)
}

/// `substTysWith`.
pub fn subst_tys_with_chirho(
    vars_chirho: &[TyVarChirho],
    types_chirho: &[TypeChirho],
    in_types_chirho: &[TypeChirho],
) -> Vec<TypeChirho> {
    SubstChirho::zip_chirho(vars_chirho, types_chirho).subst_tys_chirho(in_types_chirho)
}

/// `substTheta (zipTvSubst ..)` with every free variable of the constraints in scope.
pub fn subst_theta_with_chirho(
    vars_chirho: &[TyVarChirho],
    types_chirho: &[TypeChirho],
    theta_chirho: &[PredTypeChirho],
) -> Vec<PredTypeChirho> {
    let mut subst_chirho = SubstChirho::zip_chirho(vars_chirho, types_chirho);
    subst_chirho.extend_in_scope_chirho(&ty_co_vars_of_types_chirho(theta_chirho));
    subst_chirho.subst_tys_chirho(theta_chirho)
}
