// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Subsumption: whether something of one polymorphic type may be used at another. From
//! `compiler/GHC/Tc/Utils/Unify.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::exp_type_chirho::{
    ExpTypeChirho, InferFrrFlagChirho, InferInstFlagChirho, InferResultChirho,
};
use super::skolemise_chirho::is_rho_ty_ds_chirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtOriginChirho, DelayedErrorChirho, FixedRuntimeRepContextChirho,
    HsWrapperChirho, PositionChirho, TypeOrKindChirho, TypedThingChirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::TyConKeyChirho;
use crate::checker_chirho::types_chirho::{
    FunTyFlagChirho, MultChirho, ScaledChirho, SkolemInfoAnonChirho, SkolemInfoChirho, TypeChirho,
    TypeNodeChirho, UserTypeCtxtChirho, core_view_chirho, is_injective_in_type_chirho,
    is_many_ty_chirho, is_one_ty_chirho, is_ty_con_key_app_maybe_chirho, mk_fun_ty_chirho,
    tc_split_sigma_ty_chirho,
};

/// `DeepSubsumptionFlag`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeepSubsumptionChirho {
    DeepChirho,
    ShallowChirho,
}

/// How types without foralls are made equal: `unifyType` with its blame.
type UnifyChirho<'u> = &'u dyn Fn(TcMChirho<'_>, TypeChirho, TypeChirho) -> CoercionChirho;

/// The two sides of a function type.
#[derive(Clone, Copy)]
struct FunPartsChirho {
    flag_chirho: FunTyFlagChirho,
    mult_chirho: MultChirho,
    arg_chirho: TypeChirho,
    res_chirho: TypeChirho,
}

impl FunPartsChirho {
    /// A visible function type.
    fn of_chirho(ty_chirho: TypeChirho) -> Option<Self> {
        match ty_chirho.node_chirho() {
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } if ft_af_chirho.is_visible_chirho() => Some(Self {
                flag_chirho: ft_af_chirho,
                mult_chirho: ft_mult_chirho,
                arg_chirho: ft_arg_chirho,
                res_chirho: ft_res_chirho,
            }),
            _ => None,
        }
    }

    fn ty_chirho(self) -> TypeChirho {
        mk_fun_ty_chirho(
            self.flag_chirho,
            self.mult_chirho,
            self.arg_chirho,
            self.res_chirho,
        )
    }
}

/// `definitely_poly`: the variable can be chosen from the type's body.
fn definitely_poly_chirho(ty_chirho: TypeChirho) -> bool {
    let (vars_chirho, theta_chirho, tau_chirho) = tc_split_sigma_ty_chirho(ty_chirho);
    theta_chirho.is_empty()
        && vars_chirho
            .first()
            .is_some_and(|var_chirho| is_injective_in_type_chirho(*var_chirho, tau_chirho))
}

/// Looks through synonyms and solved variables.
fn unwrap_type_chirho(ty_chirho: TypeChirho) -> TypeChirho {
    if let Some(expanded_chirho) = core_view_chirho(ty_chirho) {
        return unwrap_type_chirho(expanded_chirho);
    }
    match ty_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => var_chirho
            .solution_chirho()
            .map_or(ty_chirho, unwrap_type_chirho),
        _ => ty_chirho,
    }
}

impl TcMChirho<'_> {
    /// `tcSubType`.
    pub fn tc_sub_type_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        thing_chirho: Option<TypedThingChirho>,
        actual_chirho: TypeChirho,
        expected_chirho: &ExpTypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        match expected_chirho {
            ExpTypeChirho::CheckChirho(expected_chirho) => self.tc_sub_type_with_chirho(
                &|tc_chirho, left_chirho, right_chirho| {
                    tc_chirho.unify_type_chirho(thing_chirho, left_chirho, right_chirho)
                },
                origin_chirho,
                ctxt_chirho,
                actual_chirho,
                *expected_chirho,
            ),
            ExpTypeChirho::InferChirho(result_chirho) => {
                Ok(self.fill_infer_result_chirho(origin_chirho, actual_chirho, result_chirho))
            }
        }
    }

    /// `tcSubTypeMono`: the actual type has no foralls outside.
    pub fn tc_sub_type_mono_chirho(
        self,
        thing_chirho: Option<TypedThingChirho>,
        actual_chirho: TypeChirho,
        expected_chirho: &ExpTypeChirho,
    ) -> CoercionChirho {
        match expected_chirho {
            ExpTypeChirho::CheckChirho(expected_chirho) => {
                self.unify_type_chirho(thing_chirho, actual_chirho, *expected_chirho)
            }
            ExpTypeChirho::InferChirho(result_chirho) => {
                self.fill_infer_result_no_inst_chirho(actual_chirho, result_chirho)
            }
        }
    }

    /// `tcSubTypePat`: a pattern's type is the expected one.
    pub fn tc_sub_type_pat_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: &ExpTypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        match actual_chirho {
            ExpTypeChirho::CheckChirho(actual_chirho) => self.tc_sub_type_with_chirho(
                &|tc_chirho, left_chirho, right_chirho| {
                    tc_chirho.unify_type_et_chirho(left_chirho, right_chirho)
                },
                origin_chirho,
                ctxt_chirho,
                *actual_chirho,
                expected_chirho,
            ),
            ExpTypeChirho::InferChirho(result_chirho) => Ok(HsWrapperChirho::cast_chirho(
                self.fill_infer_result_no_inst_chirho(expected_chirho, result_chirho),
            )),
        }
    }

    /// `tcSubTypeDS`: both types are deeply without foralls outside.
    pub fn tc_sub_type_ds_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        thing_chirho: TypedThingChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        self.tc_sub_type_deep_chirho(
            PositionChirho::TopChirho,
            &|tc_chirho, left_chirho, right_chirho| {
                tc_chirho.unify_type_chirho(Some(thing_chirho), left_chirho, right_chirho)
            },
            origin_chirho,
            UserTypeCtxtChirho::GenSigCtxtChirho,
            actual_chirho,
            expected_chirho,
        )
    }

    /// `tcSubTypeSigma`.
    pub fn tc_sub_type_sigma_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        let unify_chirho: UnifyChirho<'_> = &|tc_chirho, left_chirho, right_chirho| {
            tc_chirho.unify_type_chirho(None, left_chirho, right_chirho)
        };
        self.tc_sub_type_with_chirho(
            unify_chirho,
            origin_chirho,
            ctxt_chirho,
            actual_chirho,
            expected_chirho,
        )
    }

    /// `tcSubTypeAmbiguity`: never deep.
    pub fn tc_sub_type_ambiguity_chirho(
        self,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        self.tc_sub_type_at_chirho(
            PositionChirho::TopChirho,
            DeepSubsumptionChirho::ShallowChirho,
            &|tc_chirho, left_chirho, right_chirho| {
                tc_chirho.unify_type_chirho(None, left_chirho, right_chirho)
            },
            &CtOriginChirho::AmbiguityCheckOriginChirho(ctxt_chirho),
            ctxt_chirho,
            actual_chirho,
            expected_chirho,
        )
    }

    /// `tc_sub_type`.
    fn tc_sub_type_with_chirho(
        self,
        unify_chirho: UnifyChirho<'_>,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        let flag_chirho = self.deep_subsumption_chirho();
        self.tc_sub_type_at_chirho(
            PositionChirho::TopChirho,
            flag_chirho,
            unify_chirho,
            origin_chirho,
            ctxt_chirho,
            actual_chirho,
            expected_chirho,
        )
    }

    /// `tc_sub_type_ds`.
    #[allow(clippy::too_many_arguments, reason = "GHC's own parameters")]
    fn tc_sub_type_at_chirho(
        self,
        position_chirho: PositionChirho,
        flag_chirho: DeepSubsumptionChirho,
        unify_chirho: UnifyChirho<'_>,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        if definitely_poly_chirho(expected_chirho)
            && is_rho_ty_ds_chirho(flag_chirho, actual_chirho)
        {
            // It cannot succeed; an equality gives the better message.
            return Ok(HsWrapperChirho::cast_chirho(unify_chirho(
                self,
                actual_chirho,
                expected_chirho,
            )));
        }
        let (outer_chirho, inner_chirho) = self.tc_skolemise_chirho(
            flag_chirho,
            ctxt_chirho,
            expected_chirho,
            |tc_chirho, rho_chirho| match flag_chirho {
                DeepSubsumptionChirho::DeepChirho => tc_chirho.tc_sub_type_deep_chirho(
                    position_chirho,
                    unify_chirho,
                    origin_chirho,
                    ctxt_chirho,
                    actual_chirho,
                    rho_chirho,
                ),
                DeepSubsumptionChirho::ShallowChirho => {
                    let (wrapper_chirho, actual_chirho) =
                        tc_chirho.top_instantiate_chirho(origin_chirho, actual_chirho);
                    Ok(HsWrapperChirho::cast_chirho(unify_chirho(
                        tc_chirho,
                        actual_chirho,
                        rho_chirho,
                    ))
                    .after_chirho(wrapper_chirho))
                }
            },
        )?;
        Ok(outer_chirho.after_chirho(inner_chirho))
    }

    /// `tc_sub_type_deep`.
    fn tc_sub_type_deep_chirho(
        self,
        position_chirho: PositionChirho,
        unify_chirho: UnifyChirho<'_>,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: TypeChirho,
        expected_chirho: TypeChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        let (actual_chirho, expected_chirho) = (
            unwrap_type_chirho(actual_chirho),
            unwrap_type_chirho(expected_chirho),
        );
        let (vars_chirho, theta_chirho, _) = tc_split_sigma_ty_chirho(actual_chirho);
        if !vars_chirho.is_empty() || !theta_chirho.is_empty() {
            let (inner_chirho, rho_chirho) =
                self.top_instantiate_chirho(origin_chirho, actual_chirho);
            let body_chirho = self.tc_sub_type_deep_chirho(
                position_chirho,
                unify_chirho,
                origin_chirho,
                ctxt_chirho,
                rho_chirho,
                expected_chirho,
            )?;
            return Ok(body_chirho.after_chirho(inner_chirho));
        }
        let function_chirho = |actual_chirho: FunPartsChirho, expected_chirho: FunPartsChirho| {
            self.tc_sub_type_fun_chirho(
                position_chirho,
                unify_chirho,
                origin_chirho,
                ctxt_chirho,
                actual_chirho,
                expected_chirho,
            )
        };
        match (
            FunPartsChirho::of_chirho(actual_chirho),
            FunPartsChirho::of_chirho(expected_chirho),
        ) {
            (Some(actual_chirho), Some(expected_chirho)) => {
                function_chirho(actual_chirho, expected_chirho)
            }
            (Some(parts_chirho), None) => {
                let new_chirho = self.open_fun_parts_chirho(parts_chirho.flag_chirho);
                let unified_chirho = HsWrapperChirho::cast_chirho(unify_chirho(
                    self,
                    new_chirho.ty_chirho(),
                    expected_chirho,
                ));
                Ok(unified_chirho.after_chirho(function_chirho(parts_chirho, new_chirho)?))
            }
            (None, Some(parts_chirho)) => {
                let new_chirho = self.open_fun_parts_chirho(parts_chirho.flag_chirho);
                let unified_chirho = HsWrapperChirho::cast_chirho(unify_chirho(
                    self,
                    actual_chirho,
                    new_chirho.ty_chirho(),
                ));
                Ok(function_chirho(new_chirho, parts_chirho)?.after_chirho(unified_chirho))
            }
            (None, None) => Ok(HsWrapperChirho::cast_chirho(unify_chirho(
                self,
                actual_chirho,
                expected_chirho,
            ))),
        }
    }

    fn open_fun_parts_chirho(self, flag_chirho: FunTyFlagChirho) -> FunPartsChirho {
        FunPartsChirho {
            flag_chirho,
            mult_chirho: self.new_multiplicity_var_chirho(),
            arg_chirho: self.new_open_flexi_ty_var_ty_chirho(),
            res_chirho: self.new_open_flexi_ty_var_ty_chirho(),
        }
    }

    /// `go_fun` with `mkWpFun_FRR`: contravariant in the argument.
    fn tc_sub_type_fun_chirho(
        self,
        position_chirho: PositionChirho,
        unify_chirho: UnifyChirho<'_>,
        origin_chirho: &CtOriginChirho,
        ctxt_chirho: UserTypeCtxtChirho,
        actual_chirho: FunPartsChirho,
        expected_chirho: FunPartsChirho,
    ) -> TcResultChirho<HsWrapperChirho> {
        let given_chirho = SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::SigSkolChirho(
            UserTypeCtxtChirho::GenSigCtxtChirho,
            expected_chirho.arg_chirho,
            Vec::new(),
        ));
        let argument_chirho = self.tc_sub_type_at_chirho(
            position_chirho.argument_chirho(),
            DeepSubsumptionChirho::DeepChirho,
            unify_chirho,
            &CtOriginChirho::GivenOriginChirho(given_chirho.anon_chirho()),
            UserTypeCtxtChirho::GenSigCtxtChirho,
            expected_chirho.arg_chirho,
            actual_chirho.arg_chirho,
        )?;
        let result_chirho = self.tc_sub_type_deep_chirho(
            position_chirho.result_chirho(),
            unify_chirho,
            origin_chirho,
            ctxt_chirho,
            actual_chirho.res_chirho,
            expected_chirho.res_chirho,
        )?;
        // A lambda is needed only when one side does more than cast; then the argument is
        // bound, and its representation has to be known.
        let casts_chirho = |wrapper_chirho: &HsWrapperChirho| {
            matches!(
                wrapper_chirho,
                HsWrapperChirho::WpHoleChirho | HsWrapperChirho::WpCastChirho(_)
            )
        };
        let (expected_co_chirho, actual_co_chirho) =
            if casts_chirho(&argument_chirho) && casts_chirho(&result_chirho) {
                (CoercionChirho::ReflChirho, CoercionChirho::ReflChirho)
            } else {
                let check_chirho = |frr_ds_expected_chirho, ty_chirho| {
                    self.has_fixed_runtime_rep_chirho(
                        FixedRuntimeRepContextChirho::FRRDeepSubsumptionChirho {
                            frr_ds_expected_chirho,
                            frr_ds_position_chirho: position_chirho,
                        },
                        ty_chirho,
                    )
                };
                (
                    check_chirho(true, expected_chirho.arg_chirho),
                    check_chirho(false, actual_chirho.arg_chirho),
                )
            };
        let mult_chirho =
            unify_chirho(self, actual_chirho.mult_chirho, expected_chirho.mult_chirho);
        let argument_chirho = HsWrapperChirho::cast_chirho(expected_co_chirho.clone())
            .after_chirho(argument_chirho)
            .after_chirho(HsWrapperChirho::cast_chirho(actual_co_chirho.clone()));
        Ok(HsWrapperChirho::cast_chirho(expected_co_chirho)
            .after_chirho(HsWrapperChirho::fun_chirho(
                argument_chirho,
                result_chirho,
                ScaledChirho::new_chirho(expected_chirho.mult_chirho, expected_chirho.arg_chirho),
            ))
            .after_chirho(HsWrapperChirho::cast_chirho(
                mult_chirho.and_chirho(&actual_co_chirho),
            )))
    }

    // Holes for inferred types.

    /// `fillInferResultNoInst`.
    pub fn fill_infer_result_no_inst_chirho(
        self,
        actual_chirho: TypeChirho,
        result_chirho: &InferResultChirho,
    ) -> CoercionChirho {
        if let Some(expected_chirho) = result_chirho.ir_ref_chirho.get() {
            // Another branch filled it.
            if !self
                .level_chirho()
                .same_depth_as_chirho(result_chirho.ir_lvl_chirho)
            {
                self.ensure_mono_type_chirho(actual_chirho);
            }
            return self.unify_type_chirho(None, actual_chirho, expected_chirho);
        }
        let (promotion_chirho, promoted_chirho) =
            self.promote_tc_type_chirho(result_chirho.ir_lvl_chirho, actual_chirho);
        let known_chirho = match result_chirho.ir_frr_chirho {
            InferFrrFlagChirho::IfrrAnyChirho => CoercionChirho::ReflChirho,
            InferFrrFlagChirho::IfrrCheckChirho(context_chirho) => {
                self.has_fixed_runtime_rep_chirho(context_chirho, promoted_chirho)
            }
        };
        result_chirho.ir_ref_chirho.set(Some(promoted_chirho));
        promotion_chirho.and_chirho(&known_chirho)
    }

    /// `fillInferResult`.
    pub fn fill_infer_result_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        actual_chirho: TypeChirho,
        result_chirho: &InferResultChirho,
    ) -> HsWrapperChirho {
        let (wrapper_chirho, actual_chirho) = match result_chirho.ir_inst_chirho {
            InferInstFlagChirho::IifSigmaChirho => (HsWrapperChirho::WpHoleChirho, actual_chirho),
            InferInstFlagChirho::IifShallowRhoChirho => {
                self.top_instantiate_chirho(origin_chirho, actual_chirho)
            }
            InferInstFlagChirho::IifDeepRhoChirho => {
                self.ds_instantiate_chirho(origin_chirho, actual_chirho)
            }
        };
        HsWrapperChirho::cast_chirho(
            self.fill_infer_result_no_inst_chirho(actual_chirho, result_chirho),
        )
        .after_chirho(wrapper_chirho)
    }

    // Multiplicities.

    /// `tcSubMult`: something used `actual` times may be bound for `expected` uses.
    pub fn tc_sub_mult_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        actual_chirho: MultChirho,
        expected_chirho: MultChirho,
    ) {
        if let Some([left_chirho, right_chirho]) =
            is_ty_con_key_app_maybe_chirho(TyConKeyChirho::MultMulKeyChirho, actual_chirho)
        {
            self.tc_sub_mult_chirho(origin_chirho, *left_chirho, expected_chirho);
            self.tc_sub_mult_chirho(origin_chirho, *right_chirho, expected_chirho);
        } else if !is_many_ty_chirho(expected_chirho) && !is_one_ty_chirho(actual_chirho) {
            self.tc_eq_mult_chirho(origin_chirho, actual_chirho, expected_chirho);
        }
    }

    /// `tcEqMult`.
    pub fn tc_eq_mult_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        actual_chirho: MultChirho,
        expected_chirho: MultChirho,
    ) {
        let co_chirho = self.unify_type_and_emit_chirho(
            TypeOrKindChirho::TypeLevelChirho,
            origin_chirho.clone(),
            actual_chirho,
            expected_chirho,
        );
        // `ensureReflMultiplicityCo`.
        if !co_chirho.is_refl_chirho() {
            let loc_chirho = self.ct_loc_chirho(origin_chirho.clone(), None);
            self.emit_delayed_error_chirho(DelayedErrorChirho::DeMultiplicityChirho(
                co_chirho, loc_chirho,
            ));
        }
    }
}
