// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Rewrites a type with the inert equalities and the equations of type families until neither
//! applies: `compiler/GHC/Tc/Solver/Rewrite.hs`.
//!
//! There are no casts in types here, so that rewriting an argument in a kind changes nothing
//! around it, and `simplifyArgsWorker` has no counterpart.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;

use haskelujah_syntax_chirho::hs_chirho::RoleChirho;

use super::monad_chirho::TcSChirho;
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtEvidenceChirho, CtFlavourChirho, CtFlavourRoleChirho, CtLocChirho,
    ReductionChirho, RewriterSetChirho, TcEvDestChirho, eq_can_rewrite_fr_chirho,
};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::things_chirho::{CanEqLhsChirho, EqRelChirho, TyConChirho};
use crate::checker_chirho::types_chirho::{
    TyVarChirho, TypeChirho, TypeFlagsChirho, TypeNodeChirho, mk_app_tys_chirho,
    mk_for_all_ty_chirho, mk_fun_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_ty_chirho,
    rewriter_view_chirho, split_for_all_ty_maybe_chirho, tc_split_ty_con_app_maybe_chirho,
};
use crate::checker_chirho::zonk_chirho::{zonk_tc_type_chirho, zonk_ty_var_kind_chirho};

/// `RewriteEnv`: the constraint that is rewritten.
#[derive(Clone, Copy)]
struct RewriterChirho<'r, 'a> {
    tcs_chirho: TcSChirho<'a>,
    loc_chirho: &'r CtLocChirho,
    /// How deep the reductions go, beside the depth of `loc`.
    depth_chirho: u32,
    flavour_chirho: CtFlavourChirho,
    eq_rel_chirho: EqRelChirho,
    /// The wanted equalities that were used.
    rewriters_chirho: &'r RefCell<RewriterSetChirho>,
}

impl<'a> TcSChirho<'a> {
    /// `runRewrite`.
    fn run_rewrite_chirho<T>(
        self,
        loc_chirho: &CtLocChirho,
        flavour_chirho: CtFlavourChirho,
        eq_rel_chirho: EqRelChirho,
        action_chirho: impl FnOnce(RewriterChirho<'_, 'a>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, RewriterSetChirho)> {
        let rewriters_chirho = RefCell::default();
        let result_chirho = action_chirho(RewriterChirho {
            tcs_chirho: self,
            loc_chirho,
            depth_chirho: loc_chirho.ctl_depth_chirho,
            flavour_chirho,
            eq_rel_chirho,
            rewriters_chirho: &rewriters_chirho,
        })?;
        Ok((result_chirho, rewriters_chirho.into_inner()))
    }

    /// `rewrite`: at the role of the constraint.
    pub fn rewrite_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<(ReductionChirho, RewriterSetChirho)> {
        self.run_rewrite_chirho(
            evidence_chirho.loc_chirho(),
            evidence_chirho.flavour_chirho(),
            evidence_chirho.eq_rel_chirho(),
            |rewriter_chirho| rewriter_chirho.one_chirho(ty_chirho),
        )
    }

    /// `rewriteForErrors`: nominally, whatever the constraint's role is, so that the type is
    /// as simple as it can be.
    pub fn rewrite_for_errors_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<(ReductionChirho, RewriterSetChirho)> {
        self.run_rewrite_chirho(
            evidence_chirho.loc_chirho(),
            evidence_chirho.flavour_chirho(),
            EqRelChirho::NomEqChirho,
            |rewriter_chirho| rewriter_chirho.one_chirho(ty_chirho),
        )
    }

    /// `rewriteArgsNom`.
    pub fn rewrite_args_nom_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        types_chirho: &[TypeChirho],
    ) -> TcResultChirho<(CoercionChirho, Vec<TypeChirho>, RewriterSetChirho)> {
        let ((co_chirho, types_chirho), rewriters_chirho) = self.run_rewrite_chirho(
            evidence_chirho.loc_chirho(),
            evidence_chirho.flavour_chirho(),
            evidence_chirho.eq_rel_chirho(),
            |rewriter_chirho| rewriter_chirho.args_nom_chirho(types_chirho),
        )?;
        Ok((co_chirho, types_chirho, rewriters_chirho))
    }

    /// `rewriteType`: as a given.
    pub fn rewrite_type_chirho(
        self,
        loc_chirho: &CtLocChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<TypeChirho> {
        Ok(self
            .rewrite_with_givens_chirho(loc_chirho, ty_chirho)?
            .rd_type_chirho)
    }

    /// Rewrites with the given equalities alone, and gives the evidence as well.
    pub fn rewrite_with_givens_chirho(
        self,
        loc_chirho: &CtLocChirho,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<ReductionChirho> {
        let (reduction_chirho, _) = self.run_rewrite_chirho(
            loc_chirho,
            CtFlavourChirho::GivenChirho,
            EqRelChirho::NomEqChirho,
            |rewriter_chirho| rewriter_chirho.one_chirho(ty_chirho),
        )?;
        Ok(reduction_chirho)
    }
}

impl RewriterChirho<'_, '_> {
    fn flavour_role_chirho(self) -> CtFlavourRoleChirho {
        (self.flavour_chirho, self.eq_rel_chirho)
    }

    /// `setEqRel`.
    fn at_chirho(self, eq_rel_chirho: EqRelChirho) -> Self {
        Self {
            eq_rel_chirho,
            ..self
        }
    }

    /// `recordRewriter`.
    fn record_chirho(self, evidence_chirho: &CtEvidenceChirho) {
        if let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = evidence_chirho {
            let TcEvDestChirho::HoleDestChirho(hole_chirho) = wanted_chirho.ctev_dest_chirho else {
                unreachable!("{evidence_chirho:?} rewrites and is no equality");
            };
            self.rewriters_chirho
                .borrow_mut()
                .insert_chirho(hole_chirho);
        }
    }

    /// `rewrite_one`.
    fn one_chirho(self, ty_chirho: TypeChirho) -> TcResultChirho<ReductionChirho> {
        if !ty_chirho.has_any_chirho(CAN_CHANGE_CHIRHO) {
            return Ok(ReductionChirho::refl_chirho(ty_chirho));
        }
        if let Some(ty_chirho) = rewriter_view_chirho(ty_chirho) {
            return self.one_chirho(ty_chirho);
        }
        match ty_chirho.node_chirho() {
            TypeNodeChirho::LitTyChirho(_) => Ok(ReductionChirho::refl_chirho(ty_chirho)),
            TypeNodeChirho::TyVarTyChirho(var_chirho) => self.ty_var_chirho(var_chirho),
            TypeNodeChirho::AppTyChirho(mut function_chirho, argument_chirho) => {
                let mut args_chirho = vec![argument_chirho];
                while let TypeNodeChirho::AppTyChirho(inner_chirho, argument_chirho) =
                    function_chirho.node_chirho()
                {
                    args_chirho.push(argument_chirho);
                    function_chirho = inner_chirho;
                }
                args_chirho.reverse();
                let function_chirho = self.one_chirho(function_chirho)?;
                self.app_ty_args_chirho(function_chirho, &args_chirho)
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                if con_chirho.is_type_family_ty_con_chirho() {
                    self.fam_app_chirho(con_chirho, args_chirho)
                } else {
                    let (co_chirho, args_chirho) = match self.eq_rel_chirho {
                        EqRelChirho::NomEqChirho => self.args_nom_chirho(args_chirho)?,
                        EqRelChirho::ReprEqChirho => self.args_chirho(
                            con_chirho.ty_con_roles_x_chirho(RoleChirho::RepresentationalChirho),
                            args_chirho,
                        )?,
                    };
                    Ok(ReductionChirho::new_chirho(
                        co_chirho,
                        mk_ty_con_app_chirho(con_chirho, &args_chirho),
                    ))
                }
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => {
                let argument_chirho = self.one_chirho(ft_arg_chirho)?;
                let result_chirho = self.one_chirho(ft_res_chirho)?;
                let mult_chirho = self
                    .at_chirho(EqRelChirho::NomEqChirho)
                    .one_chirho(ft_mult_chirho)?;
                Ok(ReductionChirho::new_chirho(
                    CoercionChirho::all_chirho([
                        &mult_chirho.rd_co_chirho,
                        &argument_chirho.rd_co_chirho,
                        &result_chirho.rd_co_chirho,
                    ]),
                    mk_fun_ty_chirho(
                        ft_af_chirho,
                        mult_chirho.rd_type_chirho,
                        argument_chirho.rd_type_chirho,
                        result_chirho.rd_type_chirho,
                    ),
                ))
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                // The kinds of the binders stay as they are: Note [Rewriting under a forall].
                let mut binders_chirho = vec![binder_chirho];
                let mut body_chirho = body_chirho;
                while let Some((binder_chirho, inner_chirho)) =
                    split_for_all_ty_maybe_chirho(body_chirho)
                {
                    binders_chirho.push(binder_chirho);
                    body_chirho = inner_chirho;
                }
                let body_chirho = self.one_chirho(body_chirho)?;
                Ok(ReductionChirho::new_chirho(
                    body_chirho.rd_co_chirho,
                    binders_chirho.into_iter().rev().fold(
                        body_chirho.rd_type_chirho,
                        |body_chirho, binder_chirho| {
                            mk_for_all_ty_chirho(binder_chirho, body_chirho)
                        },
                    ),
                ))
            }
        }
    }

    /// `rewrite_args_fast`, at the nominal role.
    fn args_nom_chirho(
        self,
        args_chirho: &[TypeChirho],
    ) -> TcResultChirho<(CoercionChirho, Vec<TypeChirho>)> {
        self.args_chirho(std::iter::repeat(RoleChirho::NominalChirho), args_chirho)
    }

    /// `rewrite_args_slow`.
    fn args_chirho(
        self,
        roles_chirho: impl Iterator<Item = RoleChirho>,
        args_chirho: &[TypeChirho],
    ) -> TcResultChirho<(CoercionChirho, Vec<TypeChirho>)> {
        let mut co_chirho = CoercionChirho::ReflChirho;
        let mut types_chirho = Vec::with_capacity(args_chirho.len());
        for (role_chirho, arg_chirho) in roles_chirho.zip(args_chirho) {
            let reduction_chirho = match role_chirho {
                RoleChirho::NominalChirho => self
                    .at_chirho(EqRelChirho::NomEqChirho)
                    .one_chirho(*arg_chirho)?,
                RoleChirho::RepresentationalChirho => self
                    .at_chirho(EqRelChirho::ReprEqChirho)
                    .one_chirho(*arg_chirho)?,
                RoleChirho::PhantomChirho => {
                    ReductionChirho::refl_chirho(zonk_tc_type_chirho(*arg_chirho))
                }
            };
            co_chirho = co_chirho.and_chirho(&reduction_chirho.rd_co_chirho);
            types_chirho.push(reduction_chirho.rd_type_chirho);
        }
        Ok((co_chirho, types_chirho))
    }

    /// `rewrite_reduction`.
    fn onwards_chirho(self, reduction_chirho: &ReductionChirho) -> TcResultChirho<ReductionChirho> {
        let next_chirho = Self {
            depth_chirho: self.depth_chirho + 1,
            ..self
        };
        Ok(next_chirho
            .one_chirho(reduction_chirho.rd_type_chirho)?
            .after_chirho(&reduction_chirho.rd_co_chirho))
    }

    /// `rewrite_app_ty_args`.
    fn app_ty_args_chirho(
        self,
        function_chirho: ReductionChirho,
        args_chirho: &[TypeChirho],
    ) -> TcResultChirho<ReductionChirho> {
        if args_chirho.is_empty() {
            return Ok(function_chirho);
        }
        if let Some((con_chirho, first_chirho)) =
            tc_split_ty_con_app_maybe_chirho(function_chirho.rd_type_chirho)
        {
            let (co_chirho, rest_chirho) = match self.eq_rel_chirho {
                EqRelChirho::NomEqChirho => self.args_nom_chirho(args_chirho)?,
                EqRelChirho::ReprEqChirho => self.args_chirho(
                    con_chirho
                        .ty_con_roles_x_chirho(RoleChirho::RepresentationalChirho)
                        .skip(first_chirho.len()),
                    args_chirho,
                )?,
            };
            let mut all_args_chirho = first_chirho.to_vec();
            all_args_chirho.extend(rest_chirho);
            return Ok(ReductionChirho::new_chirho(
                function_chirho.rd_co_chirho.and_chirho(&co_chirho),
                mk_ty_con_app_chirho(con_chirho, &all_args_chirho),
            ));
        }
        let (co_chirho, args_chirho) = self.args_nom_chirho(args_chirho)?;
        Ok(ReductionChirho::new_chirho(
            function_chirho.rd_co_chirho.and_chirho(&co_chirho),
            mk_app_tys_chirho(function_chirho.rd_type_chirho, &args_chirho),
        ))
    }

    /// `rewrite_fam_app`.
    fn fam_app_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> TcResultChirho<ReductionChirho> {
        let arity_chirho = family_chirho.ty_con_arity_chirho();
        if args_chirho.len() == arity_chirho {
            return self.exact_fam_app_chirho(family_chirho, args_chirho);
        }
        let (own_chirho, rest_chirho) = args_chirho.split_at(arity_chirho);
        let reduction_chirho = self.exact_fam_app_chirho(family_chirho, own_chirho)?;
        self.app_ty_args_chirho(reduction_chirho, rest_chirho)
    }

    /// `rewrite_exact_fam_app`, after Note [How to normalise a family application].
    fn exact_fam_app_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> TcResultChirho<ReductionChirho> {
        if self.depth_chirho > self.tcs_chirho.tc_chirho.top_chirho.reduction_depth_chirho {
            let loc_chirho = CtLocChirho {
                ctl_depth_chirho: self.depth_chirho,
                ..self.loc_chirho.clone()
            };
            self.tcs_chirho.check_reduction_depth_chirho(
                &loc_chirho,
                mk_ty_con_app_chirho(family_chirho, args_chirho),
            )?;
        }
        if let Some(reduction_chirho) = self.try_to_reduce_chirho(family_chirho, args_chirho) {
            return self.finish(family_chirho, args_chirho, false, &reduction_chirho);
        }
        let (args_co_chirho, new_args_chirho) = self
            .at_chirho(EqRelChirho::NomEqChirho)
            .args_nom_chirho(args_chirho)?;
        let stuck_chirho = mk_ty_con_app_chirho(family_chirho, &new_args_chirho);
        let TypeNodeChirho::TyConAppChirho(_, new_args_chirho) = stuck_chirho.node_chirho() else {
            unreachable!("{stuck_chirho:?} is no application of {family_chirho:?}");
        };
        let known_chirho = self.tcs_chirho.lookup_fam_app_inert_chirho(
            |rewriter_chirho| eq_can_rewrite_fr_chirho(rewriter_chirho, self.flavour_role_chirho()),
            family_chirho,
            new_args_chirho,
        );
        if let Some(known_chirho) = known_chirho {
            self.record_chirho(&known_chirho.eq_ev_chirho);
            let reduction_chirho = ReductionChirho::new_chirho(
                known_chirho.eq_ev_chirho.coercion_chirho(),
                known_chirho.eq_rhs_chirho,
            )
            .after_chirho(&args_co_chirho);
            return self.finish(
                family_chirho,
                args_chirho,
                known_chirho.eq_ev_chirho.is_given_chirho(),
                &reduction_chirho,
            );
        }
        if let Some(reduction_chirho) = self.try_to_reduce_chirho(family_chirho, new_args_chirho) {
            return self.finish(
                family_chirho,
                args_chirho,
                true,
                &reduction_chirho.after_chirho(&args_co_chirho),
            );
        }
        Ok(ReductionChirho::new_chirho(
            args_co_chirho,
            mk_ty_con_app_chirho(family_chirho, new_args_chirho),
        ))
    }

    /// `finish` in `rewrite_exact_fam_app`.
    fn finish(
        self,
        family_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
        use_cache_chirho: bool,
        reduction_chirho: &ReductionChirho,
    ) -> TcResultChirho<ReductionChirho> {
        let last_chirho = self.onwards_chirho(reduction_chirho)?;
        if use_cache_chirho && self.eq_rel_chirho == EqRelChirho::NomEqChirho {
            self.tcs_chirho.extend_fam_app_cache_chirho(
                family_chirho,
                args_chirho,
                last_chirho.clone(),
            );
        }
        Ok(last_chirho)
    }

    /// `try_to_reduce`.
    fn try_to_reduce_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<ReductionChirho> {
        self.tcs_chirho
            .lookup_fam_app_cache_chirho(family_chirho, args_chirho)
            .or_else(|| self.tcs_chirho.match_fam_chirho(family_chirho, args_chirho))
    }

    /// `rewriteTyVar`.
    fn ty_var_chirho(self, var_chirho: TyVarChirho) -> TcResultChirho<ReductionChirho> {
        // `rewrite_tyvar1`.
        if let Some(solution_chirho) = var_chirho.solution_chirho() {
            return self.onwards_chirho(&ReductionChirho::refl_chirho(solution_chirho));
        }
        // `rewrite_tyvar2`.
        let known_chirho = self.tcs_chirho.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .find_eq_chirho(CanEqLhsChirho::TyVarLhsChirho(var_chirho))
                .iter()
                .find(|eq_chirho| {
                    eq_can_rewrite_fr_chirho(
                        eq_chirho.flavour_role_chirho(),
                        self.flavour_role_chirho(),
                    )
                })
                .cloned()
        });
        match known_chirho {
            Some(known_chirho) => {
                self.record_chirho(&known_chirho.eq_ev_chirho);
                self.onwards_chirho(&ReductionChirho::new_chirho(
                    known_chirho.eq_ev_chirho.coercion_chirho(),
                    known_chirho.eq_rhs_chirho,
                ))
            }
            None => Ok(ReductionChirho::refl_chirho(mk_ty_var_ty_chirho(
                zonk_ty_var_kind_chirho(var_chirho),
            ))),
        }
    }
}

/// A type without any of these is rewritten already.
const CAN_CHANGE_CHIRHO: TypeFlagsChirho = TypeFlagsChirho::TY_VAR_CHIRHO
    .with_chirho(TypeFlagsChirho::SYNONYM_CHIRHO)
    .with_chirho(TypeFlagsChirho::FAMILY_CHIRHO);
