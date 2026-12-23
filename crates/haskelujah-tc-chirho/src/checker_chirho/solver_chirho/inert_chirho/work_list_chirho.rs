// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The constraints still to be worked on: `WorkList` of
//! `compiler/GHC/Tc/Solver/InertSet.hs`. Equalities come first, those with a nominal role
//! before the others, and those that unsolved equalities have rewritten last.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, EqCtChirho, RewriterSetChirho,
};
use crate::checker_chirho::things_chirho::{
    PredChirho, TyConKeyChirho, classify_pred_type_chirho, is_equality_class_chirho,
};
use crate::checker_chirho::types_chirho::ty_con_app_ty_con_maybe_chirho;
use crate::checker_chirho::zonk_chirho::zonk_ct_rewriter_set_chirho;

/// `WorkList`: four stacks, whose next element is the last.
#[derive(Clone, Default)]
pub struct WorkListChirho {
    /// Nominal equalities (`~#`, `~`, `~~`) without rewriters.
    wl_eqs_n_chirho: Vec<CtChirho>,
    /// The other equalities without rewriters.
    wl_eqs_x_chirho: Vec<CtChirho>,
    /// Equalities that unsolved equalities have rewritten.
    wl_rw_eqs_chirho: Vec<CtChirho>,
    wl_rest_chirho: Vec<CtChirho>,
}

/// `isNominalEqualityCt`.
fn is_nominal_equality_ct_chirho(ct_chirho: &CtChirho) -> bool {
    ty_con_app_ty_con_maybe_chirho(ct_chirho.pred_chirho())
        .and_then(|con_chirho| con_chirho.key_chirho())
        .is_some_and(|key_chirho| {
            matches!(
                key_chirho,
                TyConKeyChirho::EqPrimKeyChirho
                    | TyConKeyChirho::HeqKeyChirho
                    | TyConKeyChirho::EqKeyChirho
            )
        })
}

impl WorkListChirho {
    /// `isEmptyWorkList`.
    pub fn is_empty_chirho(&self) -> bool {
        self.wl_eqs_n_chirho.is_empty()
            && self.wl_eqs_x_chirho.is_empty()
            && self.wl_rw_eqs_chirho.is_empty()
            && self.wl_rest_chirho.is_empty()
    }

    /// `extendWorkListEq`.
    pub fn push_eq_chirho(&mut self, rewriters_chirho: &RewriterSetChirho, ct_chirho: CtChirho) {
        if !rewriters_chirho.is_empty_chirho() {
            self.wl_rw_eqs_chirho.push(ct_chirho);
        } else if is_nominal_equality_ct_chirho(&ct_chirho) {
            self.wl_eqs_n_chirho.push(ct_chirho);
        } else {
            self.wl_eqs_x_chirho.push(ct_chirho);
        }
    }

    /// `extendWorkListChildEqs`: the equalities left of an equality or of another constraint;
    /// they are as rewritten as it is.
    pub fn push_child_eqs_chirho(
        &mut self,
        parent_chirho: &CtEvidenceChirho,
        cts_chirho: Vec<CtChirho>,
    ) {
        let rewriters_chirho = parent_chirho.rewriters_chirho();
        for ct_chirho in cts_chirho.into_iter().rev() {
            self.push_eq_chirho(&rewriters_chirho, ct_chirho);
        }
    }

    /// `extendWorkListRewrittenEqs`.
    pub fn push_rewritten_eqs_chirho(&mut self, eqs_chirho: Vec<EqCtChirho>) {
        self.wl_rw_eqs_chirho
            .extend(eqs_chirho.into_iter().rev().map(CtChirho::CEqCanChirho));
    }

    /// `extendWorkListCt`.
    pub fn push_ct_chirho(&mut self, ct_chirho: CtChirho) {
        let is_equality_chirho = match classify_pred_type_chirho(ct_chirho.pred_chirho()) {
            PredChirho::EqPredChirho(..) => true,
            PredChirho::ClassPredChirho(class_chirho, _) => is_equality_class_chirho(class_chirho),
            PredChirho::IrredPredChirho(_) | PredChirho::ForAllPredChirho(..) => false,
        };
        if is_equality_chirho {
            let rewriters_chirho = ct_chirho.evidence_chirho().rewriters_chirho();
            self.push_eq_chirho(&rewriters_chirho, ct_chirho);
        } else {
            self.wl_rest_chirho.push(ct_chirho);
        }
    }

    /// `extendWorkListCts`: the first of them is next.
    pub fn push_cts_chirho(&mut self, cts_chirho: Vec<CtChirho>) {
        for ct_chirho in cts_chirho.into_iter().rev() {
            self.push_ct_chirho(ct_chirho);
        }
    }

    /// `selectNextWorkItem`. A rewritten equality whose rewriters are solved by now comes
    /// before the other constraints, one that still has some after them.
    pub fn pop_next_chirho(&mut self) -> Option<CtChirho> {
        if let Some(ct_chirho) = self
            .wl_eqs_n_chirho
            .pop()
            .or_else(|| self.wl_eqs_x_chirho.pop())
        {
            return Some(ct_chirho);
        }
        for place_chirho in (0..self.wl_rw_eqs_chirho.len()).rev() {
            zonk_ct_rewriter_set_chirho(&mut self.wl_rw_eqs_chirho[place_chirho]);
            if self.wl_rw_eqs_chirho[place_chirho]
                .evidence_chirho()
                .rewriters_chirho()
                .is_empty_chirho()
            {
                // Those that were looked at before it go behind the rest.
                let mut rest_chirho = self.wl_rw_eqs_chirho.split_off(place_chirho);
                let ct_chirho = rest_chirho.remove(0);
                rest_chirho.reverse();
                rest_chirho.append(&mut self.wl_rw_eqs_chirho);
                self.wl_rw_eqs_chirho = rest_chirho;
                return Some(ct_chirho);
            }
        }
        self.wl_rw_eqs_chirho.reverse();
        self.wl_rest_chirho
            .pop()
            .or_else(|| self.wl_rw_eqs_chirho.pop())
    }
}
