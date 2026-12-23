// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The checker's monad: GHC's is a reader over mutable references, and so is this. A
//! [`TcMChirho`] is a `Copy` handle that every function takes first; a scope is a new local
//! environment on the stack and a new handle to it. A failure is an `Err` after its message
//! is recorded. `compiler/GHC/Tc/Utils/Monad.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod environment_chirho;
mod message_chirho;

use std::cell::RefCell;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho};

pub use environment_chirho::*;
pub use message_chirho::*;

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtLocChirho, CtLocEnvChirho, CtOriginChirho, DelayedErrorChirho, ErrCtxtMsgChirho,
    ImplicationChirho, TypeOrKindChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::types_chirho::TcLevelChirho;

/// `failM`: the message is recorded, and there is no result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FailedChirho;

/// What a `TcM` action gives.
pub type TcResultChirho<T> = Result<T, FailedChirho>;

/// The handle of the `TcM` monad.
#[derive(Clone, Copy)]
pub struct TcMChirho<'a> {
    pub top_chirho: &'a TcTopEnvChirho,
    pub gbl_chirho: &'a TcGblEnvChirho,
    pub lcl_chirho: &'a TcLclEnvChirho<'a>,
}

impl<'a> TcMChirho<'a> {
    pub fn new_chirho(
        top_chirho: &'a TcTopEnvChirho,
        gbl_chirho: &'a TcGblEnvChirho,
        lcl_chirho: &'a TcLclEnvChirho<'a>,
    ) -> Self {
        Self {
            top_chirho,
            gbl_chirho,
            lcl_chirho,
        }
    }

    /// `xoptM`.
    pub fn xopt_chirho(self, extension_chirho: ExtensionChirho) -> bool {
        self.top_chirho.xopt_chirho(extension_chirho)
    }

    /// `newSysName`.
    pub fn new_sys_name_chirho(self, occ_chirho: OccNameChirho) -> NameChirho {
        NameChirho::system_chirho(occ_chirho, self.lcl_chirho.tcl_loc_chirho)
    }

    /// `newName`.
    pub fn new_name_chirho(self, occ_chirho: OccNameChirho) -> NameChirho {
        NameChirho::internal_chirho(occ_chirho, self.lcl_chirho.tcl_loc_chirho)
    }

    // Scopes.

    /// `updLclEnv`: runs the action in a changed local environment.
    pub fn with_lcl_chirho<T>(
        self,
        change_chirho: impl FnOnce(&mut TcLclEnvChirho<'_>),
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        let mut lcl_chirho = self.lcl_chirho.clone();
        change_chirho(&mut lcl_chirho);
        action_chirho(TcMChirho {
            lcl_chirho: &lcl_chirho,
            ..self
        })
    }

    /// `updGblEnv`: runs the action in a changed global environment.
    pub fn with_gbl_chirho<T>(
        self,
        change_chirho: impl FnOnce(&mut TcGblEnvChirho),
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        let mut gbl_chirho = self.gbl_chirho.clone();
        change_chirho(&mut gbl_chirho);
        action_chirho(TcMChirho {
            gbl_chirho: &gbl_chirho,
            ..self
        })
    }

    /// `setXOptM` and `unsetXOptM`.
    pub fn with_xopt_chirho<T>(
        self,
        extension_chirho: ExtensionChirho,
        is_on_chirho: bool,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        let mut top_chirho = self.top_chirho.clone();
        if is_on_chirho {
            top_chirho.extensions_chirho.insert_chirho(extension_chirho);
        } else {
            top_chirho.extensions_chirho.remove_chirho(extension_chirho);
        }
        action_chirho(TcMChirho {
            top_chirho: &top_chirho,
            ..self
        })
    }

    /// `setSrcSpan`. The dummy span marks generated code and leaves the place as it is.
    pub fn set_src_span_chirho<T>(
        self,
        span_chirho: SpanChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| {
                if span_chirho.is_valid_chirho() {
                    lcl_chirho.tcl_loc_chirho = span_chirho;
                    lcl_chirho.tcl_in_gen_code_chirho = false;
                } else {
                    lcl_chirho.tcl_in_gen_code_chirho = true;
                }
            },
            action_chirho,
        )
    }

    /// `addErrCtxt`.
    pub fn add_err_ctxt_chirho<T>(
        self,
        message_chirho: ErrCtxtMsgChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.add_ctxt_chirho(false, message_chirho, action_chirho)
    }

    /// `addLandmarkErrCtxt`.
    pub fn add_landmark_err_ctxt_chirho<T>(
        self,
        message_chirho: ErrCtxtMsgChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.add_ctxt_chirho(true, message_chirho, action_chirho)
    }

    fn add_ctxt_chirho<T>(
        self,
        landmark_chirho: bool,
        message_chirho: ErrCtxtMsgChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        if self.lcl_chirho.tcl_in_gen_code_chirho {
            return action_chirho(self);
        }
        self.with_lcl_chirho(
            |lcl_chirho| {
                lcl_chirho.tcl_ctxt_chirho = lcl_chirho
                    .tcl_ctxt_chirho
                    .with_chirho(landmark_chirho, message_chirho)
            },
            action_chirho,
        )
    }

    /// `setCtLocM`.
    pub fn set_ct_loc_chirho<T>(
        self,
        loc_chirho: &CtLocChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| {
                lcl_chirho.tcl_loc_chirho = loc_chirho.ctl_env_chirho.ctl_loc_chirho;
                lcl_chirho.tcl_ctxt_chirho = loc_chirho.ctl_env_chirho.ctl_ctxt_chirho.clone();
            },
            action_chirho,
        )
    }

    /// `getTcLevel`.
    pub fn level_chirho(self) -> TcLevelChirho {
        self.lcl_chirho.tcl_tclvl_chirho
    }

    /// `setTcLevel`.
    pub fn set_level_chirho<T>(
        self,
        level_chirho: TcLevelChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| lcl_chirho.tcl_tclvl_chirho = level_chirho,
            action_chirho,
        )
    }

    /// `pushTcLevelM`.
    pub fn push_level_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(TcLevelChirho, T)> {
        let level_chirho = self.level_chirho().push_chirho();
        Ok((
            level_chirho,
            self.set_level_chirho(level_chirho, action_chirho)?,
        ))
    }

    /// `mkCtLocEnv`.
    pub fn ct_loc_env_chirho(self) -> CtLocEnvChirho {
        CtLocEnvChirho {
            ctl_ctxt_chirho: self.lcl_chirho.tcl_ctxt_chirho.clone(),
            ctl_loc_chirho: self.lcl_chirho.tcl_loc_chirho,
            ctl_tclvl_chirho: self.lcl_chirho.tcl_tclvl_chirho,
            ctl_in_gen_code_chirho: self.lcl_chirho.tcl_in_gen_code_chirho,
        }
    }

    /// `getCtLocM`.
    pub fn ct_loc_chirho(
        self,
        origin_chirho: CtOriginChirho,
        ctl_t_or_k_chirho: Option<TypeOrKindChirho>,
    ) -> CtLocChirho {
        CtLocChirho {
            ctl_origin_chirho: origin_chirho.into(),
            ctl_env_chirho: self.ct_loc_env_chirho(),
            ctl_t_or_k_chirho,
            ctl_depth_chirho: 0,
        }
    }

    // Messages.

    /// `reportDiagnostic`.
    pub fn report_chirho(self, message_chirho: TcMessageChirho) {
        self.lcl_chirho
            .tcl_errs_chirho
            .borrow_mut()
            .push_chirho(message_chirho);
    }

    /// `addErrTc`.
    pub fn add_err_chirho(self, diagnostic_chirho: TcRnMessageChirho) {
        self.report_chirho(TcMessageChirho {
            span_chirho: self.lcl_chirho.tcl_loc_chirho,
            ctxt_chirho: self.lcl_chirho.tcl_ctxt_chirho.clone(),
            is_error_chirho: true,
            diagnostic_chirho,
        });
    }

    /// `addDiagnosticTc`, of a warning.
    pub fn add_warning_chirho(self, diagnostic_chirho: TcRnMessageChirho) {
        self.report_chirho(TcMessageChirho {
            span_chirho: self.lcl_chirho.tcl_loc_chirho,
            ctxt_chirho: self.lcl_chirho.tcl_ctxt_chirho.clone(),
            is_error_chirho: false,
            diagnostic_chirho,
        });
    }

    /// `failWithTc`.
    pub fn fail_with_chirho<T>(self, diagnostic_chirho: TcRnMessageChirho) -> TcResultChirho<T> {
        self.add_err_chirho(diagnostic_chirho);
        Err(FailedChirho)
    }

    /// `checkTc`.
    pub fn check_chirho(
        self,
        holds_chirho: bool,
        diagnostic_chirho: impl FnOnce() -> TcRnMessageChirho,
    ) -> TcResultChirho<()> {
        if holds_chirho {
            Ok(())
        } else {
            self.fail_with_chirho(diagnostic_chirho())
        }
    }

    /// `ifErrsM`, as a question.
    pub fn has_errors_chirho(self) -> bool {
        self.lcl_chirho.tcl_errs_chirho.borrow().has_errors_chirho()
    }

    /// `failIfErrsM`.
    pub fn fail_if_errors_chirho(self) -> TcResultChirho<()> {
        if self.has_errors_chirho() {
            Err(FailedChirho)
        } else {
            Ok(())
        }
    }

    /// `capture_messages`.
    pub fn capture_messages_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> (T, MessagesChirho) {
        let errs_chirho = RefCell::default();
        let result_chirho = action_chirho(TcMChirho {
            lcl_chirho: &TcLclEnvChirho {
                tcl_errs_chirho: &errs_chirho,
                ..self.lcl_chirho.clone()
            },
            ..self
        });
        (result_chirho, errs_chirho.into_inner())
    }

    /// `addMessages`.
    pub fn add_messages_chirho(self, messages_chirho: MessagesChirho) {
        self.lcl_chirho
            .tcl_errs_chirho
            .borrow_mut()
            .append_chirho(messages_chirho);
    }

    // Constraints.

    /// `emitConstraints`.
    pub fn emit_constraints_chirho(self, wanted_chirho: WantedConstraintsChirho) {
        self.lcl_chirho
            .tcl_lie_chirho
            .borrow_mut()
            .append_chirho(wanted_chirho);
    }

    /// `emitSimple`.
    pub fn emit_simple_chirho(self, ct_chirho: CtChirho) {
        self.lcl_chirho
            .tcl_lie_chirho
            .borrow_mut()
            .wc_simple_chirho
            .push(ct_chirho);
    }

    /// `emitSimples`.
    pub fn emit_simples_chirho(self, cts_chirho: Vec<CtChirho>) {
        if !cts_chirho.is_empty() {
            self.lcl_chirho
                .tcl_lie_chirho
                .borrow_mut()
                .wc_simple_chirho
                .extend(cts_chirho);
        }
    }

    /// `emitImplication`.
    pub fn emit_implication_chirho(self, implication_chirho: ImplicationChirho) {
        self.lcl_chirho
            .tcl_lie_chirho
            .borrow_mut()
            .wc_impl_chirho
            .push(implication_chirho);
    }

    /// `emitDelayedErrors`, `emitHole`, `emitNotConcreteError`.
    pub fn emit_delayed_error_chirho(self, error_chirho: DelayedErrorChirho) {
        self.lcl_chirho
            .tcl_lie_chirho
            .borrow_mut()
            .add_delayed_errors_chirho(vec![error_chirho]);
    }

    /// `capture_constraints`: whatever the action gives, with the constraints it made.
    pub fn capture_all_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> (T, WantedConstraintsChirho) {
        let lie_chirho = RefCell::default();
        let result_chirho = action_chirho(TcMChirho {
            lcl_chirho: &TcLclEnvChirho {
                tcl_lie_chirho: &lie_chirho,
                ..self.lcl_chirho.clone()
            },
            ..self
        });
        (result_chirho, lie_chirho.into_inner())
    }

    /// `tryCaptureConstraints`: after a failure only the constraints that still mean
    /// something.
    pub fn try_capture_constraints_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> (TcResultChirho<T>, WantedConstraintsChirho) {
        let (result_chirho, mut wanted_chirho) = self.capture_all_chirho(action_chirho);
        if result_chirho.is_err() {
            wanted_chirho.drop_misleading_chirho();
        }
        (result_chirho, wanted_chirho)
    }

    /// `captureConstraints`.
    pub fn capture_constraints_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, WantedConstraintsChirho)> {
        match self.try_capture_constraints_chirho(action_chirho) {
            (Ok(result_chirho), wanted_chirho) => Ok((result_chirho, wanted_chirho)),
            (Err(failed_chirho), wanted_chirho) => {
                self.emit_constraints_chirho(wanted_chirho);
                Err(failed_chirho)
            }
        }
    }

    /// `pushLevelAndCaptureConstraints`.
    pub fn push_level_and_capture_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(TcLevelChirho, WantedConstraintsChirho, T)> {
        let level_chirho = self.level_chirho().push_chirho();
        let (result_chirho, wanted_chirho) = self.set_level_chirho(level_chirho, |tcm_chirho| {
            tcm_chirho.capture_constraints_chirho(action_chirho)
        })?;
        Ok((level_chirho, wanted_chirho, result_chirho))
    }

    /// `discardConstraints`.
    pub fn discard_constraints_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        Ok(self.capture_constraints_chirho(action_chirho)?.0)
    }

    // Recovery.

    /// `attemptM`.
    pub fn attempt_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> Option<T> {
        let (result_chirho, wanted_chirho) = self.try_capture_constraints_chirho(action_chirho);
        self.emit_constraints_chirho(wanted_chirho);
        result_chirho.ok()
    }

    /// `recoverM`, with what to do after a failure last.
    pub fn recover_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
        recovery_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        match self.attempt_chirho(action_chirho) {
            Some(result_chirho) => Ok(result_chirho),
            None => recovery_chirho(self),
        }
    }

    /// `mapAndRecoverM`: leaves out those that fail.
    pub fn map_and_recover_chirho<T, U>(
        self,
        things_chirho: impl IntoIterator<Item = T>,
        mut action_chirho: impl FnMut(TcMChirho<'_>, T) -> TcResultChirho<U>,
    ) -> Vec<U> {
        things_chirho
            .into_iter()
            .filter_map(|thing_chirho| {
                self.attempt_chirho(|tcm_chirho| action_chirho(tcm_chirho, thing_chirho))
            })
            .collect()
    }

    /// `mapAndReportM`: tries all of them, and fails if one did.
    pub fn map_and_report_chirho<T, U>(
        self,
        things_chirho: impl IntoIterator<Item = T>,
        mut action_chirho: impl FnMut(TcMChirho<'_>, T) -> TcResultChirho<U>,
    ) -> TcResultChirho<Vec<U>> {
        let results_chirho: Vec<Option<U>> = things_chirho
            .into_iter()
            .map(|thing_chirho| {
                self.attempt_chirho(|tcm_chirho| action_chirho(tcm_chirho, thing_chirho))
            })
            .collect();
        results_chirho
            .into_iter()
            .collect::<Option<Vec<U>>>()
            .ok_or(FailedChirho)
    }

    /// `askNoErrs`: the result, and whether there was no error.
    pub fn ask_no_errs_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<(T, bool)> {
        let ((result_chirho, mut wanted_chirho), messages_chirho) =
            self.capture_messages_chirho(|tcm_chirho| tcm_chirho.capture_all_chirho(action_chirho));
        let clean_chirho =
            !messages_chirho.has_errors_chirho() && !wanted_chirho.is_insoluble_chirho();
        self.add_messages_chirho(messages_chirho);
        if result_chirho.is_err() {
            wanted_chirho.drop_misleading_chirho();
        }
        self.emit_constraints_chirho(wanted_chirho);
        Ok((result_chirho?, clean_chirho))
    }

    /// `checkNoErrs`: fails if there was an error, even one that the action survived.
    pub fn check_no_errs_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        match self.ask_no_errs_chirho(action_chirho)? {
            (result_chirho, true) => Ok(result_chirho),
            (_, false) => Err(FailedChirho),
        }
    }

    /// `tryTc`.
    pub fn try_tc_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> (Option<T>, MessagesChirho) {
        self.capture_messages_chirho(|tcm_chirho| tcm_chirho.attempt_chirho(action_chirho))
    }

    /// `tryTcDiscardingErrs`: the other action, as if nothing had been, after any error.
    pub fn try_discarding_errs_chirho<T>(
        self,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
        recovery_chirho: impl FnOnce(TcMChirho<'_>) -> TcResultChirho<T>,
    ) -> TcResultChirho<T> {
        let ((result_chirho, wanted_chirho), messages_chirho) =
            self.capture_messages_chirho(|tcm_chirho| tcm_chirho.capture_all_chirho(action_chirho));
        match result_chirho {
            Ok(result_chirho)
                if !messages_chirho.has_errors_chirho() && !wanted_chirho.is_insoluble_chirho() =>
            {
                self.add_messages_chirho(messages_chirho);
                self.emit_constraints_chirho(wanted_chirho);
                Ok(result_chirho)
            }
            _ => recovery_chirho(self),
        }
    }
}
