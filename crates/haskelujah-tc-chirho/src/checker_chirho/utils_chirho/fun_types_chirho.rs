// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types that have to be functions, applications or data types: `matchExpectedFunTys` and its
//! kin from `compiler/GHC/Tc/Utils/Unify.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::exp_type_chirho::{ExpPatTypeChirho, ExpTypeChirho, InferInstFlagChirho};
use super::subsumption_chirho::DeepSubsumptionChirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtOriginChirho, ErrCtxtMsgChirho, ExpectedFunTyOriginChirho,
    FixedRuntimeRepContextChirho, HsWrapperChirho, TypedThingChirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::{
    TyConChirho, TyConKeyChirho, lifted_type_kind_chirho, ty_con_chirho,
};
use crate::checker_chirho::types_chirho::{
    MultChirho, ScaledChirho, SkolemInfoAnonChirho, SkolemInfoChirho, TypeChirho, TypeNodeChirho,
    UserTypeCtxtChirho, binder_vars_chirho, core_view_chirho, is_for_all_ty_chirho,
    is_rho_ty_chirho, is_sigma_ty_chirho, mk_app_ty_chirho, mk_scaled_function_tys_chirho,
    mk_ty_con_app_chirho, mk_ty_var_tys_chirho, mk_vis_fun_ty_many_chirho,
    tc_split_app_ty_maybe_chirho, type_kind_chirho,
};

/// What does not change while the arguments of an expected type are matched.
#[derive(Clone, Copy)]
struct FunMatchChirho {
    herald_chirho: ExpectedFunTyOriginChirho,
    ctxt_chirho: UserTypeCtxtChirho,
    arity_chirho: usize,
    top_chirho: TypeChirho,
}

impl TcMChirho<'_> {
    /// `new_check_arg_ty`.
    fn new_check_arg_ty_chirho(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        position_chirho: usize,
    ) -> ScaledChirho {
        let mult_chirho = self.new_multiplicity_var_chirho();
        let context_chirho =
            FixedRuntimeRepContextChirho::FRRExpectedFunTyChirho(herald_chirho, position_chirho);
        ScaledChirho::new_chirho(
            mult_chirho,
            self.new_open_flexi_frr_ty_var_ty_chirho(context_chirho),
        )
    }

    /// `matchActualFunTy`: the wrapper takes something of the type to a function from the
    /// argument to the result. `call` is the number of arguments there are and the type of
    /// what is applied to them, for the message.
    pub fn match_actual_fun_ty_chirho(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        thing_chirho: Option<TypedThingChirho>,
        call_chirho: (usize, TypeChirho),
        fun_ty_chirho: TypeChirho,
    ) -> (HsWrapperChirho, ScaledChirho, TypeChirho) {
        if let Some(expanded_chirho) = core_view_chirho(fun_ty_chirho) {
            return self.match_actual_fun_ty_chirho(
                herald_chirho,
                thing_chirho,
                call_chirho,
                expanded_chirho,
            );
        }
        match fun_ty_chirho.node_chirho() {
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => {
                let context_chirho =
                    FixedRuntimeRepContextChirho::FRRExpectedFunTyChirho(herald_chirho, 1);
                self.has_fixed_runtime_rep_syntactic_chirho(context_chirho, ft_arg_chirho);
                (
                    HsWrapperChirho::WpHoleChirho,
                    ScaledChirho::new_chirho(ft_mult_chirho, ft_arg_chirho),
                    ft_res_chirho,
                )
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.solution_chirho().is_some() => {
                let solution_chirho = var_chirho.solution_chirho().unwrap_or(fun_ty_chirho);
                self.match_actual_fun_ty_chirho(
                    herald_chirho,
                    thing_chirho,
                    call_chirho,
                    solution_chirho,
                )
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.is_meta_ty_var_chirho() => {
                self.defer_actual_fun_ty_chirho(herald_chirho, thing_chirho, fun_ty_chirho)
            }
            _ => self.add_err_ctxt_chirho(
                ErrCtxtMsgChirho::FunTysCtxtChirho(herald_chirho, call_chirho.1, call_chirho.0),
                |tc_chirho| {
                    tc_chirho.defer_actual_fun_ty_chirho(herald_chirho, thing_chirho, fun_ty_chirho)
                },
            ),
        }
    }

    fn defer_actual_fun_ty_chirho(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        thing_chirho: Option<TypedThingChirho>,
        fun_ty_chirho: TypeChirho,
    ) -> (HsWrapperChirho, ScaledChirho, TypeChirho) {
        let arg_chirho = self.new_check_arg_ty_chirho(herald_chirho, 1);
        let res_chirho = self.new_open_flexi_ty_var_ty_chirho();
        let function_chirho = mk_scaled_function_tys_chirho(&[arg_chirho], res_chirho);
        let co_chirho = self.unify_type_chirho(thing_chirho, fun_ty_chirho, function_chirho);
        (
            HsWrapperChirho::cast_chirho(co_chirho),
            arg_chirho,
            res_chirho,
        )
    }

    /// `matchActualFunTys`.
    pub fn match_actual_fun_tys_chirho(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        origin_chirho: &CtOriginChirho,
        wanted_chirho: usize,
        top_chirho: TypeChirho,
    ) -> (HsWrapperChirho, Vec<ScaledChirho>, TypeChirho) {
        self.match_actual_fun_tys_go_chirho(
            herald_chirho,
            origin_chirho,
            (wanted_chirho, top_chirho),
            wanted_chirho,
            top_chirho,
        )
    }

    fn match_actual_fun_tys_go_chirho(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        origin_chirho: &CtOriginChirho,
        call_chirho: (usize, TypeChirho),
        wanted_chirho: usize,
        ty_chirho: TypeChirho,
    ) -> (HsWrapperChirho, Vec<ScaledChirho>, TypeChirho) {
        if !is_rho_ty_chirho(ty_chirho) {
            let (first_chirho, rho_chirho) = self.top_instantiate_chirho(origin_chirho, ty_chirho);
            let (second_chirho, args_chirho, res_chirho) = self.match_actual_fun_tys_go_chirho(
                herald_chirho,
                origin_chirho,
                call_chirho,
                wanted_chirho,
                rho_chirho,
            );
            return (
                second_chirho.after_chirho(first_chirho),
                args_chirho,
                res_chirho,
            );
        }
        if wanted_chirho == 0 {
            return (HsWrapperChirho::WpHoleChirho, Vec::new(), ty_chirho);
        }
        let (first_chirho, arg_chirho, rest_chirho) =
            self.match_actual_fun_ty_chirho(herald_chirho, None, call_chirho, ty_chirho);
        let (inner_chirho, mut args_chirho, res_chirho) = self.match_actual_fun_tys_go_chirho(
            herald_chirho,
            origin_chirho,
            call_chirho,
            wanted_chirho - 1,
            rest_chirho,
        );
        args_chirho.insert(0, arg_chirho);
        let function_chirho =
            HsWrapperChirho::fun_chirho(HsWrapperChirho::WpHoleChirho, inner_chirho, arg_chirho);
        (
            function_chirho.after_chirho(first_chirho),
            args_chirho,
            res_chirho,
        )
    }

    /// `matchExpectedFunTys`: runs the action with the types of `arity` visible arguments and
    /// of the result.
    pub fn match_expected_fun_tys_chirho<T>(
        self,
        herald_chirho: ExpectedFunTyOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        arity_chirho: usize,
        expected_chirho: &ExpTypeChirho,
        action_chirho: impl FnOnce(
            TcMChirho<'_>,
            &[ExpPatTypeChirho],
            &ExpTypeChirho,
        ) -> TcResultChirho<T>,
    ) -> TcResultChirho<(HsWrapperChirho, T)> {
        let result_chirho = match expected_chirho {
            ExpTypeChirho::CheckChirho(top_chirho) => {
                let matching_chirho = FunMatchChirho {
                    herald_chirho,
                    ctxt_chirho,
                    arity_chirho,
                    top_chirho: *top_chirho,
                };
                return self.match_checked_fun_tys_chirho(
                    matching_chirho,
                    arity_chirho,
                    Vec::new(),
                    *top_chirho,
                    action_chirho,
                );
            }
            ExpTypeChirho::InferChirho(result_chirho) => result_chirho,
        };
        let args_chirho: Vec<(MultChirho, ExpTypeChirho)> = (1..=arity_chirho)
            .map(|position_chirho| {
                let context_chirho = FixedRuntimeRepContextChirho::FRRExpectedFunTyChirho(
                    herald_chirho,
                    position_chirho,
                );
                (
                    self.new_multiplicity_var_chirho(),
                    self.new_infer_exp_type_frr_chirho(
                        InferInstFlagChirho::IifDeepRhoChirho,
                        context_chirho,
                    ),
                )
            })
            .collect();
        let res_chirho = self.new_infer_exp_type_chirho(result_chirho.ir_inst_chirho);
        let patterns_chirho: Vec<_> = args_chirho
            .iter()
            .map(|(mult_chirho, arg_chirho)| {
                ExpPatTypeChirho::ExpFunPatTyChirho(*mult_chirho, arg_chirho.clone())
            })
            .collect();
        let value_chirho = action_chirho(self, &patterns_chirho, &res_chirho)?;
        let args_chirho: Vec<_> = args_chirho
            .iter()
            .map(|(mult_chirho, arg_chirho)| {
                ScaledChirho::new_chirho(*mult_chirho, arg_chirho.read_chirho())
            })
            .collect();
        let function_chirho = mk_scaled_function_tys_chirho(&args_chirho, res_chirho.read_chirho());
        let co_chirho = self.fill_infer_result_no_inst_chirho(function_chirho, result_chirho);
        Ok((HsWrapperChirho::cast_chirho(co_chirho), value_chirho))
    }

    /// `check` of `matchExpectedFunTys`.
    fn match_checked_fun_tys_chirho<T>(
        self,
        matching_chirho: FunMatchChirho,
        wanted_chirho: usize,
        mut patterns_chirho: Vec<ExpPatTypeChirho>,
        ty_chirho: TypeChirho,
        action_chirho: impl FnOnce(
            TcMChirho<'_>,
            &[ExpPatTypeChirho],
            &ExpTypeChirho,
        ) -> TcResultChirho<T>,
    ) -> TcResultChirho<(HsWrapperChirho, T)> {
        let FunMatchChirho {
            herald_chirho,
            ctxt_chirho,
            arity_chirho,
            top_chirho,
        } = matching_chirho;
        if is_sigma_ty_chirho(ty_chirho) || (wanted_chirho > 0 && is_for_all_ty_chirho(ty_chirho)) {
            let info_chirho = SkolemInfoChirho::open_chirho();
            let (
                wanted_chirho,
                outer_chirho,
                names_chirho,
                skolems_chirho,
                givens_chirho,
                inner_chirho,
            ) = self.skolemise_required_chirho(info_chirho, wanted_chirho, ty_chirho);
            let vars_chirho = binder_vars_chirho(&skolems_chirho);
            let named_chirho = names_chirho
                .into_iter()
                .zip(vars_chirho.iter().copied())
                .collect();
            let anon_chirho = info_chirho.tell_chirho(SkolemInfoAnonChirho::SigSkolChirho(
                ctxt_chirho,
                top_chirho,
                named_chirho,
            ));
            patterns_chirho.extend(
                skolems_chirho
                    .into_iter()
                    .map(ExpPatTypeChirho::ExpForAllPatTyChirho),
            );
            let (binds_chirho, (rest_chirho, value_chirho)) = self.check_constraints_chirho(
                anon_chirho,
                &vars_chirho,
                &givens_chirho,
                |tc_chirho| {
                    tc_chirho.match_checked_fun_tys_chirho(
                        matching_chirho,
                        wanted_chirho,
                        patterns_chirho,
                        inner_chirho,
                        action_chirho,
                    )
                },
            )?;
            return Ok((
                outer_chirho
                    .after_chirho(HsWrapperChirho::let_binds_chirho(binds_chirho))
                    .after_chirho(rest_chirho),
                value_chirho,
            ));
        }
        if wanted_chirho == 0 {
            return match self.deep_subsumption_chirho() {
                DeepSubsumptionChirho::ShallowChirho => {
                    let value_chirho = action_chirho(
                        self,
                        &patterns_chirho,
                        &ExpTypeChirho::CheckChirho(ty_chirho),
                    )?;
                    Ok((HsWrapperChirho::WpHoleChirho, value_chirho))
                }
                flag_chirho => self.tc_skolemise_general_chirho(
                    flag_chirho,
                    ctxt_chirho,
                    top_chirho,
                    ty_chirho,
                    |tc_chirho, _, rho_chirho| {
                        action_chirho(
                            tc_chirho,
                            &patterns_chirho,
                            &ExpTypeChirho::CheckChirho(rho_chirho),
                        )
                    },
                ),
            };
        }
        match ty_chirho.node_chirho() {
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => {
                let context_chirho = FixedRuntimeRepContextChirho::FRRExpectedFunTyChirho(
                    herald_chirho,
                    arity_chirho - wanted_chirho + 1,
                );
                let co_chirho = self.has_fixed_runtime_rep_chirho(context_chirho, ft_arg_chirho);
                let arg_chirho = ScaledChirho::new_chirho(ft_mult_chirho, ft_arg_chirho);
                patterns_chirho.push(ExpPatTypeChirho::check_chirho(arg_chirho));
                let (rest_chirho, value_chirho) = self.match_checked_fun_tys_chirho(
                    matching_chirho,
                    wanted_chirho - 1,
                    patterns_chirho,
                    ft_res_chirho,
                    action_chirho,
                )?;
                Ok((
                    HsWrapperChirho::fun_chirho(
                        HsWrapperChirho::cast_chirho(co_chirho),
                        rest_chirho,
                        arg_chirho,
                    ),
                    value_chirho,
                ))
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.solution_chirho().is_some() => {
                let solution_chirho = var_chirho.solution_chirho().unwrap_or(ty_chirho);
                self.match_checked_fun_tys_chirho(
                    matching_chirho,
                    wanted_chirho,
                    patterns_chirho,
                    solution_chirho,
                    action_chirho,
                )
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) if var_chirho.is_meta_ty_var_chirho() => self
                .defer_checked_fun_tys_chirho(
                    matching_chirho,
                    wanted_chirho,
                    patterns_chirho,
                    ty_chirho,
                    action_chirho,
                ),
            _ => match core_view_chirho(ty_chirho) {
                Some(expanded_chirho) => self.match_checked_fun_tys_chirho(
                    matching_chirho,
                    wanted_chirho,
                    patterns_chirho,
                    expanded_chirho,
                    action_chirho,
                ),
                None => self.add_err_ctxt_chirho(
                    ErrCtxtMsgChirho::FunTysCtxtChirho(herald_chirho, top_chirho, arity_chirho),
                    |tc_chirho| {
                        tc_chirho.defer_checked_fun_tys_chirho(
                            matching_chirho,
                            wanted_chirho,
                            patterns_chirho,
                            ty_chirho,
                            action_chirho,
                        )
                    },
                ),
            },
        }
    }

    fn defer_checked_fun_tys_chirho<T>(
        self,
        matching_chirho: FunMatchChirho,
        wanted_chirho: usize,
        mut patterns_chirho: Vec<ExpPatTypeChirho>,
        ty_chirho: TypeChirho,
        action_chirho: impl FnOnce(
            TcMChirho<'_>,
            &[ExpPatTypeChirho],
            &ExpTypeChirho,
        ) -> TcResultChirho<T>,
    ) -> TcResultChirho<(HsWrapperChirho, T)> {
        let args_chirho: Vec<_> = (matching_chirho.arity_chirho - wanted_chirho + 1
            ..=matching_chirho.arity_chirho)
            .map(|position_chirho| {
                self.new_check_arg_ty_chirho(matching_chirho.herald_chirho, position_chirho)
            })
            .collect();
        patterns_chirho.extend(
            args_chirho
                .iter()
                .copied()
                .map(ExpPatTypeChirho::check_chirho),
        );
        let res_chirho = self.new_open_flexi_ty_var_ty_chirho();
        let value_chirho = action_chirho(
            self,
            &patterns_chirho,
            &ExpTypeChirho::CheckChirho(res_chirho),
        )?;
        let co_chirho = self.unify_type_chirho(
            None,
            mk_scaled_function_tys_chirho(&args_chirho, res_chirho),
            ty_chirho,
        );
        Ok((HsWrapperChirho::cast_chirho(co_chirho), value_chirho))
    }

    /// `matchExpectedListTy`.
    pub fn match_expected_list_ty_chirho(
        self,
        ty_chirho: TypeChirho,
    ) -> (CoercionChirho, TypeChirho) {
        let (co_chirho, args_chirho) = self.match_expected_ty_con_app_chirho(
            ty_con_chirho(TyConKeyChirho::ListKeyChirho),
            ty_chirho,
        );
        (co_chirho, args_chirho[0])
    }

    /// `matchExpectedTyConApp`: the arguments of a data type.
    pub fn match_expected_ty_con_app_chirho(
        self,
        con_chirho: TyConChirho,
        ty_chirho: TypeChirho,
    ) -> (CoercionChirho, Vec<TypeChirho>) {
        let mut rest_chirho = ty_chirho;
        loop {
            if let Some(expanded_chirho) = core_view_chirho(rest_chirho) {
                rest_chirho = expanded_chirho;
                continue;
            }
            match rest_chirho.node_chirho() {
                TypeNodeChirho::TyConAppChirho(other_chirho, args_chirho)
                    if other_chirho == con_chirho =>
                {
                    return (CoercionChirho::ReflChirho, args_chirho.to_vec());
                }
                TypeNodeChirho::TyVarTyChirho(var_chirho)
                    if var_chirho.solution_chirho().is_some() =>
                {
                    rest_chirho = var_chirho.solution_chirho().unwrap_or(rest_chirho);
                }
                _ => break,
            }
        }
        let (_, vars_chirho) = self.new_meta_ty_vars_chirho(con_chirho.ty_con_ty_vars_chirho());
        let args_chirho = mk_ty_var_tys_chirho(&vars_chirho);
        (
            self.unify_type_chirho(
                None,
                mk_ty_con_app_chirho(con_chirho, &args_chirho),
                ty_chirho,
            ),
            args_chirho,
        )
    }

    /// `matchExpectedAppTy`.
    pub fn match_expected_app_ty_chirho(
        self,
        ty_chirho: TypeChirho,
    ) -> (CoercionChirho, (TypeChirho, TypeChirho)) {
        let mut rest_chirho = ty_chirho;
        loop {
            if let Some(expanded_chirho) = core_view_chirho(rest_chirho) {
                rest_chirho = expanded_chirho;
                continue;
            }
            if let Some(parts_chirho) = tc_split_app_ty_maybe_chirho(rest_chirho) {
                return (CoercionChirho::ReflChirho, parts_chirho);
            }
            match rest_chirho.node_chirho() {
                TypeNodeChirho::TyVarTyChirho(var_chirho)
                    if var_chirho.solution_chirho().is_some() =>
                {
                    rest_chirho = var_chirho.solution_chirho().unwrap_or(rest_chirho);
                }
                _ => break,
            }
        }
        let function_chirho = self.new_flexi_ty_var_ty_chirho(mk_vis_fun_ty_many_chirho(
            lifted_type_kind_chirho(),
            type_kind_chirho(ty_chirho),
        ));
        let argument_chirho = self.new_flexi_ty_var_ty_chirho(lifted_type_kind_chirho());
        let co_chirho = self.unify_type_chirho(
            None,
            mk_app_ty_chirho(function_chirho, argument_chirho),
            ty_chirho,
        );
        (co_chirho, (function_chirho, argument_chirho))
    }
}
