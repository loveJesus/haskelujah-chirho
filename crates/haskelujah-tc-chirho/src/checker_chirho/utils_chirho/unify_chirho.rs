// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Unification on the fly: what can be solved at once is, and the rest becomes wanted
//! equalities. The middle of `compiler/GHC/Tc/Utils/Unify.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;

use haskelujah_syntax_chirho::hs_chirho::RoleChirho;

use super::unify_check_chirho::{
    SimpleUnifyResultChirho, UnifyCheckCallerChirho, simple_unify_check_chirho,
};
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtChirho, CtLocChirho, CtOriginChirho, RewriterSetChirho, SwapFlagChirho,
    TypeOrKindChirho, TypedThingChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    EqRelChirho, TyConChirho, mk_eq_pred_chirho, ty_con_visibilities_chirho,
};
use crate::checker_chirho::types_chirho::{
    KindChirho, MetaInfoChirho, TyVarChirho, TypeChirho, TypeNodeChirho, core_view_chirho,
    eq_type_chirho, get_ty_var_maybe_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho,
    mk_vis_fun_tys_many_chirho, split_pi_ty_maybe_chirho, type_kind_chirho,
};
use crate::checker_chirho::zonk_chirho::{
    write_meta_ty_var_chirho, zonk_tc_type_chirho, zonk_ty_var_kind_chirho,
};

/// `UnifyEnv`.
#[derive(Clone)]
pub struct UnifyEnvChirho<'u> {
    pub u_role_chirho: RoleChirho,
    pub u_loc_chirho: CtLocChirho,
    pub u_rewriters_chirho: RewriterSetChirho,
    /// The equalities put off.
    pub u_defer_chirho: &'u RefCell<Vec<CtChirho>>,
    /// The variables solved, for the solver.
    pub u_unified_chirho: Option<&'u RefCell<Vec<TyVarChirho>>>,
}

impl UnifyEnvChirho<'_> {
    fn with_role_chirho(&self, u_role_chirho: RoleChirho) -> Self {
        Self {
            u_role_chirho,
            ..self.clone()
        }
    }

    /// `mkKindEnv`.
    fn for_kinds_chirho(&self, left_chirho: TypeChirho, right_chirho: TypeChirho) -> Self {
        Self {
            u_role_chirho: RoleChirho::NominalChirho,
            u_loc_chirho: self.u_loc_chirho.kind_eq_chirho(left_chirho, right_chirho),
            ..self.clone()
        }
    }

    /// For an argument.
    fn for_argument_chirho(&self, visible_chirho: bool, u_role_chirho: RoleChirho) -> Self {
        Self {
            u_role_chirho,
            u_loc_chirho: self.u_loc_chirho.adjust_chirho(visible_chirho, false),
            ..self.clone()
        }
    }
}

/// `isNextTyConArgVisible`.
fn is_next_ty_con_arg_visible_chirho(con_chirho: TyConChirho, before_chirho: usize) -> bool {
    ty_con_visibilities_chirho(con_chirho)
        .get(before_chirho)
        .copied()
        .unwrap_or(true)
}

/// `isNextArgVisible`.
fn is_next_arg_visible_chirho(function_chirho: TypeChirho) -> bool {
    split_pi_ty_maybe_chirho(type_kind_chirho(function_chirho))
        .is_none_or(|(binder_chirho, _)| binder_chirho.is_visible_chirho())
}

/// `lhsPriority`: how willingly the variable is solved.
fn lhs_priority_chirho(var_chirho: TyVarChirho) -> u8 {
    let Some(meta_chirho) = var_chirho.meta_chirho() else {
        return 0;
    };
    if var_chirho.is_ql_inst_ty_var_chirho() {
        return 5;
    }
    match meta_chirho.mtv_info_chirho {
        MetaInfoChirho::CycleBreakerTvChirho => 0,
        MetaInfoChirho::TyVarTvChirho => 1,
        MetaInfoChirho::ConcreteTvChirho(_) => 2,
        MetaInfoChirho::TauTvChirho => 3,
        MetaInfoChirho::RuntimeUnkTvChirho => 4,
    }
}

/// `swapOverTyVars`: whether `a ~ b` is better solved from the right.
pub fn swap_over_ty_vars_chirho(
    is_given_chirho: bool,
    left_chirho: TyVarChirho,
    right_chirho: TyVarChirho,
) -> bool {
    let (left_priority_chirho, right_priority_chirho) = (
        lhs_priority_chirho(left_chirho),
        lhs_priority_chirho(right_chirho),
    );
    if !is_given_chirho && (left_priority_chirho == 0) != (right_priority_chirho == 0) {
        return left_priority_chirho == 0;
    }
    if left_chirho
        .level_chirho()
        .strictly_deeper_than_chirho(right_chirho.level_chirho())
    {
        return false;
    }
    if right_chirho
        .level_chirho()
        .strictly_deeper_than_chirho(left_chirho.level_chirho())
    {
        return true;
    }
    if left_priority_chirho != right_priority_chirho {
        return right_priority_chirho > left_priority_chirho;
    }
    right_chirho.name_chirho().is_system_chirho() && !left_chirho.name_chirho().is_system_chirho()
}

impl TcMChirho<'_> {
    /// `unifyType`: the first type is the actual one, the second the expected one.
    pub fn unify_type_chirho(
        self,
        uo_thing_chirho: Option<TypedThingChirho>,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> CoercionChirho {
        self.unify_type_and_emit_chirho(
            TypeOrKindChirho::TypeLevelChirho,
            CtOriginChirho::TypeEqOriginChirho {
                uo_actual_chirho: actual_chirho,
                uo_expected_chirho: expected_chirho,
                uo_thing_chirho,
                uo_visible_chirho: true,
            },
            actual_chirho,
            expected_chirho,
        )
    }

    /// `unifyInvisibleType`.
    pub fn unify_invisible_type_chirho(
        self,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> CoercionChirho {
        self.unify_type_and_emit_chirho(
            TypeOrKindChirho::TypeLevelChirho,
            CtOriginChirho::TypeEqOriginChirho {
                uo_actual_chirho: actual_chirho,
                uo_expected_chirho: expected_chirho,
                uo_thing_chirho: None,
                uo_visible_chirho: false,
            },
            actual_chirho,
            expected_chirho,
        )
    }

    /// `unifyTypeET`: the first type is the expected one.
    pub fn unify_type_et_chirho(
        self,
        expected_chirho: TypeChirho,
        actual_chirho: TypeChirho,
    ) -> CoercionChirho {
        self.unify_type_and_emit_chirho(
            TypeOrKindChirho::TypeLevelChirho,
            CtOriginChirho::TypeEqOriginChirho {
                uo_actual_chirho: actual_chirho,
                uo_expected_chirho: expected_chirho,
                uo_thing_chirho: None,
                uo_visible_chirho: true,
            },
            expected_chirho,
            actual_chirho,
        )
    }

    /// `unifyKind`.
    pub fn unify_kind_chirho(
        self,
        uo_thing_chirho: Option<TypedThingChirho>,
        actual_chirho: KindChirho,
        expected_chirho: KindChirho,
    ) -> CoercionChirho {
        self.unify_type_and_emit_chirho(
            TypeOrKindChirho::KindLevelChirho,
            CtOriginChirho::TypeEqOriginChirho {
                uo_actual_chirho: actual_chirho,
                uo_expected_chirho: expected_chirho,
                uo_thing_chirho,
                uo_visible_chirho: true,
            },
            actual_chirho,
            expected_chirho,
        )
    }

    /// `unifyTypeAndEmit`.
    pub fn unify_type_and_emit_chirho(
        self,
        t_or_k_chirho: TypeOrKindChirho,
        origin_chirho: CtOriginChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        let deferred_chirho = RefCell::default();
        let env_chirho = UnifyEnvChirho {
            u_role_chirho: RoleChirho::NominalChirho,
            u_loc_chirho: self.ct_loc_chirho(origin_chirho, Some(t_or_k_chirho)),
            u_rewriters_chirho: RewriterSetChirho::default(),
            u_defer_chirho: &deferred_chirho,
            u_unified_chirho: None,
        };
        let co_chirho = self.u_type_chirho(&env_chirho, left_chirho, right_chirho);
        self.emit_simples_chirho(deferred_chirho.into_inner());
        co_chirho
    }

    /// `uType_defer`.
    fn u_type_defer_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        let evidence_chirho = self.new_wanted_with_chirho(
            env_chirho.u_loc_chirho.clone(),
            env_chirho.u_rewriters_chirho.clone(),
            mk_eq_pred_chirho(
                EqRelChirho::of_role_chirho(env_chirho.u_role_chirho),
                left_chirho,
                right_chirho,
            ),
        );
        let co_chirho = evidence_chirho.coercion_chirho();
        env_chirho
            .u_defer_chirho
            .borrow_mut()
            .push(CtChirho::CNonCanonicalChirho(evidence_chirho));
        co_chirho
    }

    /// `uType`.
    pub fn u_type_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        if left_chirho.same_chirho(right_chirho) {
            return CoercionChirho::ReflChirho;
        }
        if env_chirho.u_role_chirho == RoleChirho::PhantomChirho {
            // Any two types of one kind are equal here.
            let kinds_chirho = env_chirho.for_kinds_chirho(left_chirho, right_chirho);
            return self
                .u_type_chirho(
                    &kinds_chirho,
                    type_kind_chirho(left_chirho),
                    type_kind_chirho(right_chirho),
                )
                .and_chirho(&CoercionChirho::axiom_chirho());
        }
        self.u_type_go_chirho(
            env_chirho,
            (left_chirho, right_chirho),
            left_chirho,
            right_chirho,
        )
    }

    /// The loop of `uType`; the pair is what it began with.
    fn u_type_go_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        whole_chirho: (TypeChirho, TypeChirho),
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        if let TypeNodeChirho::TyVarTyChirho(var_chirho) = left_chirho.node_chirho() {
            return match var_chirho.solution_chirho() {
                Some(solution_chirho) => {
                    self.u_type_chirho(env_chirho, solution_chirho, whole_chirho.1)
                }
                None => self.u_unfilled_var_chirho(
                    env_chirho,
                    SwapFlagChirho::NotSwappedChirho,
                    var_chirho,
                    right_chirho,
                ),
            };
        }
        if let TypeNodeChirho::TyVarTyChirho(var_chirho) = right_chirho.node_chirho() {
            return match var_chirho.solution_chirho() {
                Some(solution_chirho) => {
                    self.u_type_chirho(env_chirho, whole_chirho.0, solution_chirho)
                }
                None => self.u_unfilled_var_chirho(
                    env_chirho,
                    SwapFlagChirho::IsSwappedChirho,
                    var_chirho,
                    left_chirho,
                ),
            };
        }
        if let (
            TypeNodeChirho::TyConAppChirho(left_con_chirho, []),
            TypeNodeChirho::TyConAppChirho(right_con_chirho, []),
        ) = (left_chirho.node_chirho(), right_chirho.node_chirho())
            && left_con_chirho == right_con_chirho
        {
            return CoercionChirho::ReflChirho;
        }
        if let Some(expanded_chirho) = core_view_chirho(left_chirho) {
            return self.u_type_go_chirho(env_chirho, whole_chirho, expanded_chirho, right_chirho);
        }
        if let Some(expanded_chirho) = core_view_chirho(right_chirho) {
            return self.u_type_go_chirho(env_chirho, whole_chirho, left_chirho, expanded_chirho);
        }
        let role_chirho = env_chirho.u_role_chirho;
        let defer_chirho = || {
            if eq_type_chirho(left_chirho, right_chirho) {
                CoercionChirho::ReflChirho
            } else {
                self.u_type_defer_chirho(env_chirho, whole_chirho.0, whole_chirho.1)
            }
        };
        match (left_chirho.node_chirho(), right_chirho.node_chirho()) {
            (
                TypeNodeChirho::FunTyChirho {
                    ft_af_chirho,
                    ft_mult_chirho,
                    ft_arg_chirho,
                    ft_res_chirho,
                },
                TypeNodeChirho::FunTyChirho {
                    ft_af_chirho: right_af_chirho,
                    ft_mult_chirho: right_mult_chirho,
                    ft_arg_chirho: right_arg_chirho,
                    ft_res_chirho: right_res_chirho,
                },
            ) if ft_af_chirho.is_visible_chirho() && ft_af_chirho == right_af_chirho => {
                let mult_chirho = self.u_type_chirho(
                    &env_chirho.with_role_chirho(RoleChirho::NominalChirho),
                    ft_mult_chirho,
                    right_mult_chirho,
                );
                let arg_chirho = self.u_type_chirho(env_chirho, ft_arg_chirho, right_arg_chirho);
                let res_chirho = self.u_type_chirho(env_chirho, ft_res_chirho, right_res_chirho);
                mult_chirho.and_chirho(&arg_chirho).and_chirho(&res_chirho)
            }
            (TypeNodeChirho::TyConAppChirho(con_chirho, _), _)
            | (_, TypeNodeChirho::TyConAppChirho(con_chirho, _))
                if con_chirho.is_type_family_ty_con_chirho() =>
            {
                defer_chirho()
            }
            (
                TypeNodeChirho::TyConAppChirho(con_chirho, left_args_chirho),
                TypeNodeChirho::TyConAppChirho(right_con_chirho, right_args_chirho),
            ) if con_chirho == right_con_chirho
                && left_args_chirho.len() == right_args_chirho.len()
                && con_chirho.is_injective_ty_con_chirho(role_chirho) =>
            {
                let visibilities_chirho = ty_con_visibilities_chirho(con_chirho);
                let visible_chirho = visibilities_chirho
                    .into_iter()
                    .chain(std::iter::repeat(true));
                left_args_chirho
                    .iter()
                    .zip(right_args_chirho)
                    .zip(visible_chirho)
                    .zip(con_chirho.ty_con_roles_x_chirho(role_chirho))
                    .fold(CoercionChirho::ReflChirho, |co_chirho, (((left_chirho, right_chirho), visible_chirho), role_chirho)| {
                        co_chirho.and_chirho(&self.u_type_chirho(&env_chirho.for_argument_chirho(visible_chirho, role_chirho), *left_chirho, *right_chirho))
                    })
            }
            (
                TypeNodeChirho::LitTyChirho(left_chirho),
                TypeNodeChirho::LitTyChirho(right_chirho),
            ) if left_chirho == right_chirho => CoercionChirho::ReflChirho,
            _ if role_chirho != RoleChirho::NominalChirho => defer_chirho(),
            (
                TypeNodeChirho::AppTyChirho(function_chirho, _),
                TypeNodeChirho::AppTyChirho(..) | TypeNodeChirho::TyConAppChirho(..),
            ) => {
                let visible_chirho = is_next_arg_visible_chirho(function_chirho);
                self.u_type_app_chirho(env_chirho, visible_chirho, left_chirho, right_chirho)
                    .unwrap_or_else(defer_chirho)
            }
            (
                TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho),
                TypeNodeChirho::AppTyChirho(..),
            ) if !args_chirho.is_empty() => {
                let visible_chirho =
                    is_next_ty_con_arg_visible_chirho(con_chirho, args_chirho.len() - 1);
                self.u_type_app_chirho(env_chirho, visible_chirho, left_chirho, right_chirho)
                    .unwrap_or_else(defer_chirho)
            }
            _ => defer_chirho(),
        }
    }

    /// `go_app`: the arguments first, then the functions.
    fn u_type_app_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        visible_chirho: bool,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> Option<CoercionChirho> {
        let (left_fun_chirho, left_arg_chirho) = snoc_view_chirho(left_chirho)?;
        let (right_fun_chirho, right_arg_chirho) = snoc_view_chirho(right_chirho)?;
        let visible_chirho = match right_chirho.node_chirho() {
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                is_next_ty_con_arg_visible_chirho(con_chirho, args_chirho.len() - 1)
            }
            _ => visible_chirho,
        };
        let argument_chirho = self.u_type_chirho(
            &env_chirho.for_argument_chirho(visible_chirho, env_chirho.u_role_chirho),
            left_arg_chirho,
            right_arg_chirho,
        );
        Some(
            self.u_type_chirho(env_chirho, left_fun_chirho, right_fun_chirho)
                .and_chirho(&argument_chirho),
        )
    }

    /// `uUnfilledVar`.
    fn u_unfilled_var_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        swapped_chirho: SwapFlagChirho,
        var_chirho: TyVarChirho,
        ty_chirho: TypeChirho,
    ) -> CoercionChirho {
        if env_chirho.u_role_chirho != RoleChirho::NominalChirho {
            let (left_chirho, right_chirho) =
                swapped_chirho.un_swap_chirho(mk_ty_var_ty_chirho(var_chirho), ty_chirho);
            if eq_type_chirho(left_chirho, right_chirho) {
                return CoercionChirho::ReflChirho;
            }
            return self.u_type_defer_chirho(env_chirho, left_chirho, right_chirho);
        }
        let ty_chirho = zonk_tc_type_chirho(ty_chirho);
        match get_ty_var_maybe_chirho(ty_chirho) {
            Some(other_chirho) if other_chirho == var_chirho => CoercionChirho::ReflChirho,
            Some(other_chirho) if swap_over_ty_vars_chirho(false, var_chirho, other_chirho) => {
                let var_chirho = mk_ty_var_ty_chirho(zonk_ty_var_kind_chirho(var_chirho));
                self.u_solve_var_chirho(
                    env_chirho,
                    swapped_chirho.flip_chirho(),
                    other_chirho,
                    var_chirho,
                )
            }
            _ => self.u_solve_var_chirho(env_chirho, swapped_chirho, var_chirho, ty_chirho),
        }
    }

    /// `uUnfilledVar2`.
    fn u_solve_var_chirho(
        self,
        env_chirho: &UnifyEnvChirho<'_>,
        swapped_chirho: SwapFlagChirho,
        var_chirho: TyVarChirho,
        ty_chirho: TypeChirho,
    ) -> CoercionChirho {
        let (left_chirho, right_chirho) =
            swapped_chirho.un_swap_chirho(mk_ty_var_ty_chirho(var_chirho), ty_chirho);
        let check_chirho = simple_unify_check_chirho(
            UnifyCheckCallerChirho::UcOnTheFlyChirho,
            self.level_chirho(),
            var_chirho,
            ty_chirho,
        );
        if check_chirho == SimpleUnifyResultChirho::SucCanUnifyChirho {
            let before_chirho = env_chirho.u_defer_chirho.borrow().len();
            let (left_kind_chirho, right_kind_chirho) = swapped_chirho
                .un_swap_chirho(var_chirho.kind_chirho(), type_kind_chirho(ty_chirho));
            let kinds_chirho = self.u_type_chirho(
                &env_chirho.for_kinds_chirho(left_chirho, right_chirho),
                left_kind_chirho,
                right_kind_chirho,
            );
            if kinds_chirho.is_refl_chirho() {
                write_meta_ty_var_chirho(var_chirho, ty_chirho);
                if let Some(unified_chirho) = env_chirho.u_unified_chirho {
                    unified_chirho.borrow_mut().push(var_chirho);
                }
                return CoercionChirho::ReflChirho;
            }
            // The kinds are not equal yet; the new equality asks for that again.
            env_chirho
                .u_defer_chirho
                .borrow_mut()
                .truncate(before_chirho);
        }
        self.u_type_defer_chirho(env_chirho, left_chirho, right_chirho)
    }

    /// `matchExpectedFunKind`: the kind as one of a function of `arity` arguments.
    pub fn match_expected_fun_kind_chirho(
        self,
        thing_chirho: TypedThingChirho,
        arity_chirho: usize,
        kind_chirho: KindChirho,
    ) -> CoercionChirho {
        if arity_chirho == 0 {
            return CoercionChirho::ReflChirho;
        }
        if let Some(expanded_chirho) = core_view_chirho(kind_chirho) {
            return self.match_expected_fun_kind_chirho(
                thing_chirho,
                arity_chirho,
                expanded_chirho,
            );
        }
        match kind_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.solution_chirho().is_some() => {
                let solution_chirho = var_chirho.solution_chirho().unwrap_or(kind_chirho);
                return self.match_expected_fun_kind_chirho(
                    thing_chirho,
                    arity_chirho,
                    solution_chirho,
                );
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_res_chirho,
                ..
            } if ft_af_chirho.is_visible_chirho() => {
                return self.match_expected_fun_kind_chirho(
                    thing_chirho,
                    arity_chirho - 1,
                    ft_res_chirho,
                );
            }
            _ => {}
        }
        let args_chirho: Vec<_> = (0..arity_chirho)
            .map(|_| self.new_meta_kind_var_chirho())
            .collect();
        let function_chirho =
            mk_vis_fun_tys_many_chirho(&args_chirho, self.new_meta_kind_var_chirho());
        self.unify_type_and_emit_chirho(
            TypeOrKindChirho::KindLevelChirho,
            CtOriginChirho::TypeEqOriginChirho {
                uo_actual_chirho: kind_chirho,
                uo_expected_chirho: function_chirho,
                uo_thing_chirho: Some(thing_chirho),
                uo_visible_chirho: true,
            },
            kind_chirho,
            function_chirho,
        )
    }
}

/// An application as a function and its last argument.
fn snoc_view_chirho(ty_chirho: TypeChirho) -> Option<(TypeChirho, TypeChirho)> {
    match ty_chirho.node_chirho() {
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            Some((function_chirho, argument_chirho))
        }
        TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
            let (last_chirho, before_chirho) = args_chirho.split_last()?;
            Some((
                mk_ty_con_app_chirho(con_chirho, before_chirho),
                *last_chirho,
            ))
        }
        _ => None,
    }
}
