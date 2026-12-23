// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Equality and order of types: `compiler/GHC/Core/TyCo/Compare.hs`.
//!
//! GHC compares the kinds of the two types as well where a cast could hide a difference.
//! Without casts types that are equal have equal kinds.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cmp::Ordering;

use super::rep_chirho::{TyLitChirho, TypeChirho, TypeFlagsChirho, TypeNodeChirho};
use super::var_chirho::{ForAllTyBinderChirho, TyVarChirho};
use super::{
    core_view_chirho, is_levity_ty_chirho, is_multiplicity_ty_chirho, is_runtime_rep_ty_chirho,
    split_app_ty_no_view_maybe_chirho, tc_split_app_ty_no_view_maybe_chirho,
};
use crate::checker_chirho::things_chirho::TyConChirho;

/// `RnEnv2`: the bound variables of two types walked side by side. GHC gives each pair a
/// new variable; here the place of the pair does.
#[derive(Clone, Default, Debug)]
pub struct RnEnv2Chirho {
    pairs_chirho: Vec<(TyVarChirho, TyVarChirho)>,
}

/// A variable as the environment sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RnVarChirho {
    /// Bound by this pair, counted from the outermost.
    BoundChirho(usize),
    FreeChirho(TyVarChirho),
}

impl RnEnv2Chirho {
    /// `rnBndr2`.
    pub fn bind_chirho(&mut self, left_chirho: TyVarChirho, right_chirho: TyVarChirho) {
        self.pairs_chirho.push((left_chirho, right_chirho));
    }

    pub fn unbind_chirho(&mut self) {
        self.pairs_chirho.pop();
    }

    /// `rnOccL`.
    pub fn left_chirho(&self, var_chirho: TyVarChirho) -> RnVarChirho {
        self.pairs_chirho
            .iter()
            .rposition(|(left_chirho, _)| *left_chirho == var_chirho)
            .map_or(
                RnVarChirho::FreeChirho(var_chirho),
                RnVarChirho::BoundChirho,
            )
    }

    /// `rnOccR`.
    pub fn right_chirho(&self, var_chirho: TyVarChirho) -> RnVarChirho {
        self.pairs_chirho
            .iter()
            .rposition(|(_, right_chirho)| *right_chirho == var_chirho)
            .map_or(
                RnVarChirho::FreeChirho(var_chirho),
                RnVarChirho::BoundChirho,
            )
    }

    /// `inRnEnvL`.
    pub fn binds_left_chirho(&self, var_chirho: TyVarChirho) -> bool {
        matches!(self.left_chirho(var_chirho), RnVarChirho::BoundChirho(_))
    }

    /// `inRnEnvR`.
    pub fn binds_right_chirho(&self, var_chirho: TyVarChirho) -> bool {
        matches!(self.right_chirho(var_chirho), RnVarChirho::BoundChirho(_))
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.pairs_chirho.is_empty()
    }

    /// `rnSwap`.
    pub fn swap_chirho(&mut self) {
        for (left_chirho, right_chirho) in &mut self.pairs_chirho {
            std::mem::swap(left_chirho, right_chirho);
        }
    }
}

/// GHC's `SynFlag` and `MultiplicityFlag`.
#[derive(Clone, Copy)]
struct EqFlagsChirho {
    expand_synonyms_chirho: bool,
    respect_multiplicities_chirho: bool,
}

/// `eqType`, `tcEqType`.
pub fn eq_type_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> bool {
    eq_type_x_chirho(&mut RnEnv2Chirho::default(), left_chirho, right_chirho)
}

/// `eqTypeX`.
pub fn eq_type_x_chirho(
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> bool {
    let flags_chirho = EqFlagsChirho {
        expand_synonyms_chirho: true,
        respect_multiplicities_chirho: true,
    };
    generic_eq_type_chirho(flags_chirho, env_chirho, left_chirho, right_chirho)
}

/// `eqTypeIgnoringMultiplicity`.
pub fn eq_type_ignoring_multiplicity_chirho(
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> bool {
    let flags_chirho = EqFlagsChirho {
        expand_synonyms_chirho: true,
        respect_multiplicities_chirho: false,
    };
    let env_chirho = &mut RnEnv2Chirho::default();
    generic_eq_type_chirho(flags_chirho, env_chirho, left_chirho, right_chirho)
}

/// `pickyEqType`: tells a type synonym from what it stands for.
pub fn picky_eq_type_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> bool {
    let flags_chirho = EqFlagsChirho {
        expand_synonyms_chirho: false,
        respect_multiplicities_chirho: true,
    };
    let env_chirho = &mut RnEnv2Chirho::default();
    generic_eq_type_chirho(flags_chirho, env_chirho, left_chirho, right_chirho)
}

/// `eqTypes`.
pub fn eq_types_chirho(left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) -> bool {
    left_chirho.len() == right_chirho.len()
        && left_chirho
            .iter()
            .zip(right_chirho)
            .all(|(l_chirho, r_chirho)| eq_type_chirho(*l_chirho, *r_chirho))
}

/// `tcEqTyConApps`.
pub fn tc_eq_ty_con_apps_chirho(
    left_chirho: (TyConChirho, &[TypeChirho]),
    right_chirho: (TyConChirho, &[TypeChirho]),
) -> bool {
    left_chirho.0 == right_chirho.0
        && left_chirho
            .1
            .iter()
            .zip(right_chirho.1)
            .all(|(l_chirho, r_chirho)| eq_type_chirho(*l_chirho, *r_chirho))
}

/// `eqVarBndrs`: goes under both lists if their kinds agree.
#[must_use]
pub fn eq_var_bndrs_chirho(
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: &[TyVarChirho],
    right_chirho: &[TyVarChirho],
) -> bool {
    left_chirho.len() == right_chirho.len()
        && left_chirho
            .iter()
            .zip(right_chirho)
            .all(|(l_chirho, r_chirho)| {
                let same_chirho =
                    eq_type_x_chirho(env_chirho, l_chirho.kind_chirho(), r_chirho.kind_chirho());
                env_chirho.bind_chirho(*l_chirho, *r_chirho);
                same_chirho
            })
}

/// `generic_eq_type_x`.
fn generic_eq_type_chirho(
    flags_chirho: EqFlagsChirho,
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> bool {
    use TypeNodeChirho::{
        AppTyChirho, ForAllTyChirho, FunTyChirho, LitTyChirho, TyConAppChirho, TyVarTyChirho,
    };
    // The same node is the same type, unless its variables are bound differently.
    if left_chirho.same_chirho(right_chirho)
        && (env_chirho.is_empty_chirho()
            || !left_chirho.has_any_chirho(TypeFlagsChirho::TY_VAR_CHIRHO))
    {
        return true;
    }
    let all_chirho =
        |env_chirho: &mut RnEnv2Chirho, left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]| {
            left_chirho.len() == right_chirho.len()
                && left_chirho
                    .iter()
                    .zip(right_chirho)
                    .all(|(l_chirho, r_chirho)| {
                        generic_eq_type_chirho(flags_chirho, env_chirho, *l_chirho, *r_chirho)
                    })
        };
    if let (
        TyConAppChirho(left_con_chirho, left_args_chirho),
        TyConAppChirho(right_con_chirho, right_args_chirho),
    ) = (left_chirho.node_chirho(), right_chirho.node_chirho())
        && left_con_chirho == right_con_chirho
        && !left_con_chirho.is_forgetful_syn_ty_con_chirho()
    {
        return all_chirho(env_chirho, left_args_chirho, right_args_chirho);
    }
    if flags_chirho.expand_synonyms_chirho {
        if let Some(left_chirho) = core_view_chirho(left_chirho) {
            return generic_eq_type_chirho(flags_chirho, env_chirho, left_chirho, right_chirho);
        }
        if let Some(right_chirho) = core_view_chirho(right_chirho) {
            return generic_eq_type_chirho(flags_chirho, env_chirho, left_chirho, right_chirho);
        }
    }
    match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
        (
            TyConAppChirho(left_con_chirho, left_args_chirho),
            TyConAppChirho(right_con_chirho, right_args_chirho),
        ) => {
            left_con_chirho == right_con_chirho
                && all_chirho(env_chirho, left_args_chirho, right_args_chirho)
        }
        (TyVarTyChirho(left_var_chirho), TyVarTyChirho(right_var_chirho)) => {
            env_chirho.left_chirho(left_var_chirho) == env_chirho.right_chirho(right_var_chirho)
        }
        (LitTyChirho(left_chirho), LitTyChirho(right_chirho)) => left_chirho == right_chirho,
        (
            FunTyChirho {
                ft_mult_chirho: left_mult_chirho,
                ft_arg_chirho: left_arg_chirho,
                ft_res_chirho: left_res_chirho,
                ..
            },
            FunTyChirho {
                ft_mult_chirho: right_mult_chirho,
                ft_arg_chirho: right_arg_chirho,
                ft_res_chirho: right_res_chirho,
                ..
            },
        ) => {
            all_chirho(
                env_chirho,
                &[left_arg_chirho, left_res_chirho],
                &[right_arg_chirho, right_res_chirho],
            ) && (!flags_chirho.respect_multiplicities_chirho
                || all_chirho(env_chirho, &[left_mult_chirho], &[right_mult_chirho]))
        }
        (AppTyChirho(left_fun_chirho, left_arg_chirho), _) => tc_split_app_ty_no_view_maybe_chirho(
            right_chirho,
        )
        .is_some_and(|(right_fun_chirho, right_arg_chirho)| {
            all_chirho(
                env_chirho,
                &[left_fun_chirho, left_arg_chirho],
                &[right_fun_chirho, right_arg_chirho],
            )
        }),
        (_, AppTyChirho(right_fun_chirho, right_arg_chirho)) => {
            tc_split_app_ty_no_view_maybe_chirho(left_chirho).is_some_and(
                |(left_fun_chirho, left_arg_chirho)| {
                    all_chirho(
                        env_chirho,
                        &[left_fun_chirho, left_arg_chirho],
                        &[right_fun_chirho, right_arg_chirho],
                    )
                },
            )
        }
        (
            ForAllTyChirho(left_binder_chirho, left_body_chirho),
            ForAllTyChirho(right_binder_chirho, right_body_chirho),
        ) => {
            if !left_binder_chirho
                .flag_chirho
                .eq_vis_chirho(right_binder_chirho.flag_chirho)
                || !generic_eq_type_chirho(
                    flags_chirho,
                    env_chirho,
                    left_binder_chirho.kind_chirho(),
                    right_binder_chirho.kind_chirho(),
                )
            {
                return false;
            }
            env_chirho.bind_chirho(
                left_binder_chirho.var_chirho,
                right_binder_chirho.var_chirho,
            );
            let equal_chirho = generic_eq_type_chirho(
                flags_chirho,
                env_chirho,
                left_body_chirho,
                right_body_chirho,
            );
            env_chirho.unbind_chirho();
            equal_chirho
        }
        _ => false,
    }
}

/// `nonDetCmpType`: some order in which equal types are equal. Uniques are given out in one
/// order here, so that a run of the compiler repeated gives the order again.
pub fn cmp_type_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> Ordering {
    cmp_type_x_chirho(&mut RnEnv2Chirho::default(), left_chirho, right_chirho)
}

/// `nonDetCmpTypes`.
pub fn cmp_types_chirho(left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) -> Ordering {
    let env_chirho = &mut RnEnv2Chirho::default();
    cmp_types_x_chirho(env_chirho, left_chirho, right_chirho)
}

fn cmp_types_x_chirho(
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> Ordering {
    for (l_chirho, r_chirho) in left_chirho.iter().zip(right_chirho) {
        let order_chirho = cmp_type_x_chirho(env_chirho, *l_chirho, *r_chirho);
        if order_chirho.is_ne() {
            return order_chirho;
        }
    }
    left_chirho.len().cmp(&right_chirho.len())
}

fn cmp_var_chirho(left_chirho: RnVarChirho, right_chirho: RnVarChirho) -> Ordering {
    use RnVarChirho::{BoundChirho, FreeChirho};
    match (left_chirho, right_chirho) {
        (BoundChirho(left_chirho), BoundChirho(right_chirho)) => left_chirho.cmp(&right_chirho),
        (BoundChirho(_), FreeChirho(_)) => Ordering::Less,
        (FreeChirho(_), BoundChirho(_)) => Ordering::Greater,
        (FreeChirho(left_chirho), FreeChirho(right_chirho)) => left_chirho
            .unique_chirho()
            .cmp(&right_chirho.unique_chirho()),
    }
}

fn cmp_literal_chirho(left_chirho: TyLitChirho, right_chirho: TyLitChirho) -> Ordering {
    use TyLitChirho::{CharTyLitChirho, NumTyLitChirho, StrTyLitChirho};
    let rank_chirho = |literal_chirho| match literal_chirho {
        NumTyLitChirho(_) => 0,
        StrTyLitChirho(_) => 1,
        CharTyLitChirho(_) => 2,
    };
    match (left_chirho, right_chirho) {
        (NumTyLitChirho(left_chirho), NumTyLitChirho(right_chirho)) => {
            left_chirho.cmp(right_chirho)
        }
        (StrTyLitChirho(left_chirho), StrTyLitChirho(right_chirho)) => {
            left_chirho.cmp(right_chirho)
        }
        (CharTyLitChirho(left_chirho), CharTyLitChirho(right_chirho)) => {
            left_chirho.cmp(&right_chirho)
        }
        _ => rank_chirho(left_chirho).cmp(&rank_chirho(right_chirho)),
    }
}

/// `nonDetCmpTypeX`.
fn cmp_type_x_chirho(
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Ordering {
    use TypeNodeChirho::{
        AppTyChirho, ForAllTyChirho, FunTyChirho, LitTyChirho, TyConAppChirho, TyVarTyChirho,
    };
    if left_chirho.same_chirho(right_chirho)
        && (env_chirho.is_empty_chirho()
            || !left_chirho.has_any_chirho(TypeFlagsChirho::TY_VAR_CHIRHO))
    {
        return Ordering::Equal;
    }
    if let Some(left_chirho) = core_view_chirho(left_chirho) {
        return cmp_type_x_chirho(env_chirho, left_chirho, right_chirho);
    }
    if let Some(right_chirho) = core_view_chirho(right_chirho) {
        return cmp_type_x_chirho(env_chirho, left_chirho, right_chirho);
    }
    match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
        (TyVarTyChirho(left_var_chirho), TyVarTyChirho(right_var_chirho)) => cmp_var_chirho(
            env_chirho.left_chirho(left_var_chirho),
            env_chirho.right_chirho(right_var_chirho),
        ),
        (
            ForAllTyChirho(left_binder_chirho, left_body_chirho),
            ForAllTyChirho(right_binder_chirho, right_body_chirho),
        ) => right_binder_chirho
            .flag_chirho
            .is_visible_chirho()
            .cmp(&left_binder_chirho.flag_chirho.is_visible_chirho())
            .then_with(|| {
                cmp_type_x_chirho(
                    env_chirho,
                    left_binder_chirho.kind_chirho(),
                    right_binder_chirho.kind_chirho(),
                )
            })
            .then_with(|| {
                env_chirho.bind_chirho(
                    left_binder_chirho.var_chirho,
                    right_binder_chirho.var_chirho,
                );
                let order_chirho =
                    cmp_type_x_chirho(env_chirho, left_body_chirho, right_body_chirho);
                env_chirho.unbind_chirho();
                order_chirho
            }),
        (
            FunTyChirho {
                ft_mult_chirho: left_mult_chirho,
                ft_arg_chirho: left_arg_chirho,
                ft_res_chirho: left_res_chirho,
                ..
            },
            FunTyChirho {
                ft_mult_chirho: right_mult_chirho,
                ft_arg_chirho: right_arg_chirho,
                ft_res_chirho: right_res_chirho,
                ..
            },
        ) => cmp_types_x_chirho(
            env_chirho,
            &[left_arg_chirho, left_res_chirho, left_mult_chirho],
            &[right_arg_chirho, right_res_chirho, right_mult_chirho],
        ),
        (
            TyConAppChirho(left_con_chirho, left_args_chirho),
            TyConAppChirho(right_con_chirho, right_args_chirho),
        ) => left_con_chirho
            .unique_chirho()
            .cmp(&right_con_chirho.unique_chirho())
            .then_with(|| cmp_types_x_chirho(env_chirho, left_args_chirho, right_args_chirho)),
        (LitTyChirho(left_chirho), LitTyChirho(right_chirho)) => {
            cmp_literal_chirho(left_chirho, right_chirho)
        }
        (left_node_chirho, right_node_chirho) => {
            let one_applies_chirho = matches!(left_node_chirho, AppTyChirho(..))
                || matches!(right_node_chirho, AppTyChirho(..));
            if one_applies_chirho
                && let Some((left_fun_chirho, left_arg_chirho)) =
                    split_app_ty_no_view_maybe_chirho(left_chirho)
                && let Some((right_fun_chirho, right_arg_chirho)) =
                    split_app_ty_no_view_maybe_chirho(right_chirho)
            {
                return cmp_types_x_chirho(
                    env_chirho,
                    &[left_fun_chirho, left_arg_chirho],
                    &[right_fun_chirho, right_arg_chirho],
                );
            }
            let rank_chirho = |node_chirho| match node_chirho {
                TyVarTyChirho(_) => 0,
                AppTyChirho(..) => 3,
                LitTyChirho(_) => 4,
                TyConAppChirho(..) => 5,
                FunTyChirho { .. } => 6,
                ForAllTyChirho(..) => 7,
            };
            rank_chirho(left_node_chirho).cmp(&rank_chirho(right_node_chirho))
        }
    }
}

/// `mayLookIdentical`: whether two types can print the same way, although they differ in
/// what is not printed by default. A message about them then says more.
pub fn may_look_identical_chirho(left_chirho: TypeChirho, right_chirho: TypeChirho) -> bool {
    look_chirho(&mut RnEnv2Chirho::default(), left_chirho, right_chirho)
}

/// `isDefaultableBndr`.
fn is_defaultable_bndr_chirho(binder_chirho: ForAllTyBinderChirho) -> bool {
    let kind_chirho = binder_chirho.kind_chirho();
    binder_chirho.flag_chirho.is_invisible_chirho()
        && (is_levity_ty_chirho(kind_chirho)
            || is_runtime_rep_ty_chirho(kind_chirho)
            || is_multiplicity_ty_chirho(kind_chirho))
}

fn look_args_chirho(
    env_chirho: &mut RnEnv2Chirho,
    con_chirho: TyConChirho,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> bool {
    let binders_chirho = con_chirho.ty_con_binders_chirho();
    left_chirho.len() == right_chirho.len()
        && left_chirho.iter().zip(right_chirho).enumerate().all(
            |(index_chirho, (l_chirho, r_chirho))| {
                binders_chirho
                    .get(index_chirho)
                    .is_some_and(|binder_chirho| !binder_chirho.flag_chirho.is_visible_chirho())
                    || look_chirho(env_chirho, *l_chirho, *r_chirho)
            },
        )
}

fn look_chirho(
    env_chirho: &mut RnEnv2Chirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> bool {
    use TypeNodeChirho::{
        AppTyChirho, ForAllTyChirho, FunTyChirho, LitTyChirho, TyConAppChirho, TyVarTyChirho,
    };
    if let (
        TyConAppChirho(left_con_chirho, left_args_chirho),
        TyConAppChirho(right_con_chirho, right_args_chirho),
    ) = (left_chirho.node_chirho(), right_chirho.node_chirho())
        && left_con_chirho == right_con_chirho
        && !left_con_chirho.is_forgetful_syn_ty_con_chirho()
    {
        return look_args_chirho(
            env_chirho,
            left_con_chirho,
            left_args_chirho,
            right_args_chirho,
        );
    }
    if let Some(left_chirho) = core_view_chirho(left_chirho) {
        return look_chirho(env_chirho, left_chirho, right_chirho);
    }
    if let Some(right_chirho) = core_view_chirho(right_chirho) {
        return look_chirho(env_chirho, left_chirho, right_chirho);
    }
    let split_chirho = |env_chirho: &mut RnEnv2Chirho| {
        let (left_fun_chirho, left_arg_chirho) = tc_split_app_ty_no_view_maybe_chirho(left_chirho)?;
        let (right_fun_chirho, right_arg_chirho) =
            tc_split_app_ty_no_view_maybe_chirho(right_chirho)?;
        Some(
            look_chirho(env_chirho, left_fun_chirho, right_fun_chirho)
                && look_chirho(env_chirho, left_arg_chirho, right_arg_chirho),
        )
    };
    match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
        (TyVarTyChirho(left_var_chirho), TyVarTyChirho(right_var_chirho)) => {
            env_chirho.left_chirho(left_var_chirho) == env_chirho.right_chirho(right_var_chirho)
        }
        (LitTyChirho(left_chirho), LitTyChirho(right_chirho)) => left_chirho == right_chirho,
        (
            ForAllTyChirho(left_binder_chirho, left_body_chirho),
            ForAllTyChirho(right_binder_chirho, right_body_chirho),
        ) => {
            env_chirho.bind_chirho(
                left_binder_chirho.var_chirho,
                right_binder_chirho.var_chirho,
            );
            let alike_chirho = left_binder_chirho
                .flag_chirho
                .eq_vis_chirho(right_binder_chirho.flag_chirho)
                && look_chirho(env_chirho, left_body_chirho, right_body_chirho);
            env_chirho.unbind_chirho();
            alike_chirho
        }
        (ForAllTyChirho(binder_chirho, _), _) | (_, ForAllTyChirho(binder_chirho, _)) => {
            is_defaultable_bndr_chirho(binder_chirho)
        }
        (
            FunTyChirho {
                ft_mult_chirho: left_mult_chirho,
                ft_arg_chirho: left_arg_chirho,
                ft_res_chirho: left_res_chirho,
                ..
            },
            FunTyChirho {
                ft_mult_chirho: right_mult_chirho,
                ft_arg_chirho: right_arg_chirho,
                ft_res_chirho: right_res_chirho,
                ..
            },
        ) => {
            look_chirho(env_chirho, left_arg_chirho, right_arg_chirho)
                && look_chirho(env_chirho, left_res_chirho, right_res_chirho)
                && look_chirho(env_chirho, left_mult_chirho, right_mult_chirho)
        }
        (AppTyChirho(..), _) | (_, AppTyChirho(..)) => split_chirho(env_chirho).unwrap_or(false),
        (
            TyConAppChirho(left_con_chirho, left_args_chirho),
            TyConAppChirho(right_con_chirho, right_args_chirho),
        ) => {
            left_con_chirho == right_con_chirho
                && look_args_chirho(
                    env_chirho,
                    left_con_chirho,
                    left_args_chirho,
                    right_args_chirho,
                )
        }
        _ => false,
    }
}
