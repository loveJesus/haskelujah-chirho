// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The order in which constraints are reported, and which are left out because another error
//! explains them. The first half of `compiler/GHC/Tc/Errors.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;

use super::explain_chirho::{
    explain_dicts_chirho, explain_equality_chirho, explain_implicit_params_chirho,
    explain_irreducible_chirho, explain_not_concrete_chirho, explain_quantified_chirho,
};
use super::report_chirho::{
    ErrorItemChirho, FrrInfoChirho, SolverReportChirho, UserGivenChirho, ignores_chirho,
};
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtFlavourChirho, CtLocEnvChirho, CtOriginChirho, DelayedErrorChirho,
    ErrCtxtsChirho, EvBindChirho, EvBindsVarChirho, EvExprChirho, HasGivenEqsChirho, HoleChirho,
    HoleSortChirho, ImplicStatusChirho, ImplicationChirho, TcEvDestChirho, WantedConstraintsChirho,
    contains_user_type_error_chirho, get_user_type_error_msg_chirho,
    is_unsatisfiable_ct_maybe_chirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcMessageChirho, TcRnMessageChirho};
use crate::checker_chirho::things_chirho::{
    EqRelChirho, PredChirho, classify_pred_type_chirho, is_ip_class_chirho, is_rigid_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    ReportRedundantConstraintsChirho, SkolemInfoAnonChirho, TcLevelChirho, TypeChirho,
    UserTypeCtxtChirho, eq_type_chirho, get_ty_var_maybe_chirho, type_kind_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_wc_chirho;

/// `SolverReportErrCtxt`. Each `bool` for a kind of error says whether it is one, and not a
/// warning.
#[derive(Clone)]
pub(super) struct ReportCtxtChirho<'e> {
    /// The implications around, the innermost first.
    pub(super) encl_chirho: Vec<&'e ImplicationChirho>,
    type_errors_chirho: bool,
    expr_holes_chirho: bool,
    type_holes_chirho: bool,
    out_of_scope_holes_chirho: bool,
    /// Something else is wrong already: only make deferred bindings.
    suppress_chirho: bool,
    binds_chirho: EvBindsVarChirho,
}

/// A step of `reportWanteds`: `ReporterSpec`.
struct ReporterSpecChirho {
    keep_chirho: fn(TcLevelChirho, &ErrorItemChirho, &PredChirho) -> bool,
    /// Whether errors of this step suppress all that follow.
    suppress_after_chirho: bool,
    reporter_chirho: ReporterChirho,
}

/// Reports the constraints of one step, and says whether it reported an error.
type ReporterChirho =
    for<'t, 'c, 'e, 'i> fn(TcMChirho<'t>, &'c ReportCtxtChirho<'e>, &'i [ErrorItemChirho]) -> bool;

/// Makes one error of the constraints of one place.
type ExplainChirho = for<'t, 'c, 'e, 'i> fn(
    TcMChirho<'t>,
    &'c ReportCtxtChirho<'e>,
    &'i [ErrorItemChirho],
) -> SolverReportChirho;

const fn step_chirho(
    keep_chirho: fn(TcLevelChirho, &ErrorItemChirho, &PredChirho) -> bool,
    suppress_after_chirho: bool,
    reporter_chirho: ReporterChirho,
) -> ReporterSpecChirho {
    ReporterSpecChirho {
        keep_chirho,
        suppress_after_chirho,
        reporter_chirho,
    }
}

/// The nominal equality that a constraint is.
fn nominal_chirho(pred_chirho: &PredChirho) -> Option<(TypeChirho, TypeChirho)> {
    match pred_chirho {
        PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) => {
            Some((*left_chirho, *right_chirho))
        }
        _ => None,
    }
}

fn is_given_eq_chirho(
    _: TcLevelChirho,
    item_chirho: &ErrorItemChirho,
    pred_chirho: &PredChirho,
) -> bool {
    item_chirho.ei_flavour_chirho == CtFlavourChirho::GivenChirho
        && matches!(pred_chirho, PredChirho::EqPredChirho(..))
}

/// `report1`, without the givens, which come second.
const EQUALITY_STEPS_CHIRHO: &[ReporterSpecChirho] = &[
    // Insoluble whatever the variables are.
    step_chirho(
        |_, _, pred_chirho| {
            nominal_chirho(pred_chirho).is_some_and(|(left_chirho, right_chirho)| {
                is_rigid_ty_chirho(left_chirho) && is_rigid_ty_chirho(right_chirho)
            })
        },
        true,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_equality_chirho)
        },
    ),
    step_chirho(
        |level_chirho, _, pred_chirho| {
            nominal_chirho(pred_chirho).is_some_and(|(left_chirho, right_chirho)| {
                is_skolem_ty_chirho(level_chirho, left_chirho) && is_rigid_ty_chirho(right_chirho)
            })
        },
        true,
        report_by_skolem_chirho,
    ),
    step_chirho(
        |_, item_chirho, _| frr_info_chirho(item_chirho).is_some(),
        true,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_not_concrete_chirho)
        },
    ),
    step_chirho(
        |level_chirho, _, pred_chirho| {
            nominal_chirho(pred_chirho)
                .is_some_and(|(left_chirho, _)| is_skolem_ty_chirho(level_chirho, left_chirho))
        },
        true,
        report_by_skolem_chirho,
    ),
    step_chirho(
        |_, item_chirho, _| contains_user_type_error_chirho(item_chirho.ei_pred_chirho),
        true,
        report_user_type_errors_chirho,
    ),
    step_chirho(
        |_, _, pred_chirho| {
            nominal_chirho(pred_chirho)
                .is_some_and(|(left_chirho, _)| get_ty_var_maybe_chirho(left_chirho).is_none())
        },
        true,
        report_by_skolem_chirho,
    ),
    // Those between types of one kind explain more than the others.
    step_chirho(
        |_, _, pred_chirho| {
            matches!(pred_chirho, PredChirho::EqPredChirho(_, left_chirho, right_chirho)
                if eq_type_chirho(type_kind_chirho(*left_chirho), type_kind_chirho(*right_chirho)))
        },
        true,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_equality_chirho)
        },
    ),
    step_chirho(
        |_, _, pred_chirho| matches!(pred_chirho, PredChirho::EqPredChirho(..)),
        true,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_equality_chirho)
        },
    ),
];

/// `report2`.
const OTHER_STEPS_CHIRHO: &[ReporterSpecChirho] = &[
    step_chirho(
        |_, _, pred_chirho| matches!(pred_chirho, PredChirho::ClassPredChirho(class_chirho, _) if is_ip_class_chirho(*class_chirho)),
        false,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(
                ctxt_chirho,
                items_chirho,
                explain_implicit_params_chirho,
            )
        },
    ),
    step_chirho(
        |_, _, pred_chirho| matches!(pred_chirho, PredChirho::IrredPredChirho(_)),
        false,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_irreducible_chirho)
        },
    ),
    step_chirho(
        |_, _, pred_chirho| matches!(pred_chirho, PredChirho::ClassPredChirho(..)),
        false,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_dicts_chirho)
        },
    ),
    step_chirho(
        |_, _, pred_chirho| matches!(pred_chirho, PredChirho::ForAllPredChirho(..)),
        false,
        |tc_chirho, ctxt_chirho, items_chirho| {
            tc_chirho.report_by_place_chirho(ctxt_chirho, items_chirho, explain_quantified_chirho)
        },
    ),
];

impl TcMChirho<'_> {
    /// `reportUnsolved`: the bindings are those of errors put off until the program runs.
    pub fn report_unsolved_chirho(
        self,
        wanted_chirho: WantedConstraintsChirho,
    ) -> Vec<EvBindChirho> {
        let binds_chirho = EvBindsVarChirho::new_chirho();
        let ctxt_chirho = ReportCtxtChirho {
            encl_chirho: Vec::new(),
            type_errors_chirho: !self.top_chirho.defer_type_errors_chirho,
            expr_holes_chirho: !self.top_chirho.defer_typed_holes_chirho,
            type_holes_chirho: !self.xopt_chirho(ExtensionChirho::PartialTypeSignaturesChirho),
            out_of_scope_holes_chirho: !self.top_chirho.defer_out_of_scope_chirho,
            suppress_chirho: false,
            binds_chirho: binds_chirho.clone(),
        };
        self.report_top_chirho(ctxt_chirho, wanted_chirho);
        binds_chirho.with_binds_chirho(|binds_chirho| binds_chirho.iter_chirho().cloned().collect())
    }

    /// `reportAllUnsolved`: nothing is put off, as in a kind.
    pub fn report_all_unsolved_chirho(self, wanted_chirho: WantedConstraintsChirho) {
        let ctxt_chirho = ReportCtxtChirho {
            encl_chirho: Vec::new(),
            type_errors_chirho: true,
            expr_holes_chirho: true,
            type_holes_chirho: !self.xopt_chirho(ExtensionChirho::PartialTypeSignaturesChirho),
            out_of_scope_holes_chirho: true,
            suppress_chirho: false,
            binds_chirho: EvBindsVarChirho::new_co_chirho(),
        };
        self.report_top_chirho(ctxt_chirho, wanted_chirho);
    }

    /// `report_unsolved`.
    fn report_top_chirho(
        self,
        ctxt_chirho: ReportCtxtChirho<'_>,
        mut wanted_chirho: WantedConstraintsChirho,
    ) {
        if wanted_chirho.is_empty_chirho() {
            return;
        }
        zonk_wc_chirho(&mut wanted_chirho);
        let ctxt_chirho = ReportCtxtChirho {
            suppress_chirho: wanted_chirho.is_insoluble_chirho(),
            ..ctxt_chirho
        };
        self.report_wanteds_chirho(&ctxt_chirho, self.level_chirho(), &wanted_chirho);
    }

    /// `reportImplic`.
    fn report_implication_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        implication_chirho: &ImplicationChirho,
    ) {
        let insoluble_chirho = implication_chirho.ic_status_chirho.is_insoluble_chirho();
        if matches!(
            implication_chirho.ic_info_chirho,
            SkolemInfoAnonChirho::BracketSkolChirho
        ) && !insoluble_chirho
        {
            // For quotations: unsolved constraints of one are of no interest.
            return;
        }
        if matches!(
            implication_chirho.ic_status_chirho,
            ImplicStatusChirho::IcBadTelescopeChirho
        ) {
            // `reportBadTelescope`.
            let report_chirho = SolverReportChirho::BadTelescopeChirho(
                implication_chirho.ic_info_chirho,
                implication_chirho.ic_skols_chirho.clone(),
            );
            self.report_solver_chirho(&implication_chirho.ic_env_chirho, true, report_chirho);
        }
        // `maybeSwitchOffDefer`: there is no place for a deferred error.
        let no_place_chirho = implication_chirho.ic_binds_chirho.is_co_chirho();
        let mut encl_chirho = vec![implication_chirho];
        encl_chirho.extend(&ctxt_chirho.encl_chirho);
        let inner_chirho = ReportCtxtChirho {
            encl_chirho,
            type_errors_chirho: ctxt_chirho.type_errors_chirho || no_place_chirho,
            expr_holes_chirho: ctxt_chirho.expr_holes_chirho || no_place_chirho,
            type_holes_chirho: ctxt_chirho.type_holes_chirho,
            out_of_scope_holes_chirho: ctxt_chirho.out_of_scope_holes_chirho || no_place_chirho,
            suppress_chirho: insoluble_chirho || ctxt_chirho.suppress_chirho,
            binds_chirho: implication_chirho.ic_binds_chirho.clone(),
        };
        self.report_wanteds_chirho(
            &inner_chirho,
            implication_chirho.ic_tclvl_chirho,
            &implication_chirho.ic_wanted_chirho,
        );
        self.warn_redundant_constraints_chirho(implication_chirho);
    }

    /// `warnRedundantConstraints`, of `-Wredundant-constraints`.
    fn warn_redundant_constraints_chirho(self, implication_chirho: &ImplicationChirho) {
        let ImplicStatusChirho::IcSolvedChirho { ics_dead_chirho } =
            &implication_chirho.ic_status_chirho
        else {
            return;
        };
        if ics_dead_chirho.is_empty() {
            return;
        }
        let mut env_chirho = implication_chirho.ic_env_chirho.clone();
        if let SkolemInfoAnonChirho::SigSkolChirho(
            UserTypeCtxtChirho::FunSigCtxtChirho(
                _,
                ReportRedundantConstraintsChirho::WantRrcChirho(span_chirho),
            )
            | UserTypeCtxtChirho::ExprSigCtxtChirho(ReportRedundantConstraintsChirho::WantRrcChirho(
                span_chirho,
            )),
            ..,
        ) = implication_chirho.ic_info_chirho
        {
            env_chirho.ctl_loc_chirho = *span_chirho;
        }
        let theta_chirho = ics_dead_chirho
            .iter()
            .map(|given_chirho| given_chirho.type_chirho())
            .collect();
        self.report_at_chirho(
            &env_chirho,
            false,
            TcRnMessageChirho::RedundantConstraintsChirho(
                theta_chirho,
                implication_chirho.ic_info_chirho,
            ),
        );
    }

    /// `reportWanteds`, after Note [Suppressing confusing errors].
    fn report_wanteds_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        level_chirho: TcLevelChirho,
        wanted_chirho: &WantedConstraintsChirho,
    ) {
        if wanted_chirho.is_empty_chirho() {
            return;
        }
        let simples_chirho = &wanted_chirho.wc_simple_chirho;
        let mut items_chirho: Vec<ErrorItemChirho> = simples_chirho
            .iter()
            .filter_map(ErrorItemChirho::new_chirho)
            .collect();
        if !self.has_errors_chirho()
            && !simples_chirho.iter().any(ignores_chirho)
            && items_chirho
                .iter()
                .all(|item_chirho| item_chirho.ei_suppress_chirho)
        {
            // Something has to be reported: Note [Wanteds rewrite Wanteds] of `Constraint`.
            for item_chirho in &mut items_chirho {
                item_chirho.ei_suppress_chirho = false;
            }
        }
        let holes_chirho = || {
            wanted_chirho
                .wc_errors_chirho
                .iter()
                .filter_map(|error_chirho| match error_chirho {
                    DelayedErrorChirho::DeHoleChirho(hole_chirho) => Some(hole_chirho),
                    _ => None,
                })
        };
        // What is not in scope is reported even if there are other errors.
        let mut some_out_of_scope_chirho = false;
        for hole_chirho in holes_chirho().filter(|hole_chirho| hole_chirho.is_out_of_scope_chirho())
        {
            some_out_of_scope_chirho |= self.report_hole_chirho(ctxt_chirho, hole_chirho);
        }
        for hole_chirho in
            holes_chirho().filter(|hole_chirho| !hole_chirho.is_out_of_scope_chirho())
        {
            self.report_hole_chirho(ctxt_chirho, hole_chirho);
        }
        self.report_not_concrete_chirho(&wanted_chirho.wc_errors_chirho);
        if simples_chirho.is_empty() {
            for error_chirho in &wanted_chirho.wc_errors_chirho {
                if let DelayedErrorChirho::DeMultiplicityChirho(_, loc_chirho) = error_chirho {
                    let report_chirho = SolverReportChirho::MultiplicityCoercionsNotSupportedChirho;
                    self.report_solver_chirho(&loc_chirho.ctl_env_chirho, true, report_chirho);
                }
            }
        }
        let for_insolubles_chirho = ReportCtxtChirho {
            suppress_chirho: some_out_of_scope_chirho,
            ..ctxt_chirho.clone()
        };
        let (suppressed_chirho, reportable_chirho): (Vec<_>, Vec<_>) =
            items_chirho.into_iter().partition(is_suppressed_chirho);
        let nothing_reportable_chirho = reportable_chirho.is_empty();

        let mut now_chirho = for_insolubles_chirho.clone();
        let rest_chirho =
            self.try_equality_steps_chirho(&mut now_chirho, level_chirho, reportable_chirho);
        now_chirho.suppress_chirho |= ctxt_chirho.suppress_chirho;
        let rest_chirho = self.try_steps_chirho(
            &mut now_chirho,
            level_chirho,
            OTHER_STEPS_CHIRHO,
            rest_chirho,
        );
        debug_assert!(rest_chirho.is_empty(), "not reported: {rest_chirho:?}");
        for implication_chirho in &wanted_chirho.wc_impl_chirho {
            self.report_implication_chirho(&now_chirho, implication_chirho);
        }
        if nothing_reportable_chirho {
            // Note [Suppressing confusing errors], the last point: better these than none.
            let mut now_chirho = for_insolubles_chirho;
            let rest_chirho =
                self.try_equality_steps_chirho(&mut now_chirho, level_chirho, suppressed_chirho);
            let rest_chirho = self.try_steps_chirho(
                &mut now_chirho,
                level_chirho,
                OTHER_STEPS_CHIRHO,
                rest_chirho,
            );
            debug_assert!(rest_chirho.is_empty(), "not reported: {rest_chirho:?}");
        }
    }

    /// `report1`.
    fn try_equality_steps_chirho(
        self,
        ctxt_chirho: &mut ReportCtxtChirho<'_>,
        level_chirho: TcLevelChirho,
        items_chirho: Vec<ErrorItemChirho>,
    ) -> Vec<ErrorItemChirho> {
        let lifting_chirho = [step_chirho(
            |_, item_chirho, _| {
                matches!(
                    &**item_chirho.origin_chirho(),
                    CtOriginChirho::ImplicitLiftOriginChirho(..)
                )
            },
            true,
            report_implicit_lifting_chirho,
        )];
        // `given_eq_spec`: only a match on a constructor makes code that cannot be reached.
        let inaccessible_chirho = ctxt_chirho.encl_chirho.iter().any(|implication_chirho| {
            matches!(
                implication_chirho.ic_info_chirho,
                SkolemInfoAnonChirho::PatSkolChirho(..)
            ) && implication_chirho.ic_given_eqs_chirho != HasGivenEqsChirho::NoGivenEqsChirho
                && implication_chirho.ic_warn_inaccessible_chirho
        });
        let givens_chirho = [if inaccessible_chirho {
            step_chirho(is_given_eq_chirho, true, report_inaccessible_chirho)
        } else {
            step_chirho(is_given_eq_chirho, false, |_, _, _| false)
        }];
        let items_chirho =
            self.try_steps_chirho(ctxt_chirho, level_chirho, &lifting_chirho, items_chirho);
        let items_chirho =
            self.try_steps_chirho(ctxt_chirho, level_chirho, &givens_chirho, items_chirho);
        self.try_steps_chirho(
            ctxt_chirho,
            level_chirho,
            EQUALITY_STEPS_CHIRHO,
            items_chirho,
        )
    }

    /// `tryReporters`: the constraints that the program shows come first at every step.
    fn try_steps_chirho(
        self,
        ctxt_chirho: &mut ReportCtxtChirho<'_>,
        level_chirho: TcLevelChirho,
        steps_chirho: &[ReporterSpecChirho],
        items_chirho: Vec<ErrorItemChirho>,
    ) -> Vec<ErrorItemChirho> {
        let (mut visible_chirho, mut invisible_chirho): (Vec<_>, Vec<_>) = items_chirho
            .into_iter()
            .partition(|item_chirho| item_chirho.origin_chirho().is_visible_chirho());
        for step_chirho in steps_chirho {
            for items_chirho in [&mut visible_chirho, &mut invisible_chirho] {
                // `tryReporter`.
                let (now_chirho, later_chirho): (Vec<_>, Vec<_>) = std::mem::take(items_chirho)
                    .into_iter()
                    .partition(|item_chirho| {
                        (step_chirho.keep_chirho)(
                            level_chirho,
                            item_chirho,
                            &classify_pred_type_chirho(item_chirho.ei_pred_chirho),
                        )
                    });
                *items_chirho = later_chirho;
                if now_chirho.is_empty() {
                    continue;
                }
                let errors_chirho = (step_chirho.reporter_chirho)(self, ctxt_chirho, &now_chirho);
                ctxt_chirho.suppress_chirho |= errors_chirho && step_chirho.suppress_after_chirho;
            }
        }
        visible_chirho.append(&mut invisible_chirho);
        visible_chirho
    }

    /// `mkGroupReporter`: one error for each place.
    fn report_by_place_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        items_chirho: &[ErrorItemChirho],
        explain_chirho: ExplainChirho,
    ) -> bool {
        let mut sorted_chirho = items_chirho.to_vec();
        sorted_chirho.sort_by_key(start_chirho);
        let groups_chirho: Vec<Vec<ErrorItemChirho>> = sorted_chirho
            .chunk_by(|first_chirho, second_chirho| {
                start_chirho(first_chirho) == start_chirho(second_chirho)
            })
            .map(<[ErrorItemChirho]>::to_vec)
            .collect();
        self.report_groups_chirho(ctxt_chirho, &groups_chirho, explain_chirho)
    }

    fn report_groups_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        groups_chirho: &[Vec<ErrorItemChirho>],
        explain_chirho: ExplainChirho,
    ) -> bool {
        groups_chirho
            .iter()
            .fold(false, |errors_chirho, items_chirho| {
                let report_chirho = explain_chirho(self, ctxt_chirho, items_chirho);
                self.report_group_chirho(ctxt_chirho, items_chirho, report_chirho) || errors_chirho
            })
    }

    /// `reportGroup`: `maybeReportError`, and the bindings that put the error off.
    fn report_group_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        items_chirho: &[ErrorItemChirho],
        report_chirho: SolverReportChirho,
    ) -> bool {
        let is_error_chirho = ctxt_chirho.type_errors_chirho
            || items_chirho
                .iter()
                .any(|item_chirho| cannot_be_deferred_chirho(item_chirho.origin_chirho()));
        let reports_chirho = !ctxt_chirho.suppress_chirho
            && !items_chirho
                .iter()
                .all(|item_chirho| item_chirho.ei_suppress_chirho);
        if reports_chirho {
            self.report_solver_chirho(
                &items_chirho[0].ei_loc_chirho.ctl_env_chirho,
                is_error_chirho,
                report_chirho.clone(),
            );
        }
        let message_chirho = TcRnMessageChirho::SolverReportChirho(Box::new(report_chirho));
        for item_chirho in items_chirho {
            self.add_deferred_binding_chirho(ctxt_chirho, item_chirho, message_chirho.clone());
        }
        reports_chirho && is_error_chirho
    }

    /// `mkHoleError`; says whether the hole is an error. The warnings are
    /// `-Wtyped-holes`, `-Wpartial-type-signatures` and
    /// `-Wdeferred-out-of-scope-variables`.
    fn report_hole_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        hole_chirho: &HoleChirho,
    ) -> bool {
        let is_expr_chirho = matches!(
            hole_chirho.hole_sort_chirho,
            HoleSortChirho::ExprHoleChirho(_)
        );
        let out_of_scope_chirho = hole_chirho.is_out_of_scope_chirho();
        let is_error_chirho = if out_of_scope_chirho {
            ctxt_chirho.out_of_scope_holes_chirho
        } else if is_expr_chirho {
            ctxt_chirho.expr_holes_chirho
        } else {
            ctxt_chirho.type_holes_chirho
        };
        let message_chirho = TcRnMessageChirho::SolverReportChirho(Box::new(
            SolverReportChirho::ReportHoleErrorChirho(hole_chirho.clone()),
        ));
        // `maybeAddDeferredBindings`.
        if let HoleSortChirho::ExprHoleChirho(place_chirho) = &hole_chirho.hole_sort_chirho
            && ctxt_chirho.defers_something_chirho()
        {
            let term_chirho = error_term_chirho(
                &hole_chirho.hole_loc_chirho.ctl_env_chirho,
                hole_chirho.hole_ty_chirho,
                message_chirho.clone(),
            );
            *place_chirho.borrow_mut() = Some(term_chirho.into());
        }
        let mut env_chirho = hole_chirho.hole_loc_chirho.ctl_env_chirho.clone();
        if out_of_scope_chirho {
            env_chirho.ctl_ctxt_chirho = ErrCtxtsChirho::default();
        }
        self.report_at_chirho(&env_chirho, is_error_chirho, message_chirho);
        is_error_chirho
    }

    /// `reportNotConcreteErrs`: one error for all of them.
    fn report_not_concrete_chirho(self, errors_chirho: &[DelayedErrorChirho]) {
        let mut found_chirho = errors_chirho
            .iter()
            .filter_map(|error_chirho| match error_chirho {
                DelayedErrorChirho::DeNotConcreteChirho {
                    nce_loc_chirho,
                    nce_frr_origin_chirho,
                } => Some((nce_loc_chirho, *nce_frr_origin_chirho)),
                _ => None,
            });
        let Some((loc_chirho, first_chirho)) = found_chirho.next() else {
            return;
        };
        let infos_chirho = std::iter::once(first_chirho)
            .chain(found_chirho.map(|(_, origin_chirho)| origin_chirho))
            .map(|frr_info_origin_chirho| FrrInfoChirho {
                frr_info_origin_chirho,
                frr_info_not_concrete_chirho: None,
                frr_info_other_origin_chirho: None,
            })
            .collect();
        self.report_solver_chirho(
            &loc_chirho.ctl_env_chirho,
            true,
            SolverReportChirho::FixedRuntimeRepErrorChirho(infos_chirho),
        );
    }

    fn report_solver_chirho(
        self,
        env_chirho: &CtLocEnvChirho,
        is_error_chirho: bool,
        report_chirho: SolverReportChirho,
    ) {
        self.report_at_chirho(
            env_chirho,
            is_error_chirho,
            TcRnMessageChirho::SolverReportChirho(Box::new(report_chirho)),
        );
    }

    /// `mkErrorReport` and `reportDiagnostic`.
    fn report_at_chirho(
        self,
        env_chirho: &CtLocEnvChirho,
        is_error_chirho: bool,
        diagnostic_chirho: TcRnMessageChirho,
    ) {
        self.report_chirho(TcMessageChirho {
            span_chirho: env_chirho.ctl_loc_chirho,
            ctxt_chirho: env_chirho.ctl_ctxt_chirho.clone(),
            is_error_chirho,
            diagnostic_chirho,
        });
    }

    /// `addDeferredBinding`: the program fails with the message where it needs the evidence.
    fn add_deferred_binding_chirho(
        self,
        ctxt_chirho: &ReportCtxtChirho<'_>,
        item_chirho: &ErrorItemChirho,
        message_chirho: TcRnMessageChirho,
    ) {
        let Some(dest_chirho) = item_chirho
            .ei_evdest_chirho
            .filter(|_| ctxt_chirho.defers_something_chirho())
        else {
            return;
        };
        let term_chirho = error_term_chirho(
            &item_chirho.ei_loc_chirho.ctl_env_chirho,
            item_chirho.ei_pred_chirho,
            message_chirho,
        );
        let var_chirho = match dest_chirho {
            TcEvDestChirho::EvVarDestChirho(var_chirho) => var_chirho,
            TcEvDestChirho::HoleDestChirho(hole_chirho) => {
                let var_chirho = hole_chirho.co_var_chirho();
                hole_chirho.fill_chirho(CoercionChirho::co_var_chirho(var_chirho));
                var_chirho
            }
        };
        ctxt_chirho
            .binds_chirho
            .add_bind_chirho(EvBindChirho::wanted_chirho(
                var_chirho,
                false,
                term_chirho.into(),
            ));
    }
}

/// `mkImplicitLiftingReporter`.
fn report_implicit_lifting_chirho(
    tc_chirho: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> bool {
    for item_chirho in items_chirho {
        let CtOriginChirho::ImplicitLiftOriginChirho(name_chirho) = &**item_chirho.origin_chirho()
        else {
            unreachable!("{item_chirho:?} is no implicit lifting");
        };
        let message_chirho = TcRnMessageChirho::BadlyLevelledChirho(*name_chirho);
        tc_chirho.report_at_chirho(
            &item_chirho.ei_loc_chirho.ctl_env_chirho,
            ctxt_chirho.type_errors_chirho,
            message_chirho.clone(),
        );
        tc_chirho.add_deferred_binding_chirho(ctxt_chirho, item_chirho, message_chirho);
    }
    ctxt_chirho.type_errors_chirho
}

/// `mkGivenErrorReporter`, of `-Winaccessible-code`.
fn report_inaccessible_chirho(
    tc_chirho: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> bool {
    let implication_chirho = ctxt_chirho.encl_chirho[0];
    let report_chirho = explain_equality_chirho(tc_chirho, ctxt_chirho, &items_chirho[..1]);
    tc_chirho.report_at_chirho(
        &implication_chirho.ic_env_chirho,
        false,
        TcRnMessageChirho::InaccessibleCodeChirho(
            UserGivenChirho::from(implication_chirho),
            Box::new(report_chirho),
        ),
    );
    false
}

/// `mkUserTypeErrorReporter`.
fn report_user_type_errors_chirho(
    tc_chirho: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> bool {
    items_chirho
        .iter()
        .fold(false, |errors_chirho, item_chirho| {
            let report_chirho = match get_user_type_error_msg_chirho(item_chirho.ei_pred_chirho) {
                Some(message_chirho) => SolverReportChirho::UserTypeErrorChirho(message_chirho),
                None => SolverReportChirho::UnsatisfiableErrorChirho(
                    is_unsatisfiable_ct_maybe_chirho(item_chirho.ei_pred_chirho)
                        .expect("the constraint has a custom error"),
                ),
            };
            tc_chirho.report_group_chirho(
                ctxt_chirho,
                std::slice::from_ref(item_chirho),
                report_chirho,
            ) || errors_chirho
        })
}

/// `mkSkolReporter`: one error for each skolem and each place.
fn report_by_skolem_chirho(
    tc_chirho: TcMChirho<'_>,
    ctxt_chirho: &ReportCtxtChirho<'_>,
    items_chirho: &[ErrorItemChirho],
) -> bool {
    let mut groups_chirho: Vec<Vec<ErrorItemChirho>> = Vec::new();
    for item_chirho in items_chirho {
        let belongs_chirho = |group_chirho: &&mut Vec<ErrorItemChirho>| {
            start_chirho(&group_chirho[0]) == start_chirho(item_chirho)
                || eq_lhs_type_chirho(&group_chirho[0], item_chirho)
        };
        match groups_chirho.iter_mut().find(belongs_chirho) {
            Some(group_chirho) => group_chirho.push(item_chirho.clone()),
            None => groups_chirho.push(vec![item_chirho.clone()]),
        }
    }
    tc_chirho.report_groups_chirho(ctxt_chirho, &groups_chirho, explain_equality_chirho)
}

impl ReportCtxtChirho<'_> {
    /// `deferringAnyBindings`.
    fn defers_something_chirho(&self) -> bool {
        !(self.type_errors_chirho && self.expr_holes_chirho && self.out_of_scope_holes_chirho)
    }
}

/// `mkErrorTerm`.
fn error_term_chirho(
    env_chirho: &CtLocEnvChirho,
    ty_chirho: TypeChirho,
    diagnostic_chirho: TcRnMessageChirho,
) -> EvExprChirho {
    let message_chirho = TcMessageChirho {
        span_chirho: env_chirho.ctl_loc_chirho,
        ctxt_chirho: env_chirho.ctl_ctxt_chirho.clone(),
        is_error_chirho: true,
        diagnostic_chirho,
    };
    EvExprChirho::DelayedErrorChirho(ty_chirho, Rc::new(message_chirho))
}

/// `nonDeferrableOrigin`.
fn cannot_be_deferred_chirho(origin_chirho: &CtOriginChirho) -> bool {
    matches!(
        origin_chirho,
        CtOriginChirho::NonLinearPatternOriginChirho(..)
            | CtOriginChirho::OmittedFieldOriginChirho(..)
            | CtOriginChirho::UsageEnvironmentOfChirho(..)
            | CtOriginChirho::FRROriginChirho(..)
    )
}

/// `suppressItem`: superclasses and functional dependencies of wanted constraints are only
/// there to learn something from.
fn is_suppressed_chirho(item_chirho: &ErrorItemChirho) -> bool {
    item_chirho.ei_flavour_chirho == CtFlavourChirho::WantedChirho
        && (item_chirho.origin_chirho().is_wanted_superclass_chirho()
            || item_chirho
                .origin_chirho()
                .is_wanted_wanted_fun_dep_chirho())
}

/// `isSkolemTy`.
fn is_skolem_ty_chirho(level_chirho: TcLevelChirho, ty_chirho: TypeChirho) -> bool {
    get_ty_var_maybe_chirho(ty_chirho).is_some_and(|var_chirho| {
        var_chirho.is_skolem_ty_var_chirho()
            || (var_chirho.is_ty_var_ty_var_chirho()
                && var_chirho.is_touchable_at_chirho(level_chirho))
    })
}

/// `eq_lhs_type`.
fn eq_lhs_type_chirho(first_chirho: &ErrorItemChirho, second_chirho: &ErrorItemChirho) -> bool {
    match (
        classify_pred_type_chirho(first_chirho.ei_pred_chirho),
        classify_pred_type_chirho(second_chirho.ei_pred_chirho),
    ) {
        (
            PredChirho::EqPredChirho(rel1_chirho, left1_chirho, _),
            PredChirho::EqPredChirho(rel2_chirho, left2_chirho, _),
        ) => rel1_chirho == rel2_chirho && eq_type_chirho(left1_chirho, left2_chirho),
        _ => false,
    }
}

/// `cmp_loc`.
fn start_chirho(item_chirho: &ErrorItemChirho) -> impl Ord + use<> {
    let span_chirho = item_chirho.ei_loc_chirho.span_chirho();
    (span_chirho.file_id_chirho(), span_chirho.start_chirho())
}

/// `fixedRuntimeRepOrigin_maybe`.
pub(super) fn frr_info_chirho(item_chirho: &ErrorItemChirho) -> Option<FrrInfoChirho> {
    let origin_chirho = item_chirho.origin_chirho();
    if let CtOriginChirho::FRROriginChirho(frr_info_origin_chirho) = &**origin_chirho {
        return Some(FrrInfoChirho {
            frr_info_origin_chirho,
            frr_info_not_concrete_chirho: None,
            frr_info_other_origin_chirho: None,
        });
    }
    let (left_chirho, right_chirho) =
        nominal_chirho(&classify_pred_type_chirho(item_chirho.ei_pred_chirho))?;
    let concrete_chirho = |ty_chirho: TypeChirho, other_chirho: TypeChirho| {
        let var_chirho = get_ty_var_maybe_chirho(ty_chirho)?;
        Some(FrrInfoChirho {
            frr_info_origin_chirho: var_chirho.concrete_origin_chirho()?,
            frr_info_not_concrete_chirho: Some((var_chirho, other_chirho)),
            frr_info_other_origin_chirho: Some(Rc::clone(origin_chirho)),
        })
    };
    concrete_chirho(left_chirho, right_chirho)
        .or_else(|| concrete_chirho(right_chirho, left_chirho))
}
