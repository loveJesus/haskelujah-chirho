// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Matching and unification of types that have no evidence to give, and telling when two
//! can never be equal: `compiler/GHC/Core/Unify.hs`.
//!
//! A type family's application may turn out to be anything, so it neither matches nor is
//! apart until it reduces: the answer is `MaybeApart`, and what the family's application
//! would have to be is remembered, for it to be the same everywhere (GHC's Note [Apartness
//! and type families]).
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, InjectivityChirho, TyConChirho, TyConKeyChirho, is_sat_ty_fam_app_chirho,
};
use crate::checker_chirho::types_chirho::{
    InScopeSetChirho, RnEnv2Chirho, RnVarChirho, SubstChirho, TvSubstEnvChirho, TyVarChirho,
    TyVarSetChirho, TypeChirho, TypeFlagsChirho, TypeNodeChirho, core_view_chirho, eq_type_chirho,
    eq_types_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho, scoped_sort_chirho,
    split_app_ty_no_view_maybe_chirho, split_ty_con_app_maybe_chirho, tc_eq_ty_con_apps_chirho,
    tc_split_app_ty_no_view_maybe_chirho, ty_co_vars_of_type_chirho, ty_co_vars_of_types_chirho,
    ty_co_vars_of_types_list_chirho, type_kind_chirho,
};

/// `BindTvFun`: whether the variable may stand for the type.
pub type BindTvFunChirho<'a> = &'a dyn Fn(TyVarChirho, TypeChirho) -> bool;
/// `BindFamFun`: whether to suppose that the family's application is the type.
pub type BindFamFunChirho<'a> = &'a dyn Fn(TyConChirho, &[TypeChirho], TypeChirho) -> bool;

/// `alwaysBindTv`.
pub fn always_bind_tv_chirho(_: TyVarChirho, _: TypeChirho) -> bool {
    true
}

/// `alwaysBindFam`.
pub fn always_bind_fam_chirho(_: TyConChirho, _: &[TypeChirho], _: TypeChirho) -> bool {
    true
}

/// `neverBindFam`: families count as apart from what they are not equal to as they stand.
pub fn never_bind_fam_chirho(_: TyConChirho, _: &[TypeChirho], _: TypeChirho) -> bool {
    false
}

/// `MaybeApartReason`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MaybeApartReasonChirho {
    /// A type family may reduce to what is wanted.
    TypeFamilyChirho,
    /// Only an infinite type would do, `a ~ [a]`; a type family can make one.
    InfiniteChirho,
    /// `TYPE r` and `CONSTRAINT r` differ, but are not told apart.
    TypeVsConstraintChirho,
}

/// `UnifyResult`.
#[derive(Clone, Debug)]
pub enum UnifyResultChirho {
    UnifiableChirho(SubstChirho),
    /// The substitution is what was found before that came out.
    MaybeApartChirho(MaybeApartReasonChirho, SubstChirho),
    SurelyApartChirho,
}

impl UnifyResultChirho {
    /// The substitution, if the types unify beyond doubt.
    pub fn unifiable_chirho(self) -> Option<SubstChirho> {
        match self {
            Self::UnifiableChirho(subst_chirho) => Some(subst_chirho),
            _ => None,
        }
    }
}

/// `tcMatchTy`: what the first type's variables must be for it to be the second.
pub fn tc_match_ty_chirho(
    template_chirho: TypeChirho,
    target_chirho: TypeChirho,
) -> Option<SubstChirho> {
    tc_match_tys_chirho(&[template_chirho], &[target_chirho])
}

/// `tcMatchTys`: the kinds are known to agree.
pub fn tc_match_tys_chirho(
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    let subst_chirho = empty_subst_chirho(templates_chirho, targets_chirho);
    tc_match_tys_x_chirho(subst_chirho, templates_chirho, targets_chirho)
}

/// `tcMatchTyKi`: matches the kinds too.
pub fn tc_match_ty_ki_chirho(
    template_chirho: TypeChirho,
    target_chirho: TypeChirho,
) -> Option<SubstChirho> {
    tc_match_ty_kis_chirho(&[template_chirho], &[target_chirho])
}

/// `tcMatchTyKis`.
pub fn tc_match_ty_kis_chirho(
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    let subst_chirho = empty_subst_chirho(templates_chirho, targets_chirho);
    tc_match_ty_kis_x_chirho(subst_chirho, templates_chirho, targets_chirho)
}

/// `tcMatchTyX`: goes on from a substitution.
pub fn tc_match_ty_x_chirho(
    subst_chirho: SubstChirho,
    template_chirho: TypeChirho,
    target_chirho: TypeChirho,
) -> Option<SubstChirho> {
    tc_match_tys_x_chirho(subst_chirho, &[template_chirho], &[target_chirho])
}

/// `tcMatchTysX`.
pub fn tc_match_tys_x_chirho(
    subst_chirho: SubstChirho,
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    match_x_chirho(false, subst_chirho, templates_chirho, targets_chirho)
}

/// `tcMatchTyKisX`.
pub fn tc_match_ty_kis_x_chirho(
    subst_chirho: SubstChirho,
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    match_x_chirho(true, subst_chirho, templates_chirho, targets_chirho)
}

/// `ruleMatchTyKiX`, from nothing: only these variables of the template stand for something.
pub fn rule_match_ty_ki_chirho(
    vars_chirho: &TyVarSetChirho,
    template_chirho: TypeChirho,
    target_chirho: TypeChirho,
) -> Option<SubstChirho> {
    match_with_chirho(
        &|var_chirho, _| vars_chirho.contains_chirho(var_chirho),
        true,
        empty_subst_chirho(&[template_chirho], &[target_chirho]),
        &[template_chirho],
        &[target_chirho],
    )
}

fn empty_subst_chirho(
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> SubstChirho {
    SubstChirho::empty_chirho(in_scope_chirho(templates_chirho, targets_chirho))
}

fn in_scope_chirho(left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) -> InScopeSetChirho {
    let mut vars_chirho = ty_co_vars_of_types_chirho(left_chirho);
    vars_chirho.union_chirho(&ty_co_vars_of_types_chirho(right_chirho));
    vars_chirho.into()
}

/// `tc_match_tys_x`.
fn match_x_chirho(
    match_kinds_chirho: bool,
    subst_chirho: SubstChirho,
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    match_with_chirho(
        &always_bind_tv_chirho,
        match_kinds_chirho,
        subst_chirho,
        templates_chirho,
        targets_chirho,
    )
}

fn match_with_chirho(
    bind_tv_chirho: BindTvFunChirho<'_>,
    match_kinds_chirho: bool,
    subst_chirho: SubstChirho,
    templates_chirho: &[TypeChirho],
    targets_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    let mut unifier_chirho = UnifierChirho {
        unifying_chirho: false,
        injective_only_chirho: false,
        bind_tv_chirho,
        bind_fam_chirho: &never_bind_fam_chirho,
        rn_env_chirho: RnEnv2Chirho::default(),
        tv_env_chirho: subst_chirho.tv_env_chirho,
        fam_env_chirho: Vec::new(),
        maybe_apart_chirho: None,
    };
    unifier_chirho
        .start_chirho(match_kinds_chirho, templates_chirho, targets_chirho)
        .ok()?;
    if unifier_chirho.maybe_apart_chirho.is_some() {
        return None;
    }
    Some(SubstChirho {
        in_scope_chirho: subst_chirho.in_scope_chirho,
        tv_env_chirho: unifier_chirho.tv_env_chirho,
    })
}

/// `typesCantMatch`.
pub fn types_cant_match_chirho(pairs_chirho: &[(TypeChirho, TypeChirho)]) -> bool {
    pairs_chirho
        .iter()
        .any(|(left_chirho, right_chirho)| types_are_apart_chirho(*left_chirho, *right_chirho))
}

/// `typesAreApart`: no substitution and no reduction makes them equal.
pub fn types_are_apart_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> bool {
    matches!(
        tc_unify_tys_fg_chirho(
            &always_bind_fam_chirho,
            &always_bind_tv_chirho,
            &[left_chirho],
            &[right_chirho],
        ),
        UnifyResultChirho::SurelyApartChirho
    )
}

/// `tcUnifyTy`.
pub fn tc_unify_ty_chirho(
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Option<SubstChirho> {
    tc_unify_tys_chirho(&always_bind_tv_chirho, &[left_chirho], &[right_chirho])
}

/// `tcUnifyTys`.
pub fn tc_unify_tys_chirho(
    bind_tv_chirho: BindTvFunChirho<'_>,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    tc_unify_tys_fg_chirho(
        &never_bind_fam_chirho,
        bind_tv_chirho,
        left_chirho,
        right_chirho,
    )
    .unifiable_chirho()
}

/// `tcUnifyTysFG`: with the difference between what may be apart and what surely is.
pub fn tc_unify_tys_fg_chirho(
    bind_fam_chirho: BindFamFunChirho<'_>,
    bind_tv_chirho: BindTvFunChirho<'_>,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> UnifyResultChirho {
    unify_fg_chirho(
        false,
        bind_fam_chirho,
        bind_tv_chirho,
        left_chirho,
        right_chirho,
    )
}

/// `tcUnifyFunDeps`: only these variables are replaced, and the kinds agree too. Instances
/// have no type families in them.
pub fn tc_unify_fun_deps_chirho(
    vars_chirho: &TyVarSetChirho,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> Option<SubstChirho> {
    unify_fg_chirho(
        true,
        &never_bind_fam_chirho,
        &|var_chirho, _| vars_chirho.contains_chirho(var_chirho),
        left_chirho,
        right_chirho,
    )
    .unifiable_chirho()
}

/// `tc_unify_tys_fg`.
fn unify_fg_chirho(
    match_kinds_chirho: bool,
    bind_fam_chirho: BindFamFunChirho<'_>,
    bind_tv_chirho: BindTvFunChirho<'_>,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> UnifyResultChirho {
    let mut unifier_chirho = UnifierChirho {
        unifying_chirho: true,
        injective_only_chirho: false,
        bind_tv_chirho,
        bind_fam_chirho,
        rn_env_chirho: RnEnv2Chirho::default(),
        tv_env_chirho: TvSubstEnvChirho::default(),
        fam_env_chirho: Vec::new(),
        maybe_apart_chirho: None,
    };
    if unifier_chirho
        .start_chirho(match_kinds_chirho, left_chirho, right_chirho)
        .is_err()
    {
        return UnifyResultChirho::SurelyApartChirho;
    }
    let subst_chirho = ni_fix_subst_chirho(
        &in_scope_chirho(left_chirho, right_chirho),
        unifier_chirho.tv_env_chirho,
    );
    match unifier_chirho.maybe_apart_chirho {
        Some(reason_chirho) => UnifyResultChirho::MaybeApartChirho(reason_chirho, subst_chirho),
        None => UnifyResultChirho::UnifiableChirho(subst_chirho),
    }
}

/// `tcUnifyTyForInjectivity`: a substitution unless the types are surely apart, looking
/// only at the arguments a family is injective in. It unifies or matches as asked.
pub fn tc_unify_ty_for_injectivity_chirho(
    unifying_chirho: bool,
    in_scope_chirho: InScopeSetChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Option<SubstChirho> {
    let mut unifier_chirho = UnifierChirho {
        unifying_chirho,
        injective_only_chirho: true,
        bind_tv_chirho: &always_bind_tv_chirho,
        bind_fam_chirho: &always_bind_fam_chirho,
        rn_env_chirho: RnEnv2Chirho::default(),
        tv_env_chirho: TvSubstEnvChirho::default(),
        fam_env_chirho: Vec::new(),
        maybe_apart_chirho: None,
    };
    unifier_chirho
        .start_chirho(false, &[left_chirho], &[right_chirho])
        .ok()?;
    Some(if unifying_chirho {
        ni_fix_subst_chirho(&in_scope_chirho, unifier_chirho.tv_env_chirho)
    } else {
        SubstChirho::new_chirho(in_scope_chirho, unifier_chirho.tv_env_chirho)
    })
}

/// `niFixSubst`: the unifier's substitution may replace a variable by something with
/// another it replaces; this one does all of it at once, also in the kinds of the variables
/// that are left.
fn ni_fix_subst_chirho(
    in_scope_chirho: &InScopeSetChirho,
    mut env_chirho: TvSubstEnvChirho,
) -> SubstChirho {
    loop {
        let range_chirho: Vec<_> = env_chirho.values_chirho().copied().collect();
        let (again_chirho, free_chirho): (Vec<_>, Vec<_>) =
            ty_co_vars_of_types_list_chirho(&range_chirho)
                .into_iter()
                .partition(|var_chirho| env_chirho.contains_chirho(*var_chirho));
        let mut subst_chirho = SubstChirho::new_chirho(in_scope_chirho.clone(), env_chirho.clone());
        for var_chirho in scoped_sort_chirho(&free_chirho) {
            let kind_chirho = subst_chirho.subst_ty_unchecked_chirho(var_chirho.kind_chirho());
            let new_chirho = if kind_chirho.same_chirho(var_chirho.kind_chirho()) {
                var_chirho
            } else {
                var_chirho.set_kind_chirho(kind_chirho)
            };
            subst_chirho.extend_chirho(var_chirho, mk_ty_var_ty_chirho(new_chirho));
        }
        if again_chirho.is_empty() {
            return subst_chirho;
        }
        env_chirho = env_chirho
            .map_chirho(|type_chirho| subst_chirho.subst_ty_unchecked_chirho(*type_chirho));
    }
}

/// `SurelyApart`, which ends the work.
struct SurelyApartChirho;

type StepChirho = Result<(), SurelyApartChirho>;

/// `UMEnv` and `UMState`. A variable bound by a `forall` around the types is never
/// replaced, nor is anything replaced by a type that mentions one.
struct UnifierChirho<'a> {
    /// Unifying, and not matching.
    unifying_chirho: bool,
    /// `um_inj_tf`: of a family's arguments, only those it is injective in count.
    injective_only_chirho: bool,
    bind_tv_chirho: BindTvFunChirho<'a>,
    bind_fam_chirho: BindFamFunChirho<'a>,
    rn_env_chirho: RnEnv2Chirho,
    tv_env_chirho: TvSubstEnvChirho,
    /// What families' applications are supposed to be; the last for an application counts.
    fam_env_chirho: Vec<(TyConChirho, &'static [TypeChirho], TypeChirho)>,
    maybe_apart_chirho: Option<MaybeApartReasonChirho>,
}

impl UnifierChirho<'_> {
    /// `tc_unify_tys`.
    fn start_chirho(
        &mut self,
        match_kinds_chirho: bool,
        left_chirho: &[TypeChirho],
        right_chirho: &[TypeChirho],
    ) -> StepChirho {
        if match_kinds_chirho {
            let kinds_chirho = |types_chirho: &[TypeChirho]| -> Vec<_> {
                types_chirho.iter().copied().map(type_kind_chirho).collect()
            };
            self.unify_tys_chirho(&kinds_chirho(left_chirho), &kinds_chirho(right_chirho))?;
        }
        self.unify_tys_chirho(left_chirho, right_chirho)
    }

    /// `maybeApart`.
    fn maybe_apart_chirho(&mut self, reason_chirho: MaybeApartReasonChirho) {
        if self.maybe_apart_chirho != Some(MaybeApartReasonChirho::InfiniteChirho) {
            self.maybe_apart_chirho = Some(reason_chirho);
        }
    }

    fn unify_tys_chirho(
        &mut self,
        left_chirho: &[TypeChirho],
        right_chirho: &[TypeChirho],
    ) -> StepChirho {
        if left_chirho.len() != right_chirho.len() {
            return Err(SurelyApartChirho);
        }
        left_chirho
            .iter()
            .zip(right_chirho)
            .try_for_each(|(l_chirho, r_chirho)| self.unify_ty_chirho(*l_chirho, *r_chirho))
    }

    fn unify_ty_chirho(&mut self, left_chirho: TypeChirho, right_chirho: TypeChirho) -> StepChirho {
        if left_chirho.same_chirho(right_chirho)
            && !left_chirho.has_any_chirho(
                TypeFlagsChirho::TY_VAR_CHIRHO
                    .with_chirho(TypeFlagsChirho::FAMILY_CHIRHO)
                    .with_chirho(TypeFlagsChirho::SYNONYM_CHIRHO),
            )
        {
            return Ok(());
        }
        if let (
            TypeNodeChirho::TyConAppChirho(l_con_chirho, []),
            TypeNodeChirho::TyConAppChirho(r_con_chirho, []),
        ) = (left_chirho.node_chirho(), right_chirho.node_chirho())
            && l_con_chirho == r_con_chirho
        {
            return Ok(());
        }
        if let Some(left_chirho) = core_view_chirho(left_chirho) {
            return self.unify_ty_chirho(left_chirho, right_chirho);
        }
        if let Some(right_chirho) = core_view_chirho(right_chirho) {
            return self.unify_ty_chirho(left_chirho, right_chirho);
        }
        let is_app_chirho = |type_chirho: TypeChirho| {
            matches!(type_chirho.node_chirho(), TypeNodeChirho::AppTyChirho(..))
        };
        if (is_app_chirho(left_chirho) || is_app_chirho(right_chirho))
            && let Some(done_chirho) = self.split_apps_chirho(left_chirho, right_chirho)
        {
            return done_chirho;
        }
        match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
            (TypeNodeChirho::LitTyChirho(l_chirho), TypeNodeChirho::LitTyChirho(r_chirho))
                if l_chirho == r_chirho =>
            {
                Ok(())
            }
            (
                TypeNodeChirho::ForAllTyChirho(l_bndr_chirho, l_body_chirho),
                TypeNodeChirho::ForAllTyChirho(r_bndr_chirho, r_body_chirho),
            ) => {
                self.unify_ty_chirho(l_bndr_chirho.kind_chirho(), r_bndr_chirho.kind_chirho())?;
                self.rn_env_chirho
                    .bind_chirho(l_bndr_chirho.var_chirho, r_bndr_chirho.var_chirho);
                let done_chirho = self.unify_ty_chirho(l_body_chirho, r_body_chirho);
                self.rn_env_chirho.unbind_chirho();
                done_chirho
            }
            (TypeNodeChirho::TyVarTyChirho(var_chirho), _) => {
                self.var_chirho(true, var_chirho, right_chirho)
            }
            (_, TypeNodeChirho::TyVarTyChirho(var_chirho)) if self.unifying_chirho => self
                .swapped_chirho(|self_chirho| {
                    self_chirho.var_chirho(true, var_chirho, left_chirho)
                }),
            _ => self.unify_ty_con_apps_chirho(left_chirho, right_chirho),
        }
    }

    /// With the two sides of what is around the types exchanged.
    fn swapped_chirho(&mut self, do_chirho: impl FnOnce(&mut Self) -> StepChirho) -> StepChirho {
        self.rn_env_chirho.swap_chirho();
        let done_chirho = do_chirho(self);
        self.rn_env_chirho.swap_chirho();
        done_chirho
    }

    /// The last clause of `unify_ty`: neither type is a variable.
    fn unify_ty_con_apps_chirho(
        &mut self,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> StepChirho {
        if let Some((con_chirho, args_chirho)) = is_sat_ty_fam_app_chirho(left_chirho) {
            return self.family_chirho(true, con_chirho, args_chirho, right_chirho);
        }
        if self.unifying_chirho
            && let Some((con_chirho, args_chirho)) = is_sat_ty_fam_app_chirho(right_chirho)
        {
            return self.swapped_chirho(|self_chirho| {
                self_chirho.family_chirho(true, con_chirho, args_chirho, left_chirho)
            });
        }
        let l_app_chirho = split_ty_con_app_maybe_chirho(left_chirho);
        let r_app_chirho = split_ty_con_app_maybe_chirho(right_chirho);
        let is_family_chirho = |app_chirho: &Option<(TyConChirho, _)>| {
            app_chirho
                .as_ref()
                .is_some_and(|(con_chirho, _)| con_chirho.is_type_family_ty_con_chirho())
        };
        if is_family_chirho(&l_app_chirho) || is_family_chirho(&r_app_chirho) {
            // A family at more arguments than it takes: the last one is no part of what the
            // family has to reduce.
            return self
                .split_apps_chirho(left_chirho, right_chirho)
                .unwrap_or(Err(SurelyApartChirho));
        }
        if let (Some((l_con_chirho, l_args_chirho)), Some((r_con_chirho, r_args_chirho))) =
            (&l_app_chirho, &r_app_chirho)
        {
            if l_con_chirho == r_con_chirho {
                return self.unify_tys_chirho(l_args_chirho, r_args_chirho);
            }
            let prims_chirho = [
                Some(TyConKeyChirho::TypePrimKeyChirho),
                Some(TyConKeyChirho::ConstraintPrimKeyChirho),
            ];
            if prims_chirho.contains(&l_con_chirho.key_chirho())
                && prims_chirho.contains(&r_con_chirho.key_chirho())
            {
                self.maybe_apart_chirho(MaybeApartReasonChirho::TypeVsConstraintChirho);
                return Ok(());
            }
        }
        if let (TypeNodeChirho::FunTyChirho { .. }, TypeNodeChirho::FunTyChirho { .. }) =
            (left_chirho.node_chirho(), right_chirho.node_chirho())
        {
            // Two different arrows.
            self.maybe_apart_chirho(MaybeApartReasonChirho::TypeVsConstraintChirho);
            return Ok(());
        }
        Err(SurelyApartChirho)
    }

    /// `unify_ty_app`, if both types are applications: the functions before the arguments,
    /// whose kinds they decide.
    fn split_apps_chirho(
        &mut self,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> Option<StepChirho> {
        let (l_fun_chirho, l_arg_chirho) = tc_split_app_ty_no_view_maybe_chirho(left_chirho)?;
        let (r_fun_chirho, r_arg_chirho) = tc_split_app_ty_no_view_maybe_chirho(right_chirho)?;
        Some(self.unify_app_chirho((l_fun_chirho, l_arg_chirho), (r_fun_chirho, r_arg_chirho)))
    }

    fn unify_app_chirho(
        &mut self,
        (mut left_chirho, l_arg_chirho): (TypeChirho, TypeChirho),
        (mut right_chirho, r_arg_chirho): (TypeChirho, TypeChirho),
    ) -> StepChirho {
        // The last argument first.
        let mut l_args_chirho = vec![l_arg_chirho];
        let mut r_args_chirho = vec![r_arg_chirho];
        while let (Some((l_fun_chirho, l_arg_chirho)), Some((r_fun_chirho, r_arg_chirho))) = (
            split_app_ty_no_view_maybe_chirho(left_chirho),
            split_app_ty_no_view_maybe_chirho(right_chirho),
        ) {
            left_chirho = l_fun_chirho;
            l_args_chirho.push(l_arg_chirho);
            right_chirho = r_fun_chirho;
            r_args_chirho.push(r_arg_chirho);
        }
        self.unify_ty_chirho(
            type_kind_chirho(left_chirho),
            type_kind_chirho(right_chirho),
        )?;
        self.unify_ty_chirho(left_chirho, right_chirho)?;
        l_args_chirho.reverse();
        r_args_chirho.reverse();
        self.unify_tys_chirho(&l_args_chirho, &r_args_chirho)
    }

    /// `uVarOrFam` for a variable. `may_swap_chirho` until the other side has been tried as
    /// the one to replace.
    fn var_chirho(
        &mut self,
        may_swap_chirho: bool,
        var_chirho: TyVarChirho,
        type_chirho: TypeChirho,
    ) -> StepChirho {
        let place_chirho = self.rn_env_chirho.left_chirho(var_chirho);
        let is_free_chirho = place_chirho == RnVarChirho::FreeChirho(var_chirho);
        if is_free_chirho
            && let Some(known_chirho) = self.tv_env_chirho.get_chirho(var_chirho).copied()
        {
            return if self.unifying_chirho {
                self.unify_ty_chirho(known_chirho, type_chirho)
            } else if eq_type_chirho(known_chirho, type_chirho) {
                Ok(())
            } else {
                Err(SurelyApartChirho)
            };
        }
        let bindable_chirho = is_free_chirho && (self.bind_tv_chirho)(var_chirho, type_chirho);
        if let TypeNodeChirho::TyVarTyChirho(other_chirho) = type_chirho.node_chirho()
            && place_chirho == self.rn_env_chirho.right_chirho(other_chirho)
        {
            if !self.unifying_chirho && bindable_chirho {
                self.tv_env_chirho.insert_chirho(var_chirho, type_chirho);
            }
            return Ok(());
        }
        let occurs_chirho = self.unifying_chirho
            && self.occurs_check_chirho(
                self.under_forall_chirho(),
                CanEqLhsChirho::TyVarLhsChirho(var_chirho),
                type_chirho,
            );
        if bindable_chirho && !self.mentions_bound_right_chirho(type_chirho) && !occurs_chirho {
            self.tv_env_chirho.insert_chirho(var_chirho, type_chirho);
            return Ok(());
        }
        if let Some(done_chirho) = self.try_swapped_chirho(
            may_swap_chirho,
            type_chirho,
            mk_ty_var_ty_chirho(var_chirho),
        ) {
            return done_chirho;
        }
        if occurs_chirho {
            self.maybe_apart_chirho(MaybeApartReasonChirho::InfiniteChirho);
            return Ok(());
        }
        Err(SurelyApartChirho)
    }

    /// `uVarOrFam` for a saturated type family's application.
    fn family_chirho(
        &mut self,
        may_swap_chirho: bool,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
        type_chirho: TypeChirho,
    ) -> StepChirho {
        if !self.under_forall_chirho()
            && let Some(known_chirho) = self.lookup_fam_env_chirho(con_chirho, args_chirho)
        {
            if self.unifying_chirho {
                return self.unify_ty_chirho(known_chirho, type_chirho);
            }
            if !eq_type_chirho(known_chirho, type_chirho) {
                self.maybe_apart_chirho(MaybeApartReasonChirho::TypeFamilyChirho);
            }
            return Ok(());
        }
        if let Some((other_chirho, other_args_chirho)) = is_sat_ty_fam_app_chirho(type_chirho)
            && con_chirho == other_chirho
        {
            return self.fam_fam_chirho(con_chirho, args_chirho, other_args_chirho);
        }
        if self.under_forall_chirho() {
            self.maybe_apart_chirho(MaybeApartReasonChirho::TypeFamilyChirho);
            return Ok(());
        }
        if (self.bind_fam_chirho)(con_chirho, args_chirho, type_chirho) {
            let lhs_chirho = CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho);
            if self.occurs_check_chirho(false, lhs_chirho, type_chirho) {
                self.maybe_apart_chirho(MaybeApartReasonChirho::InfiniteChirho);
            } else {
                self.fam_env_chirho
                    .push((con_chirho, args_chirho, type_chirho));
                self.maybe_apart_chirho(MaybeApartReasonChirho::TypeFamilyChirho);
            }
            return Ok(());
        }
        self.try_swapped_chirho(
            may_swap_chirho,
            type_chirho,
            mk_ty_con_app_chirho(con_chirho, args_chirho),
        )
        .unwrap_or(Err(SurelyApartChirho))
    }

    /// `go IsSwapped`: the right side as the one to replace, if it is one that can be.
    fn try_swapped_chirho(
        &mut self,
        may_swap_chirho: bool,
        lhs_chirho: TypeChirho,
        type_chirho: TypeChirho,
    ) -> Option<StepChirho> {
        if !self.unifying_chirho || !may_swap_chirho {
            return None;
        }
        let lhs_chirho = CanEqLhsChirho::new_chirho(lhs_chirho)?;
        Some(self.swapped_chirho(|self_chirho| match lhs_chirho {
            CanEqLhsChirho::TyVarLhsChirho(var_chirho) => {
                self_chirho.var_chirho(false, var_chirho, type_chirho)
            }
            CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
                self_chirho.family_chirho(false, con_chirho, args_chirho, type_chirho)
            }
        }))
    }

    /// `go_fam_fam`: two applications of one family.
    fn fam_fam_chirho(
        &mut self,
        con_chirho: TyConChirho,
        l_args_chirho: &'static [TypeChirho],
        r_args_chirho: &'static [TypeChirho],
    ) -> StepChirho {
        self.bind_fam_if_possible_chirho(con_chirho, l_args_chirho, r_args_chirho);
        let injectivity_chirho = con_chirho.ty_con_injectivity_info_chirho();
        let is_injective_chirho = |index_chirho: usize| match &injectivity_chirho {
            InjectivityChirho::NotInjectiveChirho => false,
            InjectivityChirho::InjectiveChirho(flags_chirho) => flags_chirho[index_chirho],
        };
        let side_chirho = |args_chirho: &[TypeChirho], injective_chirho: bool| -> Vec<_> {
            args_chirho
                .iter()
                .enumerate()
                .filter(|(index_chirho, _)| is_injective_chirho(*index_chirho) == injective_chirho)
                .map(|(_, arg_chirho)| *arg_chirho)
                .collect()
        };
        self.unify_tys_chirho(
            &side_chirho(l_args_chirho, true),
            &side_chirho(r_args_chirho, true),
        )?;
        if !self.injective_only_chirho {
            self.dont_be_so_sure_chirho(
                &side_chirho(l_args_chirho, false),
                &side_chirho(r_args_chirho, false),
            );
        }
        Ok(())
    }

    fn bind_fam_if_possible_chirho(
        &mut self,
        con_chirho: TyConChirho,
        l_args_chirho: &'static [TypeChirho],
        r_args_chirho: &'static [TypeChirho],
    ) {
        if !self.unifying_chirho || self.under_forall_chirho() {
            return;
        }
        for (args_chirho, rhs_args_chirho) in [
            (l_args_chirho, r_args_chirho),
            (r_args_chirho, l_args_chirho),
        ] {
            let rhs_chirho = mk_ty_con_app_chirho(con_chirho, rhs_args_chirho);
            if (self.bind_fam_chirho)(con_chirho, args_chirho, rhs_chirho) {
                let lhs_chirho = CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho);
                if !self.occurs_check_chirho(false, lhs_chirho, rhs_chirho) {
                    self.fam_env_chirho
                        .push((con_chirho, args_chirho, rhs_chirho));
                }
                return;
            }
        }
    }

    /// `don'tBeSoSure`, for a family's arguments: the family may give the same for
    /// different ones.
    fn dont_be_so_sure_chirho(&mut self, left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) {
        let tv_env_chirho = self.tv_env_chirho.clone();
        let fam_count_chirho = self.fam_env_chirho.len();
        let maybe_apart_chirho = self.maybe_apart_chirho;
        if self.unify_tys_chirho(left_chirho, right_chirho).is_err() {
            self.tv_env_chirho = tv_env_chirho;
            self.fam_env_chirho.truncate(fam_count_chirho);
            self.maybe_apart_chirho = maybe_apart_chirho;
            self.maybe_apart_chirho(MaybeApartReasonChirho::TypeFamilyChirho);
        }
    }

    fn under_forall_chirho(&self) -> bool {
        !self.rn_env_chirho.is_empty_chirho()
    }

    /// `mentionsForAllBoundTyVarsR`.
    fn mentions_bound_right_chirho(&self, type_chirho: TypeChirho) -> bool {
        self.under_forall_chirho()
            && ty_co_vars_of_type_chirho(type_chirho)
                .iter_chirho()
                .any(|var_chirho| self.rn_env_chirho.binds_right_chirho(var_chirho))
    }

    /// `lookupFamEnv`.
    fn lookup_fam_env_chirho(
        &self,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<TypeChirho> {
        self.fam_env_chirho
            .iter()
            .rev()
            .find(|(known_chirho, known_args_chirho, _)| {
                *known_chirho == con_chirho && eq_types_chirho(known_args_chirho, args_chirho)
            })
            .map(|(_, _, type_chirho)| *type_chirho)
    }

    /// `uOccursCheck`: whether replacing `lhs_chirho` by the type would go on for ever, with
    /// what has been replaced already.
    fn occurs_check_chirho(
        &self,
        under_chirho: bool,
        lhs_chirho: CanEqLhsChirho,
        type_chirho: TypeChirho,
    ) -> bool {
        if let Some(type_chirho) = core_view_chirho(type_chirho) {
            return self.occurs_check_chirho(under_chirho, lhs_chirho, type_chirho);
        }
        let go_chirho = |type_chirho: TypeChirho| {
            self.occurs_check_chirho(under_chirho, lhs_chirho, type_chirho)
        };
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                match self.tv_env_chirho.get_chirho(var_chirho) {
                    Some(known_chirho) => go_chirho(*known_chirho),
                    None => {
                        matches!(lhs_chirho, CanEqLhsChirho::TyVarLhsChirho(lhs_chirho)
                            if lhs_chirho == var_chirho)
                            || go_chirho(var_chirho.kind_chirho())
                    }
                }
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                go_chirho(function_chirho) || go_chirho(argument_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => false,
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => go_chirho(ft_mult_chirho) || go_chirho(ft_arg_chirho) || go_chirho(ft_res_chirho),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                go_chirho(binder_chirho.kind_chirho())
                    || matches!(lhs_chirho, CanEqLhsChirho::TyVarLhsChirho(lhs_var_chirho)
                        if lhs_var_chirho != binder_chirho.var_chirho
                            && self.occurs_check_chirho(true, lhs_chirho, body_chirho))
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                let arity_chirho = con_chirho.ty_con_arity_chirho();
                if args_chirho.len() >= arity_chirho && con_chirho.is_type_family_ty_con_chirho() {
                    let (own_chirho, rest_chirho) = args_chirho.split_at(arity_chirho);
                    if !under_chirho
                        && let Some(known_chirho) =
                            self.lookup_fam_env_chirho(con_chirho, own_chirho)
                    {
                        return go_chirho(known_chirho)
                            || rest_chirho.iter().copied().any(go_chirho);
                    }
                    if let CanEqLhsChirho::TyFamLhsChirho(lhs_con_chirho, lhs_args_chirho) =
                        lhs_chirho
                        && tc_eq_ty_con_apps_chirho(
                            (con_chirho, args_chirho),
                            (lhs_con_chirho, lhs_args_chirho),
                        )
                    {
                        return true;
                    }
                }
                args_chirho.iter().copied().any(go_chirho)
            }
        }
    }
}
