// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! New constraints: evidence variables, holes for coercions, and wanted constraints. From
//! `compiler/GHC/Tc/Utils/TcMType.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;
use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::OccNameChirho;

use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CoercionHoleChirho, CtChirho, CtEvidenceChirho, CtLocChirho, CtOriginChirho,
    DelayedErrorChirho, EvBindsVarChirho, EvTermChirho, EvVarChirho, HoleChirho, HoleSortChirho,
    ImplicationChirho, RewriterSetChirho, TcEvDestChirho, TypeOrKindChirho,
    WantedConstraintsChirho, WantedCtChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    ClassChirho, EqRelChirho, IdChirho, PredChirho, classify_pred_type_chirho, is_eq_pred_chirho,
    many_ty_chirho, mk_class_pred_chirho, mk_eq_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SkolemInfoAnonChirho, TcLevelChirho, TypeChirho,
};

/// `predTypeOccName`.
fn pred_type_occ_name_chirho(pred_chirho: PredTypeChirho) -> OccNameChirho {
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::ClassPredChirho(class_chirho, _) => dict_occ_chirho(class_chirho),
        PredChirho::EqPredChirho(..) => OccNameChirho::var_chirho("co"),
        PredChirho::IrredPredChirho(_) => OccNameChirho::var_chirho("irred"),
        PredChirho::ForAllPredChirho(..) => OccNameChirho::var_chirho("df"),
    }
}

/// `mkDictOcc`.
fn dict_occ_chirho(class_chirho: ClassChirho) -> OccNameChirho {
    OccNameChirho::var_chirho(&*format!("$d{}", class_chirho.name_chirho().text_chirho()))
}

impl TcMChirho<'_> {
    /// `newEvVar`.
    pub fn new_ev_var_chirho(self, pred_chirho: PredTypeChirho) -> EvVarChirho {
        IdChirho::new_local_chirho(
            self.new_sys_name_chirho(pred_type_occ_name_chirho(pred_chirho)),
            many_ty_chirho(),
            pred_chirho,
        )
    }

    /// `newEvVars`.
    pub fn new_ev_vars_chirho(self, theta_chirho: &[PredTypeChirho]) -> Vec<EvVarChirho> {
        theta_chirho
            .iter()
            .map(|pred_chirho| self.new_ev_var_chirho(*pred_chirho))
            .collect()
    }

    /// `newDict`.
    pub fn new_dict_chirho(
        self,
        class_chirho: ClassChirho,
        types_chirho: &[TypeChirho],
    ) -> EvVarChirho {
        self.new_ev_var_chirho(mk_class_pred_chirho(class_chirho, types_chirho))
    }

    /// `newCoercionHole`.
    pub fn new_coercion_hole_chirho(self, pred_chirho: PredTypeChirho) -> CoercionHoleChirho {
        CoercionHoleChirho::new_chirho(self.new_ev_var_chirho(pred_chirho))
    }

    /// `newWantedWithLoc`, with the equalities that rewrote it.
    pub fn new_wanted_with_chirho(
        self,
        loc_chirho: CtLocChirho,
        rewriters_chirho: RewriterSetChirho,
        pred_chirho: PredTypeChirho,
    ) -> CtEvidenceChirho {
        CtEvidenceChirho::CtWantedChirho(WantedCtChirho {
            ctev_pred_chirho: pred_chirho,
            ctev_dest_chirho: if is_eq_pred_chirho(pred_chirho) {
                TcEvDestChirho::HoleDestChirho(self.new_coercion_hole_chirho(pred_chirho))
            } else {
                TcEvDestChirho::EvVarDestChirho(self.new_ev_var_chirho(pred_chirho))
            },
            ctev_loc_chirho: loc_chirho,
            ctev_rewriters_chirho: rewriters_chirho,
        })
    }

    /// `newWantedWithLoc`.
    pub fn new_wanted_with_loc_chirho(
        self,
        loc_chirho: CtLocChirho,
        pred_chirho: PredTypeChirho,
    ) -> CtEvidenceChirho {
        self.new_wanted_with_chirho(loc_chirho, RewriterSetChirho::default(), pred_chirho)
    }

    /// `newWanted`.
    pub fn new_wanted_chirho(
        self,
        origin_chirho: CtOriginChirho,
        t_or_k_chirho: Option<TypeOrKindChirho>,
        pred_chirho: PredTypeChirho,
    ) -> CtEvidenceChirho {
        self.new_wanted_with_loc_chirho(
            self.ct_loc_chirho(origin_chirho, t_or_k_chirho),
            pred_chirho,
        )
    }

    /// `newWanteds`.
    pub fn new_wanteds_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        theta_chirho: &[PredTypeChirho],
    ) -> Vec<CtEvidenceChirho> {
        theta_chirho
            .iter()
            .map(|pred_chirho| self.new_wanted_chirho(origin_chirho.clone(), None, *pred_chirho))
            .collect()
    }

    // Copies of constraints, so that solving them leaves the first ones open.

    /// `cloneWanted`: only equalities have holes, and only holes are filled in place.
    fn clone_wanted_chirho(self, ct_chirho: &CtChirho) -> CtChirho {
        let mut evidence_chirho = ct_chirho.evidence_chirho().clone();
        if let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = &mut evidence_chirho
            && matches!(
                wanted_chirho.ctev_dest_chirho,
                TcEvDestChirho::HoleDestChirho(_)
            )
        {
            wanted_chirho.ctev_dest_chirho = TcEvDestChirho::HoleDestChirho(
                self.new_coercion_hole_chirho(wanted_chirho.ctev_pred_chirho),
            );
        }
        CtChirho::CNonCanonicalChirho(evidence_chirho)
    }

    /// `cloneWC`.
    pub fn clone_wc_chirho(
        self,
        wanted_chirho: &WantedConstraintsChirho,
    ) -> WantedConstraintsChirho {
        WantedConstraintsChirho {
            wc_simple_chirho: wanted_chirho
                .wc_simple_chirho
                .iter()
                .map(|ct_chirho| self.clone_wanted_chirho(ct_chirho))
                .collect(),
            wc_impl_chirho: wanted_chirho
                .wc_impl_chirho
                .iter()
                .map(|implication_chirho| ImplicationChirho {
                    ic_binds_chirho: implication_chirho.ic_binds_chirho.fresh_chirho(),
                    ic_wanted_chirho: self.clone_wc_chirho(&implication_chirho.ic_wanted_chirho),
                    ..implication_chirho.clone()
                })
                .collect(),
            wc_errors_chirho: wanted_chirho.wc_errors_chirho.clone(),
        }
    }

    // Wanted constraints that are made and recorded at once.

    /// `emitWanted`.
    pub fn emit_wanted_chirho(
        self,
        origin_chirho: CtOriginChirho,
        pred_chirho: PredTypeChirho,
    ) -> EvTermChirho {
        let evidence_chirho = self.new_wanted_chirho(origin_chirho, None, pred_chirho);
        let term_chirho = evidence_chirho.term_chirho();
        self.emit_simple_chirho(CtChirho::CNonCanonicalChirho(evidence_chirho));
        term_chirho
    }

    /// `emitWantedEqs`.
    pub fn emit_wanted_eqs_chirho(
        self,
        origin_chirho: &CtOriginChirho,
        pairs_chirho: &[(TypeChirho, TypeChirho)],
    ) {
        for (left_chirho, right_chirho) in pairs_chirho {
            self.emit_wanted_eq_chirho(
                origin_chirho.clone(),
                TypeOrKindChirho::TypeLevelChirho,
                EqRelChirho::NomEqChirho,
                *left_chirho,
                *right_chirho,
            );
        }
    }

    /// `emitWantedEq`.
    pub fn emit_wanted_eq_chirho(
        self,
        origin_chirho: CtOriginChirho,
        t_or_k_chirho: TypeOrKindChirho,
        eq_rel_chirho: EqRelChirho,
        left_chirho: TypeChirho,
        right_chirho: TypeChirho,
    ) -> CoercionChirho {
        let pred_chirho = mk_eq_pred_chirho(eq_rel_chirho, left_chirho, right_chirho);
        let evidence_chirho =
            self.new_wanted_chirho(origin_chirho, Some(t_or_k_chirho), pred_chirho);
        let co_chirho = evidence_chirho.coercion_chirho();
        self.emit_simple_chirho(CtChirho::CNonCanonicalChirho(evidence_chirho));
        co_chirho
    }

    /// `emitWantedEvVar`.
    pub fn emit_wanted_ev_var_chirho(
        self,
        origin_chirho: CtOriginChirho,
        pred_chirho: PredTypeChirho,
    ) -> EvVarChirho {
        let evidence_chirho = self.new_wanted_chirho(origin_chirho, None, pred_chirho);
        let var_chirho = evidence_chirho.ev_id_chirho();
        self.emit_simple_chirho(CtChirho::CNonCanonicalChirho(evidence_chirho));
        var_chirho
    }

    /// `emitNewExprHole`: gives the place for the term that throws the deferred error.
    pub fn emit_new_expr_hole_chirho(
        self,
        occ_chirho: OccNameChirho,
        ty_chirho: TypeChirho,
    ) -> Rc<RefCell<Option<EvTermChirho>>> {
        let term_chirho = Rc::new(RefCell::new(None));
        self.emit_hole_chirho(HoleChirho {
            hole_sort_chirho: HoleSortChirho::ExprHoleChirho(Rc::clone(&term_chirho)),
            hole_occ_chirho: occ_chirho,
            hole_ty_chirho: ty_chirho,
            hole_loc_chirho: self.ct_loc_chirho(
                CtOriginChirho::ExprHoleOriginChirho(Some(occ_chirho)),
                Some(TypeOrKindChirho::TypeLevelChirho),
            ),
        });
        term_chirho
    }

    /// `emitHole`.
    pub fn emit_hole_chirho(self, hole_chirho: HoleChirho) {
        self.emit_delayed_error_chirho(DelayedErrorChirho::DeHoleChirho(hole_chirho));
    }

    /// `newImplication`, for these skolems. Its givens and wanted constraints are for the
    /// caller to add.
    pub fn new_implication_chirho(
        self,
        level_chirho: TcLevelChirho,
        info_chirho: &'static SkolemInfoAnonChirho,
        binds_chirho: EvBindsVarChirho,
    ) -> ImplicationChirho {
        let mut implication_chirho = ImplicationChirho::new_chirho(
            level_chirho,
            info_chirho,
            self.ct_loc_env_chirho(),
            binds_chirho,
        );
        implication_chirho.ic_warn_inaccessible_chirho = !self.lcl_chirho.tcl_in_gen_code_chirho;
        implication_chirho
    }
}
