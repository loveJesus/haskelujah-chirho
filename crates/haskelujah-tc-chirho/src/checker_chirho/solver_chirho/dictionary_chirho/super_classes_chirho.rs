// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The superclasses of constraints, and the evidence of call stacks: the parts of
//! `compiler/GHC/Tc/Solver/Dict.hs` that make a dictionary constraint canonical.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, HsIPNameChirho, INTERNAL_UNIT_CHIRHO, ModuleChirho, OccNameChirho, SymbolChirho,
    WiredThingChirho, external_name_chirho,
};

use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtLocChirho, CtOriginChirho, DictCtChirho, EvCallStackChirho,
    EvExprChirho, EvLitChirho, ExpansionFuelChirho, GivenCtChirho, QcInstChirho, WantedCtChirho,
};
use crate::checker_chirho::environment_chirho::{lookup_data_con_chirho, lookup_id_chirho};
use crate::checker_chirho::solver_chirho::monad_chirho::{StageChirho, TcSChirho};
use crate::checker_chirho::things_chirho::{
    ClassChirho, IdChirho, PredChirho, TyConKeyChirho, class_method_inst_ty_chirho,
    classify_pred_type_chirho, imm_super_classes_chirho, is_c_tuple_class_chirho,
    is_call_stack_pred_chirho, is_equality_class_chirho, mk_class_pred_chirho,
    tc_split_dfun_ty_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    PatersonSizeChirho, PredTypeChirho, SkolemInfoAnonChirho, TyVarChirho, TypeChirho,
    is_unlifted_type_chirho, mk_inf_for_all_tys_chirho, mk_invis_fun_tys_chirho,
    mk_ty_con_app_chirho, mk_ty_con_ty_chirho, mk_ty_var_tys_chirho, no_free_vars_of_type_chirho,
    split_for_all_ty_vars_chirho, split_fun_tys_chirho,
};

/// `doNotExpand`.
pub(in crate::checker_chirho::solver_chirho) const DO_NOT_EXPAND_CHIRHO: ExpansionFuelChirho = 0;

/// The class constraint whose superclasses are wanted, under these variables and this
/// context if it is a quantified one.
#[derive(Clone, Copy)]
pub(in crate::checker_chirho::solver_chirho) struct SubclassChirho<'e> {
    pub(in crate::checker_chirho::solver_chirho) evidence_chirho: &'e CtEvidenceChirho,
    pub(in crate::checker_chirho::solver_chirho) vars_chirho: &'e [TyVarChirho],
    pub(in crate::checker_chirho::solver_chirho) theta_chirho: &'e [PredTypeChirho],
    pub(in crate::checker_chirho::solver_chirho) class_chirho: ClassChirho,
    pub(in crate::checker_chirho::solver_chirho) args_chirho: &'static [TypeChirho],
}

impl TcSChirho<'_> {
    /// `canDictCt`.
    pub fn can_dict_ct_chirho(
        self,
        di_ev_chirho: CtEvidenceChirho,
        di_cls_chirho: ClassChirho,
        di_tys_chirho: &'static [TypeChirho],
    ) -> StageChirho<DictCtChirho> {
        let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = &di_ev_chirho else {
            // The superclasses of a given are given as well, from the start.
            let supers_chirho = self.strict_super_classes_chirho(
                self.tc_chirho.top_chirho.givens_fuel_chirho,
                SubclassChirho {
                    evidence_chirho: &di_ev_chirho,
                    vars_chirho: &[],
                    theta_chirho: &[],
                    class_chirho: di_cls_chirho,
                    args_chirho: di_tys_chirho,
                },
            );
            self.emit_work_chirho(supers_chirho);
            return Ok(DictCtChirho {
                di_ev_chirho,
                di_cls_chirho,
                di_tys_chirho,
                di_pend_sc_chirho: DO_NOT_EXPAND_CHIRHO,
            });
        };
        let origin_chirho = &wanted_chirho.ctev_loc_chirho.ctl_origin_chirho;
        if let Some(name_chirho) = is_call_stack_pred_chirho(di_cls_chirho, di_tys_chirho)
            && let Some(called_chirho) = origin_chirho.push_call_stack_chirho()
        {
            // The stack here is the one around, with this call on it. The new constraint
            // looks like an implicit parameter, so that this does not happen to it again.
            let new_loc_chirho = wanted_chirho.ctev_loc_chirho.with_origin_chirho(
                CtOriginChirho::IPOccOriginChirho(HsIPNameChirho(SymbolChirho::from(
                    name_text_chirho(name_chirho).as_str(),
                ))),
            );
            let new_ev_chirho = self.new_wanted_nc_chirho(
                &new_loc_chirho,
                &wanted_chirho.ctev_rewriters_chirho,
                wanted_chirho.ctev_pred_chirho,
            );
            self.solve_call_stack_chirho(
                &di_ev_chirho,
                &EvCallStackChirho::EvCsPushCallChirho(
                    called_chirho,
                    wanted_chirho.ctev_loc_chirho.span_chirho(),
                    new_ev_chirho.expr_chirho(),
                ),
            );
            return Ok(DictCtChirho {
                di_ev_chirho: new_ev_chirho,
                di_cls_chirho,
                di_tys_chirho,
                di_pend_sc_chirho: DO_NOT_EXPAND_CHIRHO,
            });
        }
        let di_pend_sc_chirho = if di_cls_chirho.class_has_scs_chirho() {
            self.tc_chirho.top_chirho.wanteds_fuel_chirho
        } else {
            DO_NOT_EXPAND_CHIRHO
        };
        Ok(DictCtChirho {
            di_ev_chirho,
            di_cls_chirho,
            di_tys_chirho,
            di_pend_sc_chirho,
        })
    }

    /// `solveCallStack`.
    pub fn solve_call_stack_chirho(
        self,
        evidence_chirho: &CtEvidenceChirho,
        stack_chirho: &EvCallStackChirho,
    ) {
        let pred_chirho = evidence_chirho.pred_chirho();
        let term_chirho =
            call_stack_expr_chirho(pred_chirho, stack_chirho).wrap_ip_chirho(pred_chirho);
        self.set_ev_bind_if_wanted_chirho(evidence_chirho, true, term_chirho.into());
    }

    /// `makeSuperClasses`.
    pub fn make_super_classes_chirho(self, cts_chirho: Vec<CtChirho>) -> Vec<CtChirho> {
        cts_chirho
            .into_iter()
            .flat_map(|ct_chirho| match ct_chirho {
                CtChirho::CDictCanChirho(dict_chirho) => self.strict_super_classes_chirho(
                    dict_chirho.di_pend_sc_chirho,
                    SubclassChirho {
                        evidence_chirho: &dict_chirho.di_ev_chirho,
                        vars_chirho: &[],
                        theta_chirho: &[],
                        class_chirho: dict_chirho.di_cls_chirho,
                        args_chirho: dict_chirho.di_tys_chirho,
                    },
                ),
                CtChirho::CQuantCanChirho(instance_chirho) => {
                    let parts_chirho =
                        tc_split_dfun_ty_chirho(instance_chirho.qci_ev_chirho.pred_chirho());
                    self.strict_super_classes_chirho(
                        instance_chirho.qci_pend_sc_chirho,
                        SubclassChirho {
                            evidence_chirho: &instance_chirho.qci_ev_chirho,
                            vars_chirho: &parts_chirho.vars_chirho,
                            theta_chirho: &parts_chirho.theta_chirho,
                            class_chirho: parts_chirho.class_chirho,
                            args_chirho: parts_chirho.args_chirho,
                        },
                    )
                }
                other_chirho => unreachable!("{other_chirho:?} has no superclasses"),
            })
            .collect()
    }

    /// `mkStrictSuperClasses`.
    pub(in crate::checker_chirho::solver_chirho) fn strict_super_classes_chirho(
        self,
        fuel_chirho: ExpansionFuelChirho,
        of_chirho: SubclassChirho<'_>,
    ) -> Vec<CtChirho> {
        self.strict_super_classes_x_chirho(
            fuel_chirho.saturating_sub(1),
            &[of_chirho.class_chirho],
            of_chirho,
        )
    }

    /// `mk_strict_superclasses`: those above the class, up to the classes seen already.
    fn strict_super_classes_x_chirho(
        self,
        fuel_chirho: ExpansionFuelChirho,
        seen_chirho: &[ClassChirho],
        of_chirho: SubclassChirho<'_>,
    ) -> Vec<CtChirho> {
        if is_equality_class_chirho(of_chirho.class_chirho) {
            return Vec::new();
        }
        match of_chirho.evidence_chirho {
            CtEvidenceChirho::CtGivenChirho(given_chirho) => {
                self.given_super_classes_chirho(fuel_chirho, seen_chirho, of_chirho, given_chirho)
            }
            CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
                self.wanted_super_classes_chirho(fuel_chirho, seen_chirho, of_chirho, wanted_chirho)
            }
        }
    }

    fn given_super_classes_chirho(
        self,
        fuel_chirho: ExpansionFuelChirho,
        seen_chirho: &[ClassChirho],
        of_chirho: SubclassChirho<'_>,
        given_chirho: &GivenCtChirho,
    ) -> Vec<CtChirho> {
        let quantified_chirho =
            !(of_chirho.vars_chirho.is_empty() && of_chirho.theta_chirho.is_empty());
        let loc_chirho = super_class_loc_chirho(
            of_chirho.class_chirho,
            of_chirho.args_chirho,
            &given_chirho.ctev_loc_chirho,
        );
        let mut cts_chirho = Vec::new();
        for selector_chirho in of_chirho.class_chirho.class_sc_sel_ids_chirho() {
            let sc_pred_chirho =
                class_method_inst_ty_chirho(*selector_chirho, of_chirho.args_chirho);
            if quantified_chirho && is_unlifted_type_chirho(sc_pred_chirho) {
                // Note [Equality superclasses in quantified constraints].
                continue;
            }
            let evidence_chirho = if quantified_chirho {
                let (pred_chirho, expr_chirho) = self.under_binders_chirho(
                    *selector_chirho,
                    sc_pred_chirho,
                    of_chirho,
                    given_chirho.ctev_evar_chirho,
                );
                self.new_given_chirho(loc_chirho.clone(), pred_chirho, expr_chirho.into())
            } else {
                let expr_chirho = EvExprChirho::id_app_chirho(
                    *selector_chirho,
                    of_chirho.args_chirho,
                    [EvExprChirho::VarChirho(given_chirho.ctev_evar_chirho)],
                );
                self.new_given_chirho(loc_chirho.clone(), sc_pred_chirho, expr_chirho.into())
            };
            cts_chirho.extend(self.super_classes_chirho(
                fuel_chirho,
                seen_chirho,
                &evidence_chirho,
                of_chirho.vars_chirho,
                of_chirho.theta_chirho,
                sc_pred_chirho,
            ));
        }
        cts_chirho
    }

    /// `mk_given_desc`: the binders come out to the front, over those of the superclass.
    fn under_binders_chirho(
        self,
        selector_chirho: IdChirho,
        sc_pred_chirho: PredTypeChirho,
        of_chirho: SubclassChirho<'_>,
        given_chirho: IdChirho,
    ) -> (PredTypeChirho, EvExprChirho) {
        let (sc_vars_chirho, sc_rho_chirho) = split_for_all_ty_vars_chirho(sc_pred_chirho);
        let (sc_theta_chirho, sc_body_chirho) = split_fun_tys_chirho(sc_rho_chirho);
        let all_vars_chirho = [of_chirho.vars_chirho, &sc_vars_chirho].concat();
        let all_theta_chirho: Vec<PredTypeChirho> = of_chirho
            .theta_chirho
            .iter()
            .copied()
            .chain(
                sc_theta_chirho
                    .iter()
                    .map(|part_chirho| part_chirho.scaled_thing_chirho),
            )
            .collect();
        let dicts_chirho = self.tc_chirho.new_ev_vars_chirho(of_chirho.theta_chirho);
        let dict_chirho = EvExprChirho::id_app_chirho(
            given_chirho,
            &mk_ty_var_tys_chirho(of_chirho.vars_chirho),
            dicts_chirho.iter().copied().map(EvExprChirho::VarChirho),
        );
        let body_chirho =
            EvExprChirho::id_app_chirho(selector_chirho, of_chirho.args_chirho, [dict_chirho])
                .apply_chirho(&mk_ty_var_tys_chirho(&sc_vars_chirho), []);
        let body_chirho = dicts_chirho
            .iter()
            .rev()
            .fold(body_chirho, |body_chirho, dict_chirho| {
                EvExprChirho::LamChirho(*dict_chirho, Rc::new(body_chirho))
            });
        let body_chirho = all_vars_chirho
            .iter()
            .rev()
            .fold(body_chirho, |body_chirho, var_chirho| {
                EvExprChirho::TyLamChirho(*var_chirho, Rc::new(body_chirho))
            });
        (
            mk_inf_for_all_tys_chirho(
                &all_vars_chirho,
                mk_invis_fun_tys_chirho(&all_theta_chirho, sc_body_chirho),
            ),
            body_chirho,
        )
    }

    fn wanted_super_classes_chirho(
        self,
        fuel_chirho: ExpansionFuelChirho,
        seen_chirho: &[ClassChirho],
        of_chirho: SubclassChirho<'_>,
        wanted_chirho: &WantedCtChirho,
    ) -> Vec<CtChirho> {
        if of_chirho
            .args_chirho
            .iter()
            .all(|arg_chirho| no_free_vars_of_type_chirho(*arg_chirho))
        {
            // They are only wanted for what they say about variables.
            return Vec::new();
        }
        let origin_chirho = CtOriginChirho::WantedSuperclassOriginChirho(
            wanted_chirho.ctev_pred_chirho,
            wanted_chirho.ctev_loc_chirho.ctl_origin_chirho.clone(),
        );
        let loc_chirho = wanted_chirho
            .ctev_loc_chirho
            .with_origin_chirho(origin_chirho);
        imm_super_classes_chirho(of_chirho.class_chirho, of_chirho.args_chirho)
            .into_iter()
            .flat_map(|pred_chirho| {
                let evidence_chirho = self.new_wanted_nc_chirho(
                    &loc_chirho,
                    &wanted_chirho.ctev_rewriters_chirho,
                    pred_chirho,
                );
                self.super_classes_chirho(
                    fuel_chirho,
                    seen_chirho,
                    &evidence_chirho,
                    &[],
                    &[],
                    pred_chirho,
                )
            })
            .collect()
    }

    /// `mk_superclasses`: the constraint and what is above it.
    fn super_classes_chirho(
        self,
        fuel_chirho: ExpansionFuelChirho,
        seen_chirho: &[ClassChirho],
        evidence_chirho: &CtEvidenceChirho,
        vars_chirho: &[TyVarChirho],
        theta_chirho: &[PredTypeChirho],
        pred_chirho: PredTypeChirho,
    ) -> Vec<CtChirho> {
        let PredChirho::ClassPredChirho(class_chirho, args_chirho) =
            classify_pred_type_chirho(pred_chirho)
        else {
            return vec![CtChirho::CNonCanonicalChirho(evidence_chirho.clone())];
        };
        // `mk_superclasses_of`.
        let this_ct_chirho = |fuel_chirho| {
            if vars_chirho.is_empty() && theta_chirho.is_empty() {
                CtChirho::CDictCanChirho(DictCtChirho {
                    di_ev_chirho: evidence_chirho.clone(),
                    di_cls_chirho: class_chirho,
                    di_tys_chirho: args_chirho,
                    di_pend_sc_chirho: fuel_chirho,
                })
            } else {
                CtChirho::CQuantCanChirho(QcInstChirho {
                    qci_ev_chirho: evidence_chirho.clone(),
                    qci_tvs_chirho: vars_chirho.to_vec(),
                    qci_theta_chirho: theta_chirho.to_vec(),
                    qci_body_chirho: mk_class_pred_chirho(class_chirho, args_chirho),
                    qci_pend_sc_chirho: fuel_chirho,
                })
            }
        };
        if !is_c_tuple_class_chirho(class_chirho) && seen_chirho.contains(&class_chirho) {
            // Round again only if the solver asks for it.
            return vec![this_ct_chirho(fuel_chirho)];
        }
        let seen_chirho = [seen_chirho, &[class_chirho]].concat();
        let mut cts_chirho = vec![this_ct_chirho(DO_NOT_EXPAND_CHIRHO)];
        cts_chirho.extend(self.strict_super_classes_x_chirho(
            fuel_chirho,
            &seen_chirho,
            SubclassChirho {
                evidence_chirho,
                vars_chirho,
                theta_chirho,
                class_chirho,
                args_chirho,
            },
        ));
        cts_chirho
    }
}

/// `sc_loc`: where the superclasses of a given come from, one step further up. Those of an
/// instance head are blocked once the class is not smaller than the head.
fn super_class_loc_chirho(
    class_chirho: ClassChirho,
    args_chirho: &[TypeChirho],
    loc_chirho: &CtLocChirho,
) -> CtLocChirho {
    if is_c_tuple_class_chirho(class_chirho) {
        return loc_chirho.clone();
    }
    let newly_blocked_chirho = |info_chirho: &SkolemInfoAnonChirho| match info_chirho {
        SkolemInfoAnonChirho::InstSkolChirho(_, head_size_chirho) => {
            PatersonSizeChirho::of_class_pred_chirho(class_chirho, args_chirho)
                .less_than_chirho(head_size_chirho)
                .is_some()
        }
        _ => false,
    };
    loc_chirho.with_origin_chirho(match &*loc_chirho.ctl_origin_chirho {
        CtOriginChirho::GivenSCOriginChirho(info_chirho, depth_chirho, blocked_chirho) => {
            CtOriginChirho::GivenSCOriginChirho(
                info_chirho,
                depth_chirho + 1,
                *blocked_chirho || newly_blocked_chirho(info_chirho),
            )
        }
        CtOriginChirho::GivenOriginChirho(info_chirho) => {
            CtOriginChirho::GivenSCOriginChirho(info_chirho, 1, newly_blocked_chirho(info_chirho))
        }
        other_chirho => unreachable!("a given constraint of origin {other_chirho:?}"),
    })
}

/// `evCallStack`.
fn call_stack_expr_chirho(
    pred_chirho: PredTypeChirho,
    stack_chirho: &EvCallStackChirho,
) -> EvExprChirho {
    let name_chirho = |occ_chirho| {
        external_name_chirho(
            ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Stack.Types"),
            occ_chirho,
        )
    };
    let value_chirho = |text_chirho: &str| {
        let id_chirho = lookup_id_chirho(name_chirho(OccNameChirho::var_chirho(text_chirho)));
        EvExprChirho::VarChirho(
            id_chirho.expect("GHC.Internal.Stack.Types has the functions of call stacks"),
        )
    };
    match stack_chirho {
        EvCallStackChirho::EvCsEmptyChirho => value_chirho("emptyCallStack"),
        EvCallStackChirho::EvCsPushCallChirho(called_chirho, span_chirho, outer_chirho) => {
            let src_loc_chirho =
                lookup_data_con_chirho(name_chirho(OccNameChirho::data_chirho("SrcLoc")))
                    .expect("GHC.Internal.Stack.Types has SrcLoc")
                    .ty_con_chirho();
            let string_chirho = mk_ty_con_app_chirho(
                ty_con_chirho(TyConKeyChirho::ListKeyChirho),
                &[ty_con_ty_chirho(TyConKeyChirho::CharKeyChirho)],
            );
            let pair_chirho = lookup_data_con_chirho(
                WiredThingChirho::TupleDataConChirho(BoxityChirho::BoxedChirho, 2).name_chirho(),
            )
            .expect("pairs are built in")
            .wrap_id_chirho();
            let text_chirho = called_chirho.text_chirho().chars().map(u32::from).collect();
            let site_chirho = EvExprChirho::id_app_chirho(
                pair_chirho,
                &[string_chirho, mk_ty_con_ty_chirho(src_loc_chirho)],
                [
                    EvExprChirho::LitChirho(EvLitChirho::StringLitChirho(text_chirho)),
                    EvExprChirho::LitChirho(EvLitChirho::SrcLocLitChirho(*span_chirho)),
                ],
            );
            value_chirho("pushCallStack").apply_chirho(
                &[],
                [
                    site_chirho,
                    outer_chirho.clone().unwrap_ip_chirho(pred_chirho),
                ],
            )
        }
    }
}

/// The text of a string literal of a type.
fn name_text_chirho(code_points_chirho: &[u32]) -> String {
    code_points_chirho
        .iter()
        .filter_map(|code_chirho| char::from_u32(*code_chirho))
        .collect()
}
