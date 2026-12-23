// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Quantified constraints: a given one is an instance of its own, a wanted one becomes an
//! implication. The middle of `compiler/GHC/Tc/Solver/Solve.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::convert::Infallible;
use std::rc::Rc;

use super::dictionary_chirho::{DO_NOT_EXPAND_CHIRHO, SubclassChirho};
use super::monad_chirho::{StageChirho, StopChirho, TcSChirho};
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtOriginChirho, EvBindsVarChirho, EvFunChirho, EvTermChirho,
    ImplicationChirho, QcInstChirho, TcEvBindsChirho, WantedConstraintsChirho, WantedCtChirho,
};
use crate::checker_chirho::monad_chirho::TcResultChirho;
use crate::checker_chirho::things_chirho::get_class_pred_tys_maybe_chirho;
use crate::checker_chirho::types_chirho::{
    ClsInstOrQcChirho, PatersonSizeChirho, PredTypeChirho, SkolemInfoAnonChirho, SkolemInfoChirho,
    SubstChirho, TyVarChirho, eq_type_chirho, ty_co_vars_of_types_chirho,
};

impl TcSChirho<'_> {
    /// `solveForAllNC`.
    pub(super) fn solve_for_all_nc_chirho(
        self,
        qci_ev_chirho: CtEvidenceChirho,
        qci_tvs_chirho: Vec<TyVarChirho>,
        qci_theta_chirho: Vec<PredTypeChirho>,
        qci_body_chirho: PredTypeChirho,
    ) -> StageChirho<Infallible> {
        let qci_pend_sc_chirho = match get_class_pred_tys_maybe_chirho(qci_body_chirho) {
            Some((class_chirho, args_chirho)) if class_chirho.class_has_scs_chirho() => {
                if qci_ev_chirho.is_given_chirho() {
                    let supers_chirho = self.strict_super_classes_chirho(
                        self.tc_chirho.top_chirho.givens_fuel_chirho,
                        SubclassChirho {
                            evidence_chirho: &qci_ev_chirho,
                            vars_chirho: &qci_tvs_chirho,
                            theta_chirho: &qci_theta_chirho,
                            class_chirho,
                            args_chirho,
                        },
                    );
                    self.emit_work_chirho(supers_chirho);
                    DO_NOT_EXPAND_CHIRHO
                } else {
                    self.tc_chirho.top_chirho.qcs_fuel_chirho
                }
            }
            _ => DO_NOT_EXPAND_CHIRHO,
        };
        self.solve_for_all_chirho(QcInstChirho {
            qci_ev_chirho,
            qci_tvs_chirho,
            qci_theta_chirho,
            qci_body_chirho,
            qci_pend_sc_chirho,
        })
    }

    /// `solveForAll`.
    pub(super) fn solve_for_all_chirho(
        self,
        instance_chirho: QcInstChirho,
    ) -> StageChirho<Infallible> {
        if instance_chirho.qci_ev_chirho.is_wanted_chirho() {
            // `tryInertQCs`: Note [Solving Wanted QCs from Given QCs].
            let known_chirho = self.with_inerts_chirho(|inerts_chirho| {
                inerts_chirho
                    .inert_cans_chirho
                    .inert_qcis_chirho
                    .iter()
                    .find(|other_chirho| {
                        eq_type_chirho(
                            other_chirho.qci_ev_chirho.pred_chirho(),
                            instance_chirho.qci_ev_chirho.pred_chirho(),
                        )
                    })
                    .map(|other_chirho| other_chirho.qci_ev_chirho.term_chirho())
            });
            if let Some(term_chirho) = known_chirho {
                self.set_ev_bind_if_wanted_chirho(
                    &instance_chirho.qci_ev_chirho,
                    true,
                    term_chirho,
                );
                return Err(StopChirho::SolvedChirho);
            }
        }
        self.add_inert_qci_chirho(instance_chirho);
        Err(StopChirho::SolvedChirho)
    }

    /// `solveWantedQCIs`: the others stay as they are.
    pub(super) fn solve_wanted_qcis_chirho(
        self,
        wanteds_chirho: Vec<CtChirho>,
    ) -> TcResultChirho<(Vec<CtChirho>, Vec<ImplicationChirho>)> {
        let mut cts_chirho = Vec::with_capacity(wanteds_chirho.len());
        let mut implications_chirho = Vec::new();
        for ct_chirho in wanteds_chirho {
            match ct_chirho {
                CtChirho::CQuantCanChirho(instance_chirho) => {
                    match self.solve_wanted_qci_chirho(&instance_chirho)? {
                        Some(implication_chirho) => implications_chirho.push(implication_chirho),
                        None => cts_chirho.push(CtChirho::CQuantCanChirho(instance_chirho)),
                    }
                }
                other_chirho => cts_chirho.push(other_chirho),
            }
        }
        Ok((cts_chirho, implications_chirho))
    }

    /// `solveWantedQCI`, after Note [Solving a Wanted forall-constraint].
    fn solve_wanted_qci_chirho(
        self,
        instance_chirho: &QcInstChirho,
    ) -> TcResultChirho<Option<ImplicationChirho>> {
        let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = &instance_chirho.qci_ev_chirho else {
            unreachable!("{instance_chirho:?} is given");
        };
        self.set_src_span_chirho(wanted_chirho.ctev_loc_chirho.span_chirho(), |tcs_chirho| {
            tcs_chirho.qci_to_implication_chirho(instance_chirho, wanted_chirho)
        })
    }

    fn qci_to_implication_chirho(
        self,
        instance_chirho: &QcInstChirho,
        wanted_chirho: &WantedCtChirho,
    ) -> TcResultChirho<Option<ImplicationChirho>> {
        let loc_chirho = &wanted_chirho.ctev_loc_chirho;
        let is_qc_chirho = ClsInstOrQcChirho::IsQcChirho(
            wanted_chirho.ctev_pred_chirho,
            Rc::clone(&loc_chirho.ctl_origin_chirho),
        );
        let mut in_scope_chirho = ty_co_vars_of_types_chirho(&instance_chirho.qci_theta_chirho);
        in_scope_chirho.union_chirho(&ty_co_vars_of_types_chirho(&[
            instance_chirho.qci_body_chirho
        ]));
        for var_chirho in &instance_chirho.qci_tvs_chirho {
            in_scope_chirho.remove_chirho(*var_chirho);
        }
        let info_chirho = SkolemInfoChirho::open_chirho();
        let mut subst_chirho = SubstChirho::empty_chirho(in_scope_chirho);
        let skolems_chirho = self.tc_chirho.tc_inst_skol_ty_vars_x_chirho(
            info_chirho,
            false,
            &mut subst_chirho,
            &instance_chirho.qci_tvs_chirho,
        );
        let body_chirho = subst_chirho.subst_ty_chirho(instance_chirho.qci_body_chirho);
        let anon_chirho = info_chirho.tell_chirho(SkolemInfoAnonChirho::InstSkolChirho(
            is_qc_chirho.clone(),
            PatersonSizeChirho::of_head_chirho(body_chirho),
        ));
        let givens_chirho = self
            .tc_chirho
            .new_ev_vars_chirho(&subst_chirho.subst_tys_chirho(&instance_chirho.qci_theta_chirho));
        let (level_chirho, evidence_chirho) = self.push_level_chirho(|tcs_chirho| {
            // Naked, as the superclasses of an instance are: they may not solve it.
            let loc_chirho =
                loc_chirho.with_origin_chirho(CtOriginChirho::ScOriginChirho(is_qc_chirho, true));
            tcs_chirho.new_wanted_nc_chirho(
                &loc_chirho,
                &wanted_chirho.ctev_rewriters_chirho,
                body_chirho,
            )
        });
        let et_body_chirho = evidence_chirho.ev_id_chirho();
        let binds_chirho = EvBindsVarChirho::new_chirho();
        let implication_chirho = self.solve_implication_chirho(ImplicationChirho {
            ic_skols_chirho: skolems_chirho.clone(),
            ic_given_chirho: givens_chirho.clone(),
            ic_wanted_chirho: WantedConstraintsChirho::simple_chirho([evidence_chirho]),
            ic_warn_inaccessible_chirho: false,
            ..ImplicationChirho::new_chirho(
                level_chirho,
                anon_chirho,
                loc_chirho.ctl_env_chirho.clone(),
                binds_chirho.clone(),
            )
        })?;
        if self.mode_chirho().fully_solve_qcis_chirho
            && !implication_chirho.ic_status_chirho.is_solved_chirho()
        {
            return Ok(None);
        }
        let term_chirho = EvTermChirho::EvFunChirho(Rc::new(EvFunChirho {
            et_tvs_chirho: skolems_chirho,
            et_given_chirho: givens_chirho,
            et_binds_chirho: TcEvBindsChirho::TcEvBindsChirho(binds_chirho),
            et_body_chirho,
        }));
        self.set_wanted_ev_term_chirho(wanted_chirho.ctev_dest_chirho, true, term_chirho);
        Ok(Some(implication_chirho))
    }
}
