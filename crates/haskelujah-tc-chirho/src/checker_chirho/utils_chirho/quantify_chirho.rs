// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which variables to quantify over, and their skolemisation: the second half of
//! `compiler/GHC/Tc/Utils/TcMType.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::meta_vars_chirho::skolem_details_chirho;
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho, TcRnMessageChirho};
use crate::checker_chirho::things_chirho::{
    TyConKeyChirho, lifted_rep_ty_chirho, lifted_type_kind_chirho, many_ty_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    DTyVarSetChirho, KindChirho, SkolemInfoChirho, TcLevelChirho, TcTyVarDetailsChirho,
    TidyEnvChirho, TyVarChirho, TyVarSetChirho, TypeChirho, TypeNodeChirho, is_levity_ty_chirho,
    is_lifted_type_kind_chirho, is_multiplicity_ty_chirho, is_runtime_rep_ty_chirho,
    mk_ty_var_ty_chirho, scoped_sort_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_type_list_chirho,
};
use crate::checker_chirho::zonk_chirho::{
    write_meta_ty_var_chirho, zonk_tc_ty_var_to_tc_ty_var_chirho, zonk_tc_type_chirho,
    zonk_ty_var_kind_chirho,
};

/// `CandidatesQTvs`: the variables that may be quantified over, those that kinds depend on
/// apart from the rest.
#[derive(Clone, Default, Debug)]
pub struct CandidatesQTvsChirho {
    pub dv_kvs_chirho: DTyVarSetChirho,
    pub dv_tvs_chirho: DTyVarSetChirho,
}

/// `NonStandardDefaultingStrategy`: what to do with variables of kinds `RuntimeRep`, `Levity`
/// and `Multiplicity`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NonStandardDefaultingChirho {
    DefaultNonStandardTyVarsChirho,
    TryNotToDefaultNonStandardTyVarsChirho,
}

/// `DefaultingStrategy`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DefaultingChirho {
    /// Without `PolyKinds`, every kind variable becomes `Type`.
    DefaultKindVarsChirho,
    NonStandardDefaultingChirho(NonStandardDefaultingChirho),
}

impl CandidatesQTvsChirho {
    /// `isEmptyCandidates`.
    pub fn is_empty_chirho(&self) -> bool {
        self.dv_kvs_chirho.is_empty_chirho() && self.dv_tvs_chirho.is_empty_chirho()
    }

    /// `candidateVars`: the ones kinds depend on, in dependency order, and the others.
    pub fn vars_chirho(&self) -> (Vec<TyVarChirho>, Vec<TyVarChirho>) {
        let rest_chirho = self
            .dv_tvs_chirho
            .elems_chirho()
            .iter()
            .copied()
            .filter(|var_chirho| !self.dv_kvs_chirho.contains_chirho(*var_chirho));
        (
            scoped_sort_chirho(self.dv_kvs_chirho.elems_chirho()),
            rest_chirho.collect(),
        )
    }

    /// `weedOutCandidates`, `delCandidates`.
    pub fn retain_chirho(&mut self, mut keep_chirho: impl FnMut(TyVarChirho) -> bool) {
        self.dv_kvs_chirho.retain_chirho(&mut keep_chirho);
        self.dv_tvs_chirho.retain_chirho(keep_chirho);
    }

    /// `partitionCandidates`: takes out those that satisfy the test.
    pub fn extract_chirho(
        &mut self,
        wanted_chirho: impl Fn(TyVarChirho) -> bool,
    ) -> TyVarSetChirho {
        let mut extracted_chirho = TyVarSetChirho::default();
        self.retain_chirho(|var_chirho| {
            let take_out_chirho = wanted_chirho(var_chirho);
            if take_out_chirho {
                extracted_chirho.insert_chirho(var_chirho);
            }
            !take_out_chirho
        });
        extracted_chirho
    }
}

/// `collect_cand_qtvs`.
struct CollectorChirho {
    /// The type for the message.
    whole_chirho: TypeChirho,
    level_chirho: TcLevelChirho,
    bound_chirho: Vec<TyVarChirho>,
    found_chirho: CandidatesQTvsChirho,
}

impl CollectorChirho {
    fn collect_chirho(
        &mut self,
        tc_chirho: TcMChirho<'_>,
        dependent_chirho: bool,
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<()> {
        match ty_chirho.node_chirho() {
            TypeNodeChirho::LitTyChirho(_) => Ok(()),
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.collect_chirho(tc_chirho, dependent_chirho, function_chirho)?;
                self.collect_chirho(tc_chirho, dependent_chirho, argument_chirho)
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                let mut binders_chirho = con_chirho.ty_con_binders_chirho().iter();
                args_chirho.iter().try_for_each(|arg_chirho| {
                    let named_chirho = binders_chirho
                        .next()
                        .is_some_and(|binder_chirho| binder_chirho.flag_chirho.is_named_chirho());
                    self.collect_chirho(tc_chirho, dependent_chirho || named_chirho, *arg_chirho)
                })
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => [ft_mult_chirho, ft_arg_chirho, ft_res_chirho]
                .into_iter()
                .try_for_each(|part_chirho| {
                    self.collect_chirho(tc_chirho, dependent_chirho, part_chirho)
                }),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.collect_chirho(tc_chirho, true, binder_chirho.kind_chirho())?;
                self.bound_chirho.push(binder_chirho.var_chirho);
                let result_chirho = self.collect_chirho(tc_chirho, dependent_chirho, body_chirho);
                self.bound_chirho.pop();
                result_chirho
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho)
                if self.bound_chirho.contains(&var_chirho) =>
            {
                Ok(())
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) => match var_chirho.solution_chirho() {
                Some(solution_chirho) => {
                    self.collect_chirho(tc_chirho, dependent_chirho, solution_chirho)
                }
                None => self.collect_var_chirho(tc_chirho, dependent_chirho, var_chirho),
            },
        }
    }

    fn collect_var_chirho(
        &mut self,
        tc_chirho: TcMChirho<'_>,
        dependent_chirho: bool,
        var_chirho: TyVarChirho,
    ) -> TcResultChirho<()> {
        let from_outside_chirho = self
            .level_chirho
            .deeper_than_or_same_chirho(var_chirho.level_chirho());
        // Such a skolem is bound further in; it will be reported as escaping.
        let from_inside_chirho = var_chirho.is_skolem_ty_var_chirho()
            && var_chirho
                .level_chirho()
                .strictly_deeper_than_chirho(self.level_chirho.push_chirho());
        if from_outside_chirho
            || from_inside_chirho
            || self.found_chirho.dv_kvs_chirho.contains_chirho(var_chirho)
            || (!dependent_chirho && self.found_chirho.dv_tvs_chirho.contains_chirho(var_chirho))
        {
            return Ok(());
        }
        let kind_chirho = zonk_tc_type_chirho(var_chirho.kind_chirho());
        let kind_vars_chirho = ty_co_vars_of_type_chirho(kind_chirho);
        if self
            .bound_chirho
            .iter()
            .any(|bound_chirho| kind_vars_chirho.contains_chirho(*bound_chirho))
        {
            return tc_chirho.naughty_quantification_chirho(
                self.whole_chirho,
                var_chirho,
                &kind_vars_chirho,
                &self.bound_chirho,
            );
        }
        let var_chirho = var_chirho.set_kind_chirho(kind_chirho);
        if dependent_chirho {
            self.found_chirho.dv_kvs_chirho.insert_chirho(var_chirho);
        } else {
            self.found_chirho.dv_tvs_chirho.insert_chirho(var_chirho);
        }
        // The variables of its kind: the ones bound outside it are not in its scope.
        self.collect_chirho(tc_chirho, true, kind_chirho)
    }
}

impl TcMChirho<'_> {
    fn collect_candidates_chirho(
        self,
        mut found_chirho: CandidatesQTvsChirho,
        dependent_chirho: bool,
        types_chirho: &[TypeChirho],
    ) -> TcResultChirho<CandidatesQTvsChirho> {
        for ty_chirho in types_chirho {
            let mut collector_chirho = CollectorChirho {
                whole_chirho: *ty_chirho,
                level_chirho: self.level_chirho(),
                bound_chirho: Vec::new(),
                found_chirho,
            };
            collector_chirho.collect_chirho(self, dependent_chirho, *ty_chirho)?;
            found_chirho = collector_chirho.found_chirho;
        }
        Ok(found_chirho)
    }

    /// `candidateQTyVarsOfTypes`, `candidateQTyVarsOfType`.
    pub fn candidate_q_ty_vars_of_types_chirho(
        self,
        types_chirho: &[TypeChirho],
    ) -> TcResultChirho<CandidatesQTvsChirho> {
        self.collect_candidates_chirho(CandidatesQTvsChirho::default(), false, types_chirho)
    }

    /// `candidateQTyVarsOfKinds`, `candidateQTyVarsOfKind`.
    pub fn candidate_q_ty_vars_of_kinds_chirho(
        self,
        kinds_chirho: &[KindChirho],
    ) -> TcResultChirho<CandidatesQTvsChirho> {
        self.collect_candidates_chirho(CandidatesQTvsChirho::default(), true, kinds_chirho)
    }

    /// `candidateQTyVarsWithBinders`.
    pub fn candidate_q_ty_vars_with_binders_chirho(
        self,
        bound_chirho: &[TyVarChirho],
        ty_chirho: TypeChirho,
    ) -> TcResultChirho<CandidatesQTvsChirho> {
        let kinds_chirho: Vec<_> = bound_chirho
            .iter()
            .map(|var_chirho| var_chirho.kind_chirho())
            .collect();
        let found_chirho = self.candidate_q_ty_vars_of_kinds_chirho(&kinds_chirho)?;
        let mut found_chirho = self.collect_candidates_chirho(found_chirho, false, &[ty_chirho])?;
        found_chirho.retain_chirho(|var_chirho| !bound_chirho.contains(&var_chirho));
        Ok(found_chirho)
    }

    /// `naughtyQuantification`: the variable would have to be quantified outside a variable
    /// its kind mentions.
    fn naughty_quantification_chirho<T>(
        self,
        whole_chirho: TypeChirho,
        var_chirho: TyVarChirho,
        kind_vars_chirho: &TyVarSetChirho,
        bound_chirho: &[TyVarChirho],
    ) -> TcResultChirho<T> {
        let whole_chirho = zonk_tc_type_chirho(whole_chirho);
        let escapees_chirho = kind_vars_chirho
            .iter_chirho()
            .filter(|var_chirho| bound_chirho.contains(var_chirho))
            .map(zonk_tc_ty_var_to_tc_ty_var_chirho)
            .collect();
        let mut env_chirho = TidyEnvChirho::default();
        env_chirho.free_ty_vars_chirho(&ty_co_vars_of_type_list_chirho(whole_chirho));
        self.fail_with_chirho(TcRnMessageChirho::SkolemEscapeChirho(
            escapees_chirho,
            var_chirho,
            env_chirho.type_chirho(whole_chirho),
        ))
    }

    /// `quantifyTyVars`: skolems for the candidates that defaulting leaves.
    pub fn quantify_ty_vars_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        strategy_chirho: NonStandardDefaultingChirho,
        candidates_chirho: &CandidatesQTvsChirho,
    ) -> Vec<TyVarChirho> {
        self.default_ty_vars_chirho(strategy_chirho, candidates_chirho)
            .into_iter()
            .map(|var_chirho| self.skolemise_quantified_ty_var_chirho(info_chirho, var_chirho))
            .collect()
    }

    /// `zonkAndSkolemise`.
    pub fn zonk_and_skolemise_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        if var_chirho.is_ty_var_ty_var_chirho() {
            self.skolemise_quantified_ty_var_chirho(
                info_chirho,
                zonk_tc_ty_var_to_tc_ty_var_chirho(var_chirho),
            )
        } else {
            zonk_ty_var_kind_chirho(var_chirho)
        }
    }

    /// `skolemiseQuantifiedTyVar`.
    ///
    /// # Panics
    /// When the variable is not one of the checker's.
    pub fn skolemise_quantified_ty_var_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        match var_chirho.details_chirho() {
            Some(TcTyVarDetailsChirho::MetaTvChirho(_)) => {
                self.skolemise_unbound_meta_ty_var_chirho(info_chirho, var_chirho)
            }
            Some(TcTyVarDetailsChirho::SkolemTvChirho { level_chirho, .. }) => {
                TyVarChirho::new_tc_chirho(
                    var_chirho.name_chirho(),
                    zonk_tc_type_chirho(var_chirho.kind_chirho()),
                    skolem_details_chirho(info_chirho, *level_chirho, false),
                )
            }
            _ => panic!("quantification over {var_chirho:?}"),
        }
    }

    /// `skolemiseUnboundMetaTyVar`.
    fn skolemise_unbound_meta_ty_var_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        let name_chirho = if var_chirho.name_chirho().is_system_chirho() {
            NameChirho::internal_chirho(
                var_chirho.name_chirho().occ_chirho(),
                self.lcl_chirho.tcl_loc_chirho,
            )
        } else {
            var_chirho.name_chirho()
        };
        let skolem_chirho = TyVarChirho::new_tc_chirho(
            name_chirho,
            zonk_tc_type_chirho(var_chirho.kind_chirho()),
            skolem_details_chirho(info_chirho, self.level_chirho().push_chirho(), false),
        );
        // The skolem is one level deeper than the variable may stand for, because the
        // implication it belongs to is made afterwards; `writeMetaTyVar` without its checks.
        if let Some(meta_chirho) = var_chirho.meta_chirho() {
            meta_chirho.mtv_ref_chirho.set(
                crate::checker_chirho::types_chirho::MetaDetailsChirho::IndirectChirho(
                    mk_ty_var_ty_chirho(skolem_chirho),
                ),
            );
        }
        skolem_chirho
    }

    /// `defaultTyVar`: tells whether the variable is no longer one to quantify over.
    pub fn default_ty_var_chirho(
        self,
        strategy_chirho: DefaultingChirho,
        var_chirho: TyVarChirho,
    ) -> bool {
        if !var_chirho.is_meta_ty_var_chirho() || var_chirho.is_ty_var_ty_var_chirho() {
            return false;
        }
        let non_standard_chirho = strategy_chirho
            != DefaultingChirho::NonStandardDefaultingChirho(
                NonStandardDefaultingChirho::TryNotToDefaultNonStandardTyVarsChirho,
            );
        let kind_chirho = var_chirho.kind_chirho();
        let default_chirho = if !non_standard_chirho {
            None
        } else if is_runtime_rep_ty_chirho(kind_chirho) {
            Some(lifted_rep_ty_chirho())
        } else if is_levity_ty_chirho(kind_chirho) {
            Some(ty_con_ty_chirho(TyConKeyChirho::LiftedKeyChirho))
        } else if is_multiplicity_ty_chirho(kind_chirho) {
            Some(many_ty_chirho())
        } else {
            None
        };
        if let Some(ty_chirho) = default_chirho {
            write_meta_ty_var_chirho(var_chirho, ty_chirho);
            return true;
        }
        if var_chirho.is_concrete_ty_var_chirho() {
            // It cannot be quantified over, so it belongs to the outer level.
            self.promote_meta_ty_var_to_chirho(self.level_chirho(), var_chirho);
            return true;
        }
        if strategy_chirho != DefaultingChirho::DefaultKindVarsChirho {
            return false;
        }
        if is_lifted_type_kind_chirho(kind_chirho) {
            write_meta_ty_var_chirho(var_chirho, lifted_type_kind_chirho());
            return true;
        }
        let mut env_chirho = TidyEnvChirho::default();
        let var_chirho = env_chirho.free_ty_var_chirho(var_chirho);
        self.add_err_chirho(TcRnMessageChirho::CannotDefaultKindVarChirho(
            var_chirho,
            var_chirho.kind_chirho(),
        ));
        false
    }

    /// `defaultTyVars`: gives the ones that were not defaulted.
    pub fn default_ty_vars_chirho(
        self,
        strategy_chirho: NonStandardDefaultingChirho,
        candidates_chirho: &CandidatesQTvsChirho,
    ) -> Vec<TyVarChirho> {
        let for_types_chirho = DefaultingChirho::NonStandardDefaultingChirho(strategy_chirho);
        let for_kinds_chirho = if self.xopt_chirho(ExtensionChirho::PolyKindsChirho) {
            for_types_chirho
        } else {
            DefaultingChirho::DefaultKindVarsChirho
        };
        let (mut kinds_chirho, mut types_chirho) = candidates_chirho.vars_chirho();
        kinds_chirho
            .retain(|var_chirho| !self.default_ty_var_chirho(for_kinds_chirho, *var_chirho));
        types_chirho
            .retain(|var_chirho| !self.default_ty_var_chirho(for_types_chirho, *var_chirho));
        kinds_chirho.append(&mut types_chirho);
        kinds_chirho
    }

    /// `doNotQuantifyTyVars`: variables that are left where none may be are an error.
    pub fn do_not_quantify_ty_vars_chirho(
        self,
        candidates_chirho: &CandidatesQTvsChirho,
    ) -> TcResultChirho<()> {
        let mut left_chirho = self.default_ty_vars_chirho(
            NonStandardDefaultingChirho::DefaultNonStandardTyVarsChirho,
            candidates_chirho,
        );
        left_chirho.retain(|var_chirho| var_chirho.is_meta_ty_var_chirho());
        if left_chirho.is_empty() {
            return Ok(());
        }
        let tidy_chirho = TidyEnvChirho::default().free_ty_vars_chirho(&left_chirho);
        self.fail_with_chirho(TcRnMessageChirho::UninferrableTyVarChirho(tidy_chirho))
    }
}
