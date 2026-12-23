// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Solves class constraints: from what is inert, from instances, and through functional
//! dependencies. `compiler/GHC/Tc/Solver/Dict.hs`, and `compiler/GHC/Tc/Solver/Irred.hs` for
//! the constraints that are of no known form.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::convert::Infallible;
use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtLocChirho, CtOriginChirho, DictCtChirho, EvExprChirho,
    InteractingCtChirho, IrredCtChirho, RewriterSetChirho,
};
use crate::checker_chirho::instance_chirho::{
    ClsInstResultChirho, InstanceWhatChirho, OneInstChirho, improve_from_another_chirho,
    improve_from_inst_env_chirho, match_equality_inst_chirho,
};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::solver_chirho::inert_chirho::{
    InteractResultChirho, prohibited_super_class_solve_chirho, solve_one_from_the_other_chirho,
};
use crate::checker_chirho::solver_chirho::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::things_chirho::{
    ClassChirho, class_method_inst_ty_chirho, could_be_ip_like_chirho, is_equality_class_chirho,
    mk_class_pred_chirho,
};
use crate::checker_chirho::types_chirho::TypeChirho;

impl TcSChirho<'_> {
    /// `solveDictNC`.
    pub fn solve_dict_nc_chirho(
        self,
        evidence_chirho: CtEvidenceChirho,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
    ) -> StageChirho<Infallible> {
        let dict_chirho = self.can_dict_ct_chirho(evidence_chirho, class_chirho, args_chirho)?;
        self.solve_dict_chirho(dict_chirho)
    }

    /// `solveDict`.
    pub fn solve_dict_chirho(self, dict_chirho: DictCtChirho) -> StageChirho<Infallible> {
        if is_equality_class_chirho(dict_chirho.di_cls_chirho) {
            return self.solve_equality_dict_chirho(&dict_chirho);
        }
        self.try_inert_dicts_chirho(&dict_chirho)?;
        self.try_instances_chirho(&dict_chirho)?;
        self.do_local_fun_dep_improvement_chirho(&dict_chirho)?;
        self.do_top_fun_dep_improvement_chirho(&dict_chirho)?;
        self.add_inert_dict_chirho(dict_chirho);
        Err(StopChirho::SolvedChirho)
    }

    /// `solveEqualityDict`: `~`, `~~` and `Coercible` are solved by unifying, and as givens
    /// they are the equality in them.
    fn solve_equality_dict_chirho(self, dict_chirho: &DictCtChirho) -> StageChirho<Infallible> {
        let (class_chirho, args_chirho) = (dict_chirho.di_cls_chirho, dict_chirho.di_tys_chirho);
        match &dict_chirho.di_ev_chirho {
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                let (rel_chirho, left_chirho, right_chirho) =
                    match_equality_inst_chirho(class_chirho, args_chirho);
                let unified_chirho = self.wrap_unifier_chirho(
                    &dict_chirho.di_ev_chirho,
                    rel_chirho,
                    |tc_chirho, env_chirho| {
                        tc_chirho.u_type_chirho(env_chirho, left_chirho, right_chirho)
                    },
                );
                let term_chirho = EvExprChirho::dict_app_chirho(
                    class_chirho,
                    args_chirho,
                    [EvExprChirho::CoercionChirho(unified_chirho.result_chirho)],
                );
                self.set_wanted_ev_term_chirho(
                    wanted_chirho.ctev_dest_chirho,
                    true,
                    term_chirho.into(),
                );
                Err(StopChirho::SolvedChirho)
            }
            CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                let [selector_chirho] = class_chirho.class_sc_sel_ids_chirho() else {
                    unreachable!("{class_chirho:?} has one superclass");
                };
                let term_chirho = EvExprChirho::id_app_chirho(
                    *selector_chirho,
                    args_chirho,
                    [EvExprChirho::VarChirho(given_chirho.ctev_evar_chirho)],
                );
                let equality_chirho = self.new_given_chirho(
                    given_chirho.ctev_loc_chirho.clone(),
                    class_method_inst_ty_chirho(*selector_chirho, args_chirho),
                    term_chirho.into(),
                );
                StopChirho::again_chirho(CtChirho::CNonCanonicalChirho(equality_chirho))
            }
        }
    }

    /// `tryInertDicts`.
    fn try_inert_dicts_chirho(self, dict_chirho: &DictCtChirho) -> StageChirho<()> {
        let known_chirho = self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .inert_dicts_chirho
                .get_dict_chirho(dict_chirho.di_cls_chirho, dict_chirho.di_tys_chirho)
                .cloned()
        });
        let Some(known_chirho) = known_chirho else {
            return Ok(());
        };
        if self
            .try_short_cut_solver_chirho(known_chirho.di_ev_chirho.is_given_chirho(), dict_chirho)?
        {
            return Err(StopChirho::SolvedChirho);
        }
        if prohibited_super_class_solve_chirho(
            known_chirho.di_ev_chirho.loc_chirho(),
            dict_chirho.di_ev_chirho.loc_chirho(),
        ) {
            return Ok(());
        }
        let (known_ev_chirho, own_ev_chirho) = (
            known_chirho.di_ev_chirho.clone(),
            dict_chirho.di_ev_chirho.clone(),
        );
        match solve_one_from_the_other_chirho(
            &CtChirho::CDictCanChirho(known_chirho),
            &CtChirho::CDictCanChirho(dict_chirho.clone()),
        ) {
            InteractResultChirho::KeepInertChirho => {
                self.set_ev_bind_if_wanted_chirho(
                    &own_ev_chirho,
                    true,
                    known_ev_chirho.term_chirho(),
                );
                Err(StopChirho::SolvedChirho)
            }
            InteractResultChirho::KeepWorkChirho => {
                self.set_ev_bind_if_wanted_chirho(
                    &known_ev_chirho,
                    true,
                    own_ev_chirho.term_chirho(),
                );
                self.change_cans_chirho(|cans_chirho| cans_chirho.del_dict_chirho(dict_chirho));
                Ok(())
            }
        }
    }

    /// `tryShortCutSolver`: solves a wanted from instances alone though a given would do,
    /// which makes better code (`-fsolve-constant-dicts`).
    fn try_short_cut_solver_chirho(
        self,
        try_it_chirho: bool,
        dict_chirho: &DictCtChirho,
    ) -> TcResultChirho<bool> {
        let suits_chirho = try_it_chirho
            && dict_chirho.di_ev_chirho.is_wanted_chirho()
            && self.tc_chirho.top_chirho.solve_constant_dicts_chirho
            && !self
                .tc_chirho
                .xopt_chirho(ExtensionChirho::IncoherentInstancesChirho)
            && !could_be_ip_like_chirho(dict_chirho.di_ev_chirho.pred_chirho());
        if !suits_chirho {
            return Ok(false);
        }
        self.try_short_cut_chirho(|tcs_chirho| {
            let residual_chirho = tcs_chirho
                .solve_simple_wanteds_chirho(vec![CtChirho::CDictCanChirho(dict_chirho.clone())])?;
            Ok(residual_chirho.is_empty_chirho())
        })
    }

    /// `tryInstances`.
    fn try_instances_chirho(self, dict_chirho: &DictCtChirho) -> StageChirho<()> {
        if dict_chirho.di_ev_chirho.is_given_chirho() {
            return Ok(());
        }
        let solved_chirho = self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .lookup_solved_dict_chirho(dict_chirho.di_cls_chirho, dict_chirho.di_tys_chirho)
                .map(CtEvidenceChirho::term_chirho)
        });
        if let Some(term_chirho) = solved_chirho {
            self.set_ev_bind_if_wanted_chirho(&dict_chirho.di_ev_chirho, true, term_chirho);
            return Err(StopChirho::SolvedChirho);
        }
        let found_chirho = self.match_class_inst_chirho(
            dict_chirho.di_cls_chirho,
            dict_chirho.di_tys_chirho,
            dict_chirho.di_ev_chirho.loc_chirho(),
        );
        let ClsInstResultChirho::OneInstChirho(instance_chirho) = found_chirho else {
            return Ok(());
        };
        let is_local_chirho = matches!(
            instance_chirho.cir_what_chirho,
            InstanceWhatChirho::LocalInstanceChirho
        );
        if self.try_short_cut_solver_chirho(is_local_chirho, dict_chirho)? {
            return Err(StopChirho::SolvedChirho);
        }
        self.add_safe_overlap_failure_chirho(instance_chirho.cir_what_chirho, dict_chirho);
        self.add_solved_dict_chirho(instance_chirho.cir_what_chirho, dict_chirho);
        self.choose_instance_chirho(&dict_chirho.di_ev_chirho, instance_chirho)?;
        Err(StopChirho::SolvedChirho)
    }

    /// `chooseInstance`: what the instance needs becomes work.
    pub fn choose_instance_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        instance_chirho: OneInstChirho,
    ) -> TcResultChirho<()> {
        let loc_chirho = deeper_loc_chirho(evidence_chirho.loc_chirho());
        self.check_reduction_depth_chirho(&loc_chirho, evidence_chirho.pred_chirho())?;
        let rewriters_chirho = evidence_chirho.rewriters_chirho();
        let needs_chirho: Vec<_> = instance_chirho
            .cir_new_theta_chirho
            .iter()
            .map(|pred_chirho| self.new_wanted_chirho(&loc_chirho, &rewriters_chirho, *pred_chirho))
            .collect();
        let term_chirho = (instance_chirho.cir_mk_ev_chirho)(
            needs_chirho
                .iter()
                .map(|need_chirho| need_chirho.expr_chirho())
                .collect(),
        );
        self.set_ev_bind_if_wanted_chirho(
            evidence_chirho,
            instance_chirho.cir_canonical_chirho,
            term_chirho,
        );
        self.emit_work_nc_chirho(
            needs_chirho
                .into_iter()
                .filter_map(|need_chirho| need_chirho.fresh_chirho()),
        );
        Ok(())
    }

    /// `doLocalFunDepImprovement`.
    fn do_local_fun_dep_improvement_chirho(self, dict_chirho: &DictCtChirho) -> StageChirho<()> {
        if dict_chirho.di_cls_chirho.class_fun_deps_chirho().is_empty() {
            return Ok(());
        }
        let (work_ev_chirho, work_pred_chirho) = (
            &dict_chirho.di_ev_chirho,
            dict_chirho.di_ev_chirho.pred_chirho(),
        );
        let others_chirho: Vec<CtEvidenceChirho> = self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .inert_dicts_chirho
                .of_con_chirho(dict_chirho.di_cls_chirho.class_ty_con_chirho())
                // Note [No Given/Given fundeps].
                .filter(|other_chirho| {
                    work_ev_chirho.is_wanted_chirho()
                        || other_chirho.di_ev_chirho.is_wanted_chirho()
                })
                .map(|other_chirho| other_chirho.di_ev_chirho.clone())
                .collect()
        });
        let mut improved_chirho = false;
        for other_chirho in others_chirho {
            let loc_chirho = CtLocChirho {
                ctl_depth_chirho: work_ev_chirho
                    .loc_chirho()
                    .ctl_depth_chirho
                    .max(other_chirho.loc_chirho().ctl_depth_chirho),
                ..work_ev_chirho.loc_chirho().with_origin_chirho(
                    CtOriginChirho::FunDepOrigin1Chirho(Box::new([
                        interacting_chirho(work_ev_chirho),
                        interacting_chirho(&other_chirho),
                    ])),
                )
            };
            let equations_chirho = improve_from_another_chirho(
                &(loc_chirho, other_chirho.rewriters_chirho()),
                other_chirho.pred_chirho(),
                work_pred_chirho,
            );
            improved_chirho |= self.emit_fun_dep_wanteds_chirho(work_ev_chirho, &equations_chirho);
        }
        if improved_chirho {
            return StopChirho::again_chirho(CtChirho::CDictCanChirho(dict_chirho.clone()));
        }
        Ok(())
    }

    /// `doTopFunDepImprovement`.
    fn do_top_fun_dep_improvement_chirho(self, dict_chirho: &DictCtChirho) -> StageChirho<()> {
        if dict_chirho.di_ev_chirho.is_given_chirho()
            || dict_chirho.di_cls_chirho.class_fun_deps_chirho().is_empty()
        {
            return Ok(());
        }
        let loc_chirho = dict_chirho.di_ev_chirho.loc_chirho();
        let pred_chirho = dict_chirho.di_ev_chirho.pred_chirho();
        let equations_chirho = improve_from_inst_env_chirho(
            self.tc_chirho.gbl_chirho.inst_envs_chirho(),
            |instance_chirho| {
                let origin_chirho = CtOriginChirho::FunDepOrigin2Chirho(
                    pred_chirho,
                    loc_chirho.ctl_origin_chirho.clone(),
                    mk_class_pred_chirho(
                        dict_chirho.di_cls_chirho,
                        &instance_chirho.head_chirho().types_chirho,
                    ),
                    instance_chirho.dfun_chirho().name_chirho().span_chirho(),
                );
                (
                    loc_chirho.with_origin_chirho(origin_chirho),
                    RewriterSetChirho::default(),
                )
            },
            dict_chirho.di_cls_chirho,
            dict_chirho.di_tys_chirho,
        );
        if self.emit_fun_dep_wanteds_chirho(&dict_chirho.di_ev_chirho, &equations_chirho) {
            return StopChirho::again_chirho(CtChirho::CDictCanChirho(dict_chirho.clone()));
        }
        Ok(())
    }

    /// `solveIrred`.
    pub fn solve_irred_chirho(self, irred_chirho: IrredCtChirho) -> StageChirho<Infallible> {
        self.try_inert_irreds_chirho(&irred_chirho)?;
        self.try_qcs_irred_chirho(&irred_chirho.ir_ev_chirho)?;
        self.add_inert_irred_chirho(irred_chirho);
        Err(StopChirho::SolvedChirho)
    }

    /// `tryInertIrreds`.
    fn try_inert_irreds_chirho(self, irred_chirho: &IrredCtChirho) -> StageChirho<()> {
        let known_chirho = self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .find_matching_irreds_chirho(&irred_chirho.ir_ev_chirho)
                .into_iter()
                .next()
        });
        let Some((known_chirho, _)) = known_chirho else {
            return Ok(());
        };
        // Each insoluble wanted is reported: Note [Insoluble irreds].
        let interacts_chirho = !irred_chirho.ir_reason_chirho.is_insoluble_chirho()
            || known_chirho.ir_ev_chirho.is_given_chirho()
            || irred_chirho.ir_ev_chirho.is_given_chirho();
        if !interacts_chirho {
            return Ok(());
        }
        let own_ct_chirho = CtChirho::CIrredCanChirho(irred_chirho.clone());
        match solve_one_from_the_other_chirho(
            &CtChirho::CIrredCanChirho(known_chirho.clone()),
            &own_ct_chirho,
        ) {
            InteractResultChirho::KeepInertChirho => {
                self.set_ev_bind_if_wanted_chirho(
                    &irred_chirho.ir_ev_chirho,
                    true,
                    known_chirho.ir_ev_chirho.term_chirho(),
                );
                Err(StopChirho::SolvedChirho)
            }
            InteractResultChirho::KeepWorkChirho => {
                self.set_ev_bind_if_wanted_chirho(
                    &known_chirho.ir_ev_chirho,
                    true,
                    irred_chirho.ir_ev_chirho.term_chirho(),
                );
                self.change_cans_chirho(|cans_chirho| {
                    for (other_chirho, _) in
                        cans_chirho.find_matching_irreds_chirho(&irred_chirho.ir_ev_chirho)
                    {
                        cans_chirho.del_irred_chirho(&other_chirho);
                    }
                });
                Ok(())
            }
        }
    }

    /// `tryQCsIrredCt`: a quantified given may have any constraint as its body.
    fn try_qcs_irred_chirho(self, evidence_chirho: &CtEvidenceChirho) -> StageChirho<()> {
        if evidence_chirho.is_given_chirho() {
            return Ok(());
        }
        match self
            .match_local_inst_chirho(evidence_chirho.pred_chirho(), evidence_chirho.loc_chirho())
        {
            ClsInstResultChirho::OneInstChirho(instance_chirho) => {
                self.choose_instance_chirho(evidence_chirho, instance_chirho)?;
                Err(StopChirho::SolvedChirho)
            }
            _ => Ok(()),
        }
    }
}

/// `deeper_loc` in `checkInstanceOK`: one step further down, and no superclass of an
/// instance is naked any more.
fn deeper_loc_chirho(loc_chirho: &CtLocChirho) -> CtLocChirho {
    let deeper_chirho = loc_chirho.bump_depth_chirho();
    match &*loc_chirho.ctl_origin_chirho {
        CtOriginChirho::ScOriginChirho(what_chirho, true) => deeper_chirho
            .with_origin_chirho(CtOriginChirho::ScOriginChirho(what_chirho.clone(), false)),
        _ => deeper_chirho,
    }
}

fn interacting_chirho(evidence_chirho: &CtEvidenceChirho) -> InteractingCtChirho {
    InteractingCtChirho {
        pred_chirho: evidence_chirho.pred_chirho(),
        origin_chirho: Rc::clone(evidence_chirho.origin_chirho()),
        span_chirho: evidence_chirho.loc_chirho().span_chirho(),
    }
}
