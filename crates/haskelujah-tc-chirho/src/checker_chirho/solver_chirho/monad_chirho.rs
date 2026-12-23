// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The solver's monad: a `Copy` handle like the checker's, over the inert set, the work list
//! and the evidence being made. How a nested run starts and what of it stays is here.
//! `compiler/GHC/Tc/Solver/Monad.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;

use super::dictionary_chirho::DO_NOT_EXPAND_CHIRHO;
use super::inert_chirho::KickOutSpecChirho;
use super::inert_chirho::WorkListChirho;
use super::inert_chirho::{InertCansChirho, InertSetChirho};
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtFlavourChirho, CtFlavourRoleChirho, DictCtChirho, EqCtChirho,
    EvBindsVarChirho, ExpansionFuelChirho, HasGivenEqsChirho, IdSetChirho, IrredCtChirho,
    QcInstChirho, ReductionChirho, eq_can_rewrite_fr_chirho,
};
use crate::checker_chirho::environment_chirho::types_are_apart_chirho;
use crate::checker_chirho::instance_chirho::InstanceWhatChirho;
use crate::checker_chirho::monad_chirho::{FailedChirho, TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, EqRelChirho, TyConChirho, TyConKeyChirho, is_ip_pred_maybe_chirho,
    might_mention_ip_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    TcLevelChirho, TyVarChirho, TyVarSetChirho, TypeChirho, eq_type_chirho,
};
use crate::checker_chirho::zonk_chirho::write_meta_ty_var_chirho;

/// `TcSMode`.
#[derive(Clone, Copy, Default, Debug)]
pub struct TcSModeChirho {
    /// Cycle breakers are left in place: the run goes on later (`tcsmResumable`).
    pub resumable_chirho: bool,
    /// Give up at the first insoluble constraint (`tcsmEarlyAbort`).
    pub early_abort_chirho: bool,
    /// Do not use an instance that others may overlap (`tcsmSkipOverlappable`).
    pub skip_overlappable_chirho: bool,
    /// Solve a quantified constraint on the spot or not at all (`tcsmFullySolveQCIs`).
    pub fully_solve_qcis_chirho: bool,
}

/// `TcSEnv`.
#[derive(Clone)]
pub struct TcSEnvChirho<'a> {
    ev_binds_chirho: EvBindsVarChirho,
    /// How many variables have been unified.
    unified_chirho: &'a Cell<usize>,
    /// The outermost level at which a variable was unified from inside.
    unif_level_chirho: &'a Cell<Option<TcLevelChirho>>,
    inerts_chirho: &'a RefCell<InertSetChirho>,
    work_list_chirho: &'a RefCell<WorkListChirho>,
    mode_chirho: TcSModeChirho,
}

/// The handle of the `TcS` monad.
#[derive(Clone, Copy)]
pub struct TcSChirho<'a> {
    pub tc_chirho: TcMChirho<'a>,
    env_chirho: &'a TcSEnvChirho<'a>,
}

/// Why a constraint is not worked on any further: what `StopOrContinue` has beside
/// `ContinueWith`.
#[derive(Debug)]
pub enum StopChirho {
    /// `StartAgain`: work on this instead, from the start.
    StartAgainChirho(Box<CtChirho>),
    /// `Stop`: it is solved, or among the inert ones.
    SolvedChirho,
    FailedChirho,
}

impl From<FailedChirho> for StopChirho {
    fn from(_: FailedChirho) -> Self {
        Self::FailedChirho
    }
}

impl StopChirho {
    /// `startAgainWith`.
    pub fn again_chirho<T>(ct_chirho: CtChirho) -> StageChirho<T> {
        Err(Self::StartAgainChirho(Box::new(ct_chirho)))
    }
}

/// `SolverStage`.
pub type StageChirho<T> = Result<T, StopChirho>;

impl TcMChirho<'_> {
    /// `runTcSWithEvBinds'`.
    pub fn run_tcs_mode_chirho<T>(
        self,
        mode_chirho: TcSModeChirho,
        ev_binds_chirho: &EvBindsVarChirho,
        inerts_chirho: &RefCell<InertSetChirho>,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        let env_chirho = TcSEnvChirho {
            ev_binds_chirho: ev_binds_chirho.clone(),
            unified_chirho: &Cell::new(0),
            unif_level_chirho: &Cell::new(None),
            inerts_chirho,
            work_list_chirho: &RefCell::default(),
            mode_chirho,
        };
        let result_chirho = action_chirho(TcSChirho {
            tc_chirho: self,
            env_chirho: &env_chirho,
        });
        if !mode_chirho.resumable_chirho {
            restore_ty_var_cycles_chirho(&inerts_chirho.borrow());
        }
        result_chirho
    }

    /// `runTcSWithEvBinds`.
    pub fn run_tcs_with_chirho<T>(
        self,
        ev_binds_chirho: &EvBindsVarChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        let inerts_chirho = RefCell::new(InertSetChirho::new_chirho(self.level_chirho()));
        self.run_tcs_mode_chirho(
            TcSModeChirho::default(),
            ev_binds_chirho,
            &inerts_chirho,
            action_chirho,
        )
    }

    /// `runTcS`: with new evidence bindings.
    pub fn run_tcs_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> (T, EvBindsVarChirho) {
        let ev_binds_chirho = EvBindsVarChirho::new_chirho();
        let result_chirho = self.run_tcs_with_chirho(&ev_binds_chirho, action_chirho);
        (result_chirho, ev_binds_chirho)
    }

    /// `runTcSEarlyAbort`.
    pub fn run_tcs_early_abort_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        let mode_chirho = TcSModeChirho {
            early_abort_chirho: true,
            ..TcSModeChirho::default()
        };
        let inerts_chirho = RefCell::new(InertSetChirho::new_chirho(self.level_chirho()));
        self.run_tcs_mode_chirho(
            mode_chirho,
            &EvBindsVarChirho::new_chirho(),
            &inerts_chirho,
            action_chirho,
        )
    }

    /// `runTcSEqualities`: where there is no place for evidence, as in a type.
    pub fn run_tcs_equalities_chirho<T>(self, action_chirho: impl FnOnce(TcSChirho<'_>) -> T) -> T {
        self.run_tcs_with_chirho(&EvBindsVarChirho::new_co_chirho(), action_chirho)
    }

    /// `runTcSInerts`: goes on from an inert set, and gives the one after it.
    pub fn run_tcs_inerts_chirho<T>(
        self,
        inerts_chirho: InertSetChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> (T, InertSetChirho) {
        let mode_chirho = TcSModeChirho {
            resumable_chirho: true,
            ..TcSModeChirho::default()
        };
        let inerts_chirho = RefCell::new(inerts_chirho);
        let result_chirho = self.run_tcs_mode_chirho(
            mode_chirho,
            &EvBindsVarChirho::new_chirho(),
            &inerts_chirho,
            action_chirho,
        );
        (result_chirho, inerts_chirho.into_inner())
    }
}

/// `restoreTyVarCycles`: puts the type family applications back that cycle breakers of the
/// innermost implication stand for.
fn restore_ty_var_cycles_chirho(inerts_chirho: &InertSetChirho) {
    if let Some(pairs_chirho) = inerts_chirho.inert_cycle_breakers_chirho.last() {
        for (var_chirho, ty_chirho) in pairs_chirho.iter() {
            write_meta_ty_var_chirho(*var_chirho, *ty_chirho);
        }
    }
}

impl<'a> TcSChirho<'a> {
    fn with_env_chirho<T>(
        self,
        env_chirho: TcSEnvChirho<'_>,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        action_chirho(TcSChirho {
            tc_chirho: self.tc_chirho,
            env_chirho: &env_chirho,
        })
    }

    /// `setEvBindsTcS`.
    pub fn set_ev_binds_chirho<T>(
        self,
        ev_binds_chirho: &EvBindsVarChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        self.with_env_chirho(
            TcSEnvChirho {
                ev_binds_chirho: ev_binds_chirho.clone(),
                ..self.env_chirho.clone()
            },
            action_chirho,
        )
    }

    /// `setTcSMode`.
    pub fn set_mode_chirho<T>(
        self,
        mode_chirho: TcSModeChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        self.with_env_chirho(
            TcSEnvChirho {
                mode_chirho,
                ..self.env_chirho.clone()
            },
            action_chirho,
        )
    }

    /// `setTcLevelTcS`.
    pub fn set_level_chirho<T>(
        self,
        level_chirho: TcLevelChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        self.tc_chirho.set_level_chirho(level_chirho, |tc_chirho| {
            action_chirho(TcSChirho {
                tc_chirho,
                env_chirho: self.env_chirho,
            })
        })
    }

    /// `setSrcSpan`.
    pub fn set_src_span_chirho<T>(
        self,
        span_chirho: SpanChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        self.tc_chirho
            .set_src_span_chirho(span_chirho, |tc_chirho| {
                action_chirho(TcSChirho {
                    tc_chirho,
                    env_chirho: self.env_chirho,
                })
            })
    }

    /// `pushLevelNoWorkList`.
    pub fn push_level_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> (TcLevelChirho, T) {
        let level_chirho = self.level_chirho().push_chirho();
        (
            level_chirho,
            self.set_level_chirho(level_chirho, action_chirho),
        )
    }

    /// `nestImplicTcS`: starts from the givens around an implication, and none of what is
    /// inert at the end stays.
    pub fn nest_implic_chirho<T>(
        self,
        ev_binds_chirho: &EvBindsVarChirho,
        level_chirho: TcLevelChirho,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> T {
        let inerts_chirho = {
            let outer_chirho = self.env_chirho.inerts_chirho.borrow();
            let mut nested_chirho = outer_chirho.clone();
            nested_chirho.inert_cans_chirho = outer_chirho.inert_givens_chirho.clone();
            nested_chirho.inert_cans_chirho.inert_given_eqs_chirho = false;
            nested_chirho
                .inert_cycle_breakers_chirho
                .push(Rc::default());
            RefCell::new(nested_chirho)
        };
        let env_chirho = TcSEnvChirho {
            ev_binds_chirho: ev_binds_chirho.clone(),
            inerts_chirho: &inerts_chirho,
            work_list_chirho: &RefCell::default(),
            ..self.env_chirho.clone()
        };
        let result_chirho = self.with_env_chirho(env_chirho, |tcs_chirho| {
            tcs_chirho.set_level_chirho(level_chirho, action_chirho)
        });
        restore_ty_var_cycles_chirho(&inerts_chirho.borrow());
        result_chirho
    }

    /// `nestTcS`: of what is inert at the end only the solved dictionaries stay.
    pub fn nest_chirho<T>(self, action_chirho: impl FnOnce(TcSChirho<'_>) -> T) -> T {
        let inerts_chirho = RefCell::new(self.env_chirho.inerts_chirho.borrow().clone());
        let env_chirho = TcSEnvChirho {
            inerts_chirho: &inerts_chirho,
            work_list_chirho: &RefCell::default(),
            ..self.env_chirho.clone()
        };
        let result_chirho = self.with_env_chirho(env_chirho, action_chirho);
        self.env_chirho
            .inerts_chirho
            .borrow_mut()
            .absorb_chirho(inerts_chirho.into_inner());
        result_chirho
    }

    /// `tryShortCutTcS`: tries to solve something from instances alone. Unless the action
    /// says that it did, nothing of it stays.
    pub fn try_short_cut_chirho(
        self,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> TcResultChirho<bool>,
    ) -> TcResultChirho<bool> {
        let inerts_chirho = {
            let mut nested_chirho = self.env_chirho.inerts_chirho.borrow().clone();
            nested_chirho.inert_cans_chirho = InertCansChirho::new_chirho(
                nested_chirho.inert_cans_chirho.inert_given_eq_lvl_chirho,
            );
            RefCell::new(nested_chirho)
        };
        let ev_binds_chirho = self.env_chirho.ev_binds_chirho.fresh_chirho();
        let env_chirho = TcSEnvChirho {
            ev_binds_chirho: ev_binds_chirho.clone(),
            inerts_chirho: &inerts_chirho,
            work_list_chirho: &RefCell::default(),
            mode_chirho: TcSModeChirho {
                skip_overlappable_chirho: true,
                ..self.env_chirho.mode_chirho
            },
            ..self.env_chirho.clone()
        };
        let solved_chirho = self.with_env_chirho(env_chirho, action_chirho)?;
        if solved_chirho {
            self.env_chirho
                .ev_binds_chirho
                .absorb_chirho(&ev_binds_chirho);
            self.env_chirho
                .inerts_chirho
                .borrow_mut()
                .absorb_chirho(inerts_chirho.into_inner());
        }
        Ok(solved_chirho)
    }

    /// `getTcSMode`.
    pub fn mode_chirho(self) -> TcSModeChirho {
        self.env_chirho.mode_chirho
    }

    /// `tryEarlyAbortTcS`.
    pub fn try_early_abort_chirho(self) -> TcResultChirho<()> {
        if self.env_chirho.mode_chirho.early_abort_chirho {
            Err(FailedChirho)
        } else {
            Ok(())
        }
    }

    /// `getTcLevel`.
    pub fn level_chirho(self) -> TcLevelChirho {
        self.tc_chirho.level_chirho()
    }

    /// `getTcEvBindsVar`.
    pub fn ev_binds_chirho(self) -> &'a EvBindsVarChirho {
        &self.env_chirho.ev_binds_chirho
    }

    /// Looks at the inert set. What it gives must not work on the set again.
    pub fn with_inerts_chirho<T>(self, look_chirho: impl FnOnce(&InertSetChirho) -> T) -> T {
        look_chirho(&self.env_chirho.inerts_chirho.borrow())
    }

    /// `updInertSet`.
    pub fn change_inerts_chirho<T>(
        self,
        change_chirho: impl FnOnce(&mut InertSetChirho) -> T,
    ) -> T {
        change_chirho(&mut self.env_chirho.inerts_chirho.borrow_mut())
    }

    /// `updInertCans` and `updRetInertCans`.
    pub fn change_cans_chirho<T>(self, change_chirho: impl FnOnce(&mut InertCansChirho) -> T) -> T {
        self.change_inerts_chirho(|inerts_chirho| {
            change_chirho(&mut inerts_chirho.inert_cans_chirho)
        })
    }

    /// `updWorkListTcS`.
    pub fn change_work_list_chirho<T>(
        self,
        change_chirho: impl FnOnce(&mut WorkListChirho) -> T,
    ) -> T {
        change_chirho(&mut self.env_chirho.work_list_chirho.borrow_mut())
    }

    /// `emitWork`.
    pub fn emit_work_chirho(self, cts_chirho: Vec<CtChirho>) {
        self.change_work_list_chirho(|list_chirho| list_chirho.push_cts_chirho(cts_chirho));
    }

    /// `emitWorkNC`.
    pub fn emit_work_nc_chirho(self, evidence_chirho: impl IntoIterator<Item = CtEvidenceChirho>) {
        self.emit_work_chirho(
            evidence_chirho
                .into_iter()
                .map(CtChirho::CNonCanonicalChirho)
                .collect(),
        );
    }

    /// `unifyTyVar`.
    pub fn unify_ty_var_chirho(self, var_chirho: TyVarChirho, ty_chirho: TypeChirho) {
        write_meta_ty_var_chirho(var_chirho, ty_chirho);
        self.count_unified_chirho(1);
    }

    /// Adds to the count that `reportUnifications` reads.
    pub fn count_unified_chirho(self, count_chirho: usize) {
        self.env_chirho
            .unified_chirho
            .set(self.env_chirho.unified_chirho.get() + count_chirho);
    }

    /// `reportUnifications`: how many variables the action unified.
    pub fn report_unifications_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcSChirho<'_>) -> T,
    ) -> (usize, T) {
        let unified_chirho = Cell::new(0);
        let env_chirho = TcSEnvChirho {
            unified_chirho: &unified_chirho,
            ..self.env_chirho.clone()
        };
        let result_chirho = self.with_env_chirho(env_chirho, action_chirho);
        self.count_unified_chirho(unified_chirho.get());
        (unified_chirho.get(), result_chirho)
    }

    /// `resetUnificationFlag`: whether a variable of this level was unified from inside
    /// since it was asked last.
    pub fn reset_unification_flag_chirho(self) -> bool {
        match self.env_chirho.unif_level_chirho.get() {
            Some(level_chirho)
                if !self
                    .level_chirho()
                    .strictly_deeper_than_chirho(level_chirho) =>
            {
                self.env_chirho.unif_level_chirho.set(None);
                true
            }
            _ => false,
        }
    }

    /// `setUnificationFlag`.
    fn set_unification_flag_chirho(self, level_chirho: TcLevelChirho) {
        let known_chirho = self.env_chirho.unif_level_chirho.get();
        if !known_chirho
            .is_some_and(|known_chirho| level_chirho.deeper_than_or_same_chirho(known_chirho))
        {
            self.env_chirho.unif_level_chirho.set(Some(level_chirho));
        }
    }

    /// `kickOutRewritable`.
    pub fn kick_out_rewritable_chirho(
        self,
        spec_chirho: KickOutSpecChirho<'_>,
        new_fr_chirho: CtFlavourRoleChirho,
    ) {
        let kicked_chirho = self.change_cans_chirho(|cans_chirho| {
            cans_chirho.kick_out_rewritable_chirho(spec_chirho, new_fr_chirho)
        });
        if kicked_chirho.is_empty() {
            return;
        }
        if eq_can_rewrite_fr_chirho(
            new_fr_chirho,
            (CtFlavourChirho::GivenChirho, EqRelChirho::NomEqChirho),
        ) {
            let mut givens_chirho = IdSetChirho::default();
            givens_chirho.extend(kicked_chirho.iter().filter_map(|ct_chirho| {
                match ct_chirho.evidence_chirho() {
                    CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                        Some(given_chirho.ctev_evar_chirho)
                    }
                    CtEvidenceChirho::CtWantedChirho(_) => None,
                }
            }));
            self.drop_from_fam_app_cache_chirho(&givens_chirho);
        }
        self.emit_work_chirho(kicked_chirho);
    }

    /// `kickOutAfterUnification`.
    pub fn kick_out_after_unification_chirho(self, vars_chirho: &[TyVarChirho]) {
        let Some(level_chirho) = vars_chirho
            .iter()
            .map(|var_chirho| var_chirho.level_chirho())
            .reduce(TcLevelChirho::min_chirho)
        else {
            return;
        };
        let set_chirho = TyVarSetChirho::from(vars_chirho);
        self.kick_out_rewritable_chirho(
            KickOutSpecChirho::KoAfterUnifyChirho(&set_chirho),
            (CtFlavourChirho::GivenChirho, EqRelChirho::NomEqChirho),
        );
        if self
            .level_chirho()
            .strictly_deeper_than_chirho(level_chirho)
        {
            self.set_unification_flag_chirho(level_chirho);
        }
    }

    /// `updInertDicts`. A new binding of an implicit parameter hides the outer ones and what
    /// was solved with them.
    pub fn add_inert_dict_chirho(self, dict_chirho: DictCtChirho) {
        let bound_chirho = dict_chirho
            .di_ev_chirho
            .is_given_chirho()
            .then(|| is_ip_pred_maybe_chirho(dict_chirho.di_cls_chirho, dict_chirho.di_tys_chirho))
            .flatten();
        self.change_inerts_chirho(|inerts_chirho| {
            if let Some((name_chirho, _)) = bound_chirho {
                let unrelated_chirho = |other_chirho: &DictCtChirho| {
                    !might_mention_ip_chirho(
                        &|other_name_chirho| {
                            !types_are_apart_chirho(name_chirho, other_name_chirho)
                        },
                        &|_| true,
                        other_chirho.di_cls_chirho,
                        other_chirho.di_tys_chirho,
                    )
                };
                inerts_chirho
                    .inert_cans_chirho
                    .inert_dicts_chirho
                    .retain_chirho(unrelated_chirho);
                inerts_chirho
                    .inert_solved_dicts_chirho
                    .retain_chirho(unrelated_chirho);
            }
            inerts_chirho.inert_cans_chirho.add_dict_chirho(dict_chirho);
        });
    }

    /// `updInertIrreds`.
    pub fn add_inert_irred_chirho(self, irred_chirho: IrredCtChirho) {
        let level_chirho = self.level_chirho();
        self.change_cans_chirho(|cans_chirho| {
            cans_chirho.add_irred_chirho(level_chirho, irred_chirho)
        });
    }

    /// `addInertQCI`.
    pub fn add_inert_qci_chirho(self, instance_chirho: QcInstChirho) {
        let level_chirho = self.level_chirho();
        self.change_cans_chirho(|cans_chirho| {
            let pred_chirho = instance_chirho.qci_ev_chirho.pred_chirho();
            let known_chirho = cans_chirho.inert_qcis_chirho.iter().any(|own_chirho| {
                eq_type_chirho(own_chirho.qci_ev_chirho.pred_chirho(), pred_chirho)
            });
            if !known_chirho {
                cans_chirho.add_qci_chirho(level_chirho, instance_chirho);
            }
        });
    }

    /// `updSolvedDicts`: remembers a dictionary that is solved with an instance, unless it
    /// depends on the place where it is solved.
    pub fn add_solved_dict_chirho(
        self,
        what_chirho: InstanceWhatChirho,
        dict_chirho: &DictCtChirho,
    ) {
        if !dict_chirho.di_ev_chirho.is_wanted_chirho() || !what_chirho.returns_dict_con_chirho() {
            return;
        }
        let of_place_chirho = [
            TyConKeyChirho::CallStackKeyChirho,
            TyConKeyChirho::ExceptionContextKeyChirho,
        ]
        .map(ty_con_ty_chirho);
        let depends_chirho = might_mention_ip_chirho(
            &|_| true,
            &|ty_chirho| {
                of_place_chirho
                    .iter()
                    .any(|other_chirho| !types_are_apart_chirho(ty_chirho, *other_chirho))
            },
            dict_chirho.di_cls_chirho,
            dict_chirho.di_tys_chirho,
        );
        if !depends_chirho {
            self.change_inerts_chirho(|inerts_chirho| {
                inerts_chirho.inert_solved_dicts_chirho.insert_dict_chirho(
                    dict_chirho.di_cls_chirho,
                    dict_chirho.di_tys_chirho,
                    dict_chirho.clone(),
                );
            });
        }
    }

    /// `insertSafeOverlapFailureTcS`.
    pub fn add_safe_overlap_failure_chirho(
        self,
        what_chirho: InstanceWhatChirho,
        dict_chirho: &DictCtChirho,
    ) {
        if !what_chirho.safe_overlap_chirho() {
            self.change_inerts_chirho(|inerts_chirho| {
                inerts_chirho.inert_safehask_chirho.insert_dict_chirho(
                    dict_chirho.di_cls_chirho,
                    dict_chirho.di_tys_chirho,
                    dict_chirho.clone(),
                );
            });
        }
    }

    /// `getSafeOverlapFailures`.
    pub fn safe_overlap_failures_chirho(self) -> Vec<DictCtChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_safehask_chirho
                .iter_chirho()
                .cloned()
                .collect()
        })
    }

    /// `getInertInsols`.
    pub fn inert_insols_chirho(self) -> Vec<CtChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            let cans_chirho = &inerts_chirho.inert_cans_chirho;
            cans_chirho
                .inert_dicts_chirho
                .of_con_chirho(ty_con_chirho(TyConKeyChirho::UnsatisfiableKeyChirho))
                .cloned()
                .map(CtChirho::CDictCanChirho)
                .chain(
                    cans_chirho
                        .inert_irreds_chirho
                        .iter()
                        .filter(|irred_chirho| irred_chirho.is_insoluble_chirho())
                        .cloned()
                        .map(CtChirho::CIrredCanChirho),
                )
                .collect()
        })
    }

    /// `getInertGivens`.
    pub fn inert_givens_chirho(self) -> Vec<CtChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            all_inerts_chirho(&inerts_chirho.inert_cans_chirho, CtChirho::is_given_chirho)
        })
    }

    /// `getUnsolvedInerts`.
    pub fn unsolved_inerts_chirho(self) -> Vec<CtChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            let cans_chirho = &inerts_chirho.inert_cans_chirho;
            let mut cts_chirho = all_inerts_chirho(cans_chirho, CtChirho::is_wanted_chirho);
            cts_chirho.extend(
                cans_chirho
                    .inert_qcis_chirho
                    .iter()
                    .filter(|instance_chirho| instance_chirho.qci_ev_chirho.is_wanted_chirho())
                    .cloned()
                    .map(CtChirho::CQuantCanChirho),
            );
            cts_chirho
        })
    }

    /// `getPendingGivenScs`: the givens of this level whose superclasses are still to be
    /// added. They are not pending any more afterwards.
    pub fn take_pending_given_scs_chirho(self) -> Vec<CtChirho> {
        let level_chirho = self.level_chirho();
        let is_pending_chirho = |evidence_chirho: &CtEvidenceChirho,
                                 fuel_chirho: ExpansionFuelChirho| {
            fuel_chirho > DO_NOT_EXPAND_CHIRHO
                && evidence_chirho
                    .loc_chirho()
                    .level_chirho()
                    .same_depth_as_chirho(level_chirho)
        };
        self.change_cans_chirho(|cans_chirho| {
            let mut pending_chirho = Vec::new();
            if cans_chirho.inert_qcis_chirho.iter().any(|instance_chirho| {
                is_pending_chirho(
                    &instance_chirho.qci_ev_chirho,
                    instance_chirho.qci_pend_sc_chirho,
                )
            }) {
                for instance_chirho in Rc::make_mut(&mut cans_chirho.inert_qcis_chirho) {
                    if is_pending_chirho(
                        &instance_chirho.qci_ev_chirho,
                        instance_chirho.qci_pend_sc_chirho,
                    ) {
                        pending_chirho
                            .insert(0, CtChirho::CQuantCanChirho(instance_chirho.clone()));
                        instance_chirho.qci_pend_sc_chirho = DO_NOT_EXPAND_CHIRHO;
                    }
                }
            }
            let dicts_chirho: Vec<DictCtChirho> = cans_chirho
                .inert_dicts_chirho
                .iter_chirho()
                .filter(|dict_chirho| {
                    is_pending_chirho(&dict_chirho.di_ev_chirho, dict_chirho.di_pend_sc_chirho)
                })
                .cloned()
                .collect();
            for dict_chirho in dicts_chirho {
                cans_chirho.add_dict_chirho(DictCtChirho {
                    di_pend_sc_chirho: DO_NOT_EXPAND_CHIRHO,
                    ..dict_chirho.clone()
                });
                pending_chirho.push(CtChirho::CDictCanChirho(dict_chirho));
            }
            pending_chirho
        })
    }

    /// `getHasGivenEqs`: what kind of given equalities an implication of this level has, and
    /// the given equalities that cannot hold.
    pub fn has_given_eqs_chirho(
        self,
        level_chirho: TcLevelChirho,
    ) -> (HasGivenEqsChirho, Vec<IrredCtChirho>) {
        self.with_inerts_chirho(|inerts_chirho| {
            let cans_chirho = &inerts_chirho.inert_cans_chirho;
            let insols_chirho = cans_chirho
                .inert_irreds_chirho
                .iter()
                .filter(|irred_chirho| {
                    irred_chirho.ir_reason_chirho.is_insoluble_chirho()
                        && irred_chirho.ir_ev_chirho.is_given_chirho()
                })
                .cloned()
                .collect();
            let has_chirho = if cans_chirho
                .inert_given_eq_lvl_chirho
                .same_depth_as_chirho(level_chirho)
            {
                HasGivenEqsChirho::MaybeGivenEqsChirho
            } else if cans_chirho.inert_given_eqs_chirho {
                HasGivenEqsChirho::LocalGivenEqsChirho
            } else {
                HasGivenEqsChirho::NoGivenEqsChirho
            };
            (has_chirho, insols_chirho)
        })
    }

    /// `lookupFamAppInert`.
    pub fn lookup_fam_app_inert_chirho(
        self,
        may_use_chirho: impl Fn(CtFlavourRoleChirho) -> bool,
        family_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> Option<EqCtChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_cans_chirho
                .find_eq_chirho(CanEqLhsChirho::TyFamLhsChirho(family_chirho, args_chirho))
                .iter()
                .find(|eq_chirho| may_use_chirho(eq_chirho.flavour_role_chirho()))
                .cloned()
        })
    }

    /// `lookupFamAppCache`.
    pub fn lookup_fam_app_cache_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<ReductionChirho> {
        self.with_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_famapp_cache_chirho
                .get_chirho(family_chirho, args_chirho)
                .cloned()
        })
    }

    /// `extendFamAppCache`.
    pub fn extend_fam_app_cache_chirho(
        self,
        family_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
        result_chirho: ReductionChirho,
    ) {
        self.change_inerts_chirho(|inerts_chirho| {
            inerts_chirho.inert_famapp_cache_chirho.insert_chirho(
                family_chirho,
                args_chirho,
                result_chirho,
            )
        });
    }

    /// `dropFromFamAppCache`: the reductions that rest on one of these givens.
    fn drop_from_fam_app_cache_chirho(self, givens_chirho: &IdSetChirho) {
        if givens_chirho.is_empty_chirho() {
            return;
        }
        self.change_inerts_chirho(|inerts_chirho| {
            inerts_chirho
                .inert_famapp_cache_chirho
                .retain_chirho(|reduction_chirho| {
                    !reduction_chirho
                        .rd_co_chirho
                        .co_vars_chirho()
                        .iter()
                        .any(|var_chirho| givens_chirho.contains_chirho(*var_chirho))
                });
        });
    }
}

/// The equalities, then those that are not understood, then the dictionaries.
fn all_inerts_chirho(
    cans_chirho: &InertCansChirho,
    wanted_chirho: impl Fn(&CtChirho) -> bool,
) -> Vec<CtChirho> {
    cans_chirho
        .ty_eqs_chirho()
        .chain(cans_chirho.fun_eqs_chirho())
        .cloned()
        .map(CtChirho::CEqCanChirho)
        .chain(
            cans_chirho
                .inert_irreds_chirho
                .iter()
                .cloned()
                .map(CtChirho::CIrredCanChirho),
        )
        .chain(
            cans_chirho
                .inert_dicts_chirho
                .iter_chirho()
                .cloned()
                .map(CtChirho::CDictCanChirho),
        )
        .filter(wanted_chirho)
        .collect()
}
