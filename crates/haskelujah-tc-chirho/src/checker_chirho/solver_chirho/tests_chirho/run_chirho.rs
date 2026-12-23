// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Runs a case as `SolverOracleChirho.hs` does.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;

use haskelujah_flags_chirho::extension_chirho::ExtensionSetChirho;
use haskelujah_span_chirho::{ByteOffsetChirho, SpanChirho};
use haskelujah_syntax_chirho::hs_chirho::{HsMatchContextChirho, NameChirho, OccNameChirho};

use super::declare_chirho::{WorldChirho, with_checker_chirho};
use super::elaborate_chirho::{ScopeChirho, elaborate_chirho};
use super::read_chirho::{CaseChirho, ItemChirho};
use super::show_chirho::{BindingsChirho, show_evidence_chirho, show_type_chirho};
use crate::checker_chirho::constraint_chirho::{
    CtOriginChirho, EvTermChirho, ExpectedFunTyOriginChirho, FixedRuntimeRepContextChirho,
    TcEvBindsChirho,
};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::solver_chirho::{InferModeChirho, TcIdSigInstChirho};
use crate::checker_chirho::things_chirho::builtin_chirho::ty_con_ty_chirho;
use crate::checker_chirho::things_chirho::builtin_chirho::{
    constraint_kind_chirho, lifted_type_kind_chirho,
};
use crate::checker_chirho::things_chirho::{ConLikeChirho, TyConKeyChirho, ty_con_chirho};
use crate::checker_chirho::types_chirho::tc_split_phi_ty_chirho;
use crate::checker_chirho::types_chirho::{
    KindChirho, ReportRedundantConstraintsChirho, SkolemInfoAnonChirho, SkolemInfoChirho,
    TyVarChirho, TypeChirho, UserTypeCtxtChirho, mk_inf_for_all_tys_chirho,
    mk_invis_fun_tys_chirho, mk_ty_var_ty_chirho,
};
use crate::checker_chirho::utils_chirho::{ExpPatTypeChirho, ExpTypeChirho};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;

/// What to print once the case is over.
#[allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]
enum ShownChirho {
    SolvedChirho(String, TyVarChirho),
    EvidenceChirho(EvTermChirho),
    InferredChirho(TypeChirho),
    /// What a function is given and what it gives.
    FunctionChirho(Vec<TypeChirho>, TypeChirho),
    FoundChirho(TypeChirho),
}

struct RunnerChirho<'w> {
    world_chirho: &'w WorldChirho,
    shown_chirho: RefCell<Vec<ShownChirho>>,
    /// The evidence of the implications and of the bindings.
    evidence_chirho: RefCell<Vec<TcEvBindsChirho>>,
}

fn at_chirho(item_chirho: &ItemChirho<'_>) -> SpanChirho {
    let line_chirho = ByteOffsetChirho::from_usize_chirho(item_chirho.place_chirho);
    SpanChirho::new_chirho(
        SpanChirho::DUMMY_CHIRHO.file_id_chirho(),
        line_chirho,
        line_chirho,
    )
}

pub fn run_chirho(
    world_chirho: &WorldChirho,
    always_chirho: &[&str],
    case_chirho: &CaseChirho<'_>,
) -> Vec<String> {
    let words_chirho = always_chirho
        .iter()
        .chain(&case_chirho.flags_chirho)
        .copied();
    let extensions_chirho = ExtensionSetChirho::from_words_chirho(words_chirho);
    let is_set_chirho = |flag_chirho: &str| case_chirho.flags_chirho.contains(&flag_chirho);
    let defers_chirho = is_set_chirho("-fdefer-type-errors");
    let number_chirho = |flag_chirho: &str, default: u32| {
        case_chirho
            .flags_chirho
            .iter()
            .find_map(|word_chirho| word_chirho.strip_prefix(flag_chirho)?.strip_prefix('='))
            .map_or(default, |digits_chirho| {
                digits_chirho.parse().expect("a number")
            })
    };
    let runner_chirho = RunnerChirho {
        world_chirho,
        shown_chirho: RefCell::default(),
        evidence_chirho: RefCell::default(),
    };
    let (result_chirho, messages_chirho) = with_checker_chirho(
        world_chirho,
        extensions_chirho,
        |top_chirho| {
            top_chirho.defer_type_errors_chirho = defers_chirho;
            top_chirho.defer_typed_holes_chirho = defers_chirho;
            top_chirho.defer_out_of_scope_chirho = defers_chirho;
            top_chirho.solve_constant_dicts_chirho = is_set_chirho("-fsolve-constant-dicts");
            top_chirho.givens_fuel_chirho =
                number_chirho("-fgivens-expansion-fuel", top_chirho.givens_fuel_chirho);
            top_chirho.reduction_depth_chirho =
                number_chirho("-freduction-depth", top_chirho.reduction_depth_chirho);
            top_chirho.solver_iterations_chirho = number_chirho(
                "-fconstraint-solver-iterations",
                top_chirho.solver_iterations_chirho,
            );
        },
        |tc_chirho| {
            let ((), wanted_chirho) = tc_chirho.capture_top_constraints_chirho(|tc_chirho| {
                runner_chirho
                    .block_chirho(tc_chirho, Vec::new(), &case_chirho.items_chirho)
                    .map(drop)
            })?;
            tc_chirho.simplify_top_chirho(wanted_chirho)
        },
    );
    let mut lines_chirho = Vec::new();
    if let Ok(binds_chirho) = result_chirho {
        let mut evidence_chirho = runner_chirho.evidence_chirho.into_inner();
        evidence_chirho.push(TcEvBindsChirho::EvBindsChirho(binds_chirho.into()));
        let bindings_chirho = BindingsChirho::new_chirho(&evidence_chirho);
        lines_chirho.extend(runner_chirho.shown_chirho.into_inner().into_iter().map(
            |shown_chirho| match shown_chirho {
                ShownChirho::SolvedChirho(name_chirho, var_chirho) => format!(
                    "{name_chirho} := {}",
                    show_type_chirho(mk_ty_var_ty_chirho(var_chirho))
                ),
                ShownChirho::EvidenceChirho(term_chirho) => format!(
                    "evidence {}",
                    show_evidence_chirho(&bindings_chirho, &term_chirho)
                ),
                ShownChirho::InferredChirho(ty_chirho) => {
                    format!("inferred {}", show_type_chirho(ty_chirho))
                }
                ShownChirho::FunctionChirho(arguments_chirho, result_chirho) => {
                    let arguments_chirho: Vec<String> =
                        arguments_chirho.into_iter().map(show_type_chirho).collect();
                    format!(
                        "arguments [{}] result {}",
                        arguments_chirho.join(", "),
                        show_type_chirho(result_chirho)
                    )
                }
                ShownChirho::FoundChirho(ty_chirho) => {
                    format!("found {}", show_type_chirho(ty_chirho))
                }
            },
        ));
    }
    if std::env::var_os("SOLVER_CASE_CHIRHO").is_some() {
        for message_chirho in messages_chirho.iter_chirho() {
            eprintln!("{:?}", message_chirho.diagnostic_chirho);
        }
    }
    let first_chirho = case_chirho
        .items_chirho
        .first()
        .map_or(0, |item_chirho| item_chirho.place_chirho);
    let mut diagnostics_chirho: Vec<(usize, &str, String)> = messages_chirho
        .iter_chirho()
        .filter_map(|message_chirho| {
            let kind_chirho = if message_chirho.is_error_chirho {
                "error"
            } else {
                "warning"
            };
            let code_chirho = message_chirho.diagnostic_chirho.code_chirho()?;
            // `-Wmonomorphism-restriction` and `-Wdefaulted-exception-context` are off.
            (![55524, 46235].contains(&code_chirho)).then(|| {
                let line_chirho =
                    message_chirho.span_chirho.start_chirho().as_usize_chirho() + 1 - first_chirho;
                (line_chirho, kind_chirho, format!("GHC-{code_chirho:05}"))
            })
        })
        .collect();
    diagnostics_chirho.sort();
    diagnostics_chirho.dedup();
    lines_chirho.extend(diagnostics_chirho.into_iter().map(
        |(line_chirho, kind_chirho, code_chirho)| {
            format!("{kind_chirho} {code_chirho} at {line_chirho}")
        },
    ));
    lines_chirho
}

fn plain_name_chirho() -> NameChirho {
    NameChirho::internal_chirho(OccNameChirho::var_chirho("it"), SpanChirho::DUMMY_CHIRHO)
}

impl RunnerChirho<'_> {
    /// The items, and the scope after them.
    fn block_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        mut scope_chirho: ScopeChirho,
        items_chirho: &[ItemChirho<'_>],
    ) -> TcResultChirho<ScopeChirho> {
        for item_chirho in items_chirho {
            tc_chirho.set_src_span_chirho(at_chirho(item_chirho), |tc_chirho| {
                self.item_chirho(tc_chirho, &mut scope_chirho, item_chirho)
            })?;
        }
        Ok(scope_chirho)
    }

    fn ty_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        scope_chirho: &ScopeChirho,
        text_chirho: &str,
        kind_chirho: Option<KindChirho>,
    ) -> TcResultChirho<TypeChirho> {
        elaborate_chirho(
            tc_chirho,
            &self.world_chirho.names_chirho,
            scope_chirho,
            text_chirho,
            kind_chirho,
        )
    }

    fn item_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        scope_chirho: &mut ScopeChirho,
        item_chirho: &ItemChirho<'_>,
    ) -> TcResultChirho<()> {
        let (word_chirho, rest_chirho) = item_chirho
            .text_chirho
            .split_once(' ')
            .expect("a word and what it is about");
        let both_chirho = |separator_chirho: &str| -> TcResultChirho<(TypeChirho, TypeChirho)> {
            let (left_chirho, right_chirho) =
                rest_chirho.split_once(separator_chirho).expect("two types");
            Ok((
                self.ty_chirho(tc_chirho, scope_chirho, left_chirho, None)?,
                self.ty_chirho(tc_chirho, scope_chirho, right_chirho, None)?,
            ))
        };
        match word_chirho {
            "exists" => {
                let (name_chirho, kind_chirho) = match rest_chirho.split_once("::") {
                    Some((name_chirho, kind_chirho)) => (
                        name_chirho.trim(),
                        self.ty_chirho(tc_chirho, scope_chirho, kind_chirho, None)?,
                    ),
                    None => (rest_chirho.trim(), lifted_type_kind_chirho()),
                };
                let var_chirho = tc_chirho.new_flexi_ty_var_chirho(kind_chirho);
                self.shown_chirho
                    .borrow_mut()
                    .push(ShownChirho::SolvedChirho(
                        name_chirho.to_owned(),
                        var_chirho,
                    ));
                scope_chirho.push((name_chirho.to_owned(), var_chirho));
            }
            "want" => {
                let pred_chirho = self.ty_chirho(
                    tc_chirho,
                    scope_chirho,
                    rest_chirho,
                    Some(constraint_kind_chirho()),
                )?;
                let term_chirho =
                    tc_chirho.emit_wanted_chirho(CtOriginChirho::ExprSigOriginChirho, pred_chirho);
                self.shown_chirho
                    .borrow_mut()
                    .push(ShownChirho::EvidenceChirho(term_chirho));
            }
            "skolem" => self.under_chirho(
                tc_chirho,
                scope_chirho,
                item_chirho,
                rest_chirho,
                |sigma_chirho| {
                    signature_chirho(ReportRedundantConstraintsChirho::NoRrcChirho, sigma_chirho)
                },
            )?,
            "signature" => self.under_chirho(
                tc_chirho,
                scope_chirho,
                item_chirho,
                rest_chirho,
                |sigma_chirho| {
                    signature_chirho(
                        ReportRedundantConstraintsChirho::WantRrcChirho(at_chirho(item_chirho)),
                        sigma_chirho,
                    )
                },
            )?,
            "match" => {
                self.under_chirho(tc_chirho, scope_chirho, item_chirho, rest_chirho, |_| {
                    let just_chirho =
                        ty_con_chirho(TyConKeyChirho::MaybeKeyChirho).ty_con_data_cons_chirho()[1];
                    SkolemInfoAnonChirho::PatSkolChirho(
                        ConLikeChirho::RealDataConChirho(just_chirho),
                        HsMatchContextChirho::CaseAltChirho,
                    )
                })?
            }
            "unify" => {
                let (left_chirho, right_chirho) = both_chirho(" with ")?;
                tc_chirho.unify_type_chirho(None, left_chirho, right_chirho);
            }
            "sub" => {
                let (actual_chirho, expected_chirho) = both_chirho(" <= ")?;
                tc_chirho.tc_sub_type_sigma_chirho(
                    &CtOriginChirho::AppOriginChirho,
                    UserTypeCtxtChirho::GenSigCtxtChirho,
                    actual_chirho,
                    expected_chirho,
                )?;
            }
            "infer" => {
                let (mode_chirho, text_chirho) =
                    rest_chirho.split_once(' ').expect("a mode and a type");
                let mode_chirho = match mode_chirho {
                    "restricted" => InferModeChirho::ApplyMRChirho,
                    "eager" => InferModeChirho::EagerDefaultingChirho,
                    "general" => InferModeChirho::NoRestrictionsChirho,
                    _ => panic!("no such mode: {mode_chirho}"),
                };
                self.infer_chirho(
                    tc_chirho,
                    scope_chirho,
                    item_chirho,
                    (mode_chirho, text_chirho, None),
                )?;
            }
            "partial" | "extended" => {
                let is_extended_chirho = word_chirho == "extended";
                let mode_chirho = InferModeChirho::NoRestrictionsChirho;
                self.infer_chirho(
                    tc_chirho,
                    scope_chirho,
                    item_chirho,
                    (mode_chirho, rest_chirho, Some(is_extended_chirho)),
                )?;
            }
            "ambiguous" => {
                let sigma_chirho = self.ty_chirho(tc_chirho, scope_chirho, rest_chirho, None)?;
                let (_, wanted_chirho) = tc_chirho.capture_constraints_chirho(|tc_chirho| {
                    tc_chirho.tc_sub_type_ambiguity_chirho(
                        UserTypeCtxtChirho::GenSigCtxtChirho,
                        sigma_chirho,
                        sigma_chirho,
                    )
                })?;
                tc_chirho.simplify_ambiguity_check_chirho(wanted_chirho)?;
            }
            "fixed" => {
                let ty_chirho = self.ty_chirho(tc_chirho, scope_chirho, rest_chirho, None)?;
                tc_chirho.has_fixed_runtime_rep_chirho(
                    FixedRuntimeRepContextChirho::FRRBinderChirho(plain_name_chirho()),
                    ty_chirho,
                );
            }
            "rigid" => {
                let ty_chirho = self.ty_chirho(tc_chirho, scope_chirho, rest_chirho, None)?;
                tc_chirho.has_fixed_runtime_rep_syntactic_chirho(
                    FixedRuntimeRepContextChirho::FRRBinderChirho(plain_name_chirho()),
                    ty_chirho,
                );
            }
            "hole" => {
                let (name_chirho, text_chirho) =
                    rest_chirho.split_once(' ').expect("a name and a type");
                let ty_chirho = self.ty_chirho(tc_chirho, scope_chirho, text_chirho, None)?;
                tc_chirho
                    .emit_new_expr_hole_chirho(OccNameChirho::var_chirho(name_chirho), ty_chirho);
            }
            "apply" => {
                let (count_chirho, ty_chirho) =
                    self.counted_chirho(tc_chirho, scope_chirho, rest_chirho)?;
                let (_, arguments_chirho, result_chirho) = tc_chirho.match_actual_fun_tys_chirho(
                    herald_chirho(item_chirho),
                    &CtOriginChirho::AppOriginChirho,
                    count_chirho,
                    ty_chirho,
                );
                let arguments_chirho = arguments_chirho
                    .into_iter()
                    .map(|argument_chirho| argument_chirho.scaled_thing_chirho)
                    .collect();
                self.shown_chirho
                    .borrow_mut()
                    .push(ShownChirho::FunctionChirho(arguments_chirho, result_chirho));
            }
            "lambda" => match rest_chirho.strip_prefix('?') {
                Some(count_chirho) => {
                    let count_chirho = count_chirho.parse().expect("a number");
                    let ((), ty_chirho) = tc_chirho.run_infer_rho_chirho(|hole_chirho| {
                        self.lambda_chirho(tc_chirho, item_chirho, count_chirho, hole_chirho)
                    })?;
                    self.shown_chirho
                        .borrow_mut()
                        .push(ShownChirho::FoundChirho(ty_chirho));
                }
                None => {
                    let (count_chirho, ty_chirho) =
                        self.counted_chirho(tc_chirho, scope_chirho, rest_chirho)?;
                    self.lambda_chirho(
                        tc_chirho,
                        item_chirho,
                        count_chirho,
                        &ExpTypeChirho::CheckChirho(ty_chirho),
                    )?;
                }
            },
            _ => panic!("line {}: what is {word_chirho}", item_chirho.place_chirho),
        }
        Ok(())
    }

    fn under_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        scope_chirho: &ScopeChirho,
        item_chirho: &ItemChirho<'_>,
        text_chirho: &str,
        info_chirho: impl FnOnce(TypeChirho) -> SkolemInfoAnonChirho,
    ) -> TcResultChirho<()> {
        let sigma_chirho =
            self.ty_chirho(tc_chirho, scope_chirho, &format!("{text_chirho} ()"), None)?;
        let info_chirho = SkolemInfoChirho::new_chirho(info_chirho(sigma_chirho));
        let (_, named_chirho, givens_chirho, _) =
            tc_chirho.top_skolemise_chirho(info_chirho, sigma_chirho);
        let mut inner_chirho = scope_chirho.clone();
        let mut skolems_chirho = Vec::new();
        for (name_chirho, binder_chirho) in named_chirho {
            skolems_chirho.push(binder_chirho.var_chirho);
            inner_chirho.push((
                name_chirho
                    .occ_chirho()
                    .text_chirho
                    .text_chirho()
                    .to_owned(),
                binder_chirho.var_chirho,
            ));
        }
        let (binds_chirho, ()) = tc_chirho.check_constraints_chirho(
            info_chirho.anon_chirho(),
            &skolems_chirho,
            &givens_chirho,
            |tc_chirho| {
                self.block_chirho(tc_chirho, inner_chirho, &item_chirho.below_chirho)
                    .map(drop)
            },
        )?;
        self.evidence_chirho.borrow_mut().push(binds_chirho);
        Ok(())
    }

    /// A number and a type.
    fn counted_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        scope_chirho: &ScopeChirho,
        text_chirho: &str,
    ) -> TcResultChirho<(usize, TypeChirho)> {
        let (count_chirho, text_chirho) = text_chirho.split_once(' ').expect("a number and a type");
        Ok((
            count_chirho.parse().expect("a number"),
            self.ty_chirho(tc_chirho, scope_chirho, text_chirho, None)?,
        ))
    }

    /// What the binders and the body of a lambda are to be.
    fn lambda_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        item_chirho: &ItemChirho<'_>,
        count_chirho: usize,
        expected_chirho: &ExpTypeChirho,
    ) -> TcResultChirho<()> {
        let ctxt_chirho = UserTypeCtxtChirho::GenSigCtxtChirho;
        tc_chirho.match_expected_fun_tys_chirho(
            herald_chirho(item_chirho),
            ctxt_chirho,
            count_chirho,
            expected_chirho,
            |tc_chirho, binders_chirho, body_chirho| {
                let arguments_chirho = binders_chirho
                    .iter()
                    .map(|binder_chirho| match binder_chirho {
                        ExpPatTypeChirho::ExpFunPatTyChirho(_, argument_chirho) => {
                            tc_chirho.exp_type_to_type_chirho(argument_chirho)
                        }
                        ExpPatTypeChirho::ExpForAllPatTyChirho(binder_chirho) => {
                            mk_ty_var_ty_chirho(binder_chirho.var_chirho)
                        }
                    })
                    .collect();
                let result_chirho = tc_chirho.exp_type_to_type_chirho(body_chirho);
                self.shown_chirho
                    .borrow_mut()
                    .push(ShownChirho::FunctionChirho(arguments_chirho, result_chirho));
                Ok(())
            },
        )?;
        Ok(())
    }

    /// Infers the type of a binding. It may have a signature that says a part of its context,
    /// and perhaps leaves room for more.
    fn infer_chirho(
        &self,
        tc_chirho: TcMChirho<'_>,
        scope_chirho: &ScopeChirho,
        item_chirho: &ItemChirho<'_>,
        (mode_chirho, text_chirho, signature_chirho): (InferModeChirho, &str, Option<bool>),
    ) -> TcResultChirho<()> {
        let (level_chirho, wanted_chirho, sigma_chirho) =
            tc_chirho.push_level_and_capture_chirho(|tc_chirho| {
                let result_chirho = tc_chirho.new_open_flexi_ty_var_ty_chirho();
                let inner_chirho =
                    self.block_chirho(tc_chirho, scope_chirho.clone(), &item_chirho.below_chirho)?;
                let sigma_chirho = self.ty_chirho(tc_chirho, &inner_chirho, text_chirho, None)?;
                tc_chirho.unify_type_chirho(
                    None,
                    tc_split_phi_ty_chirho(sigma_chirho).1,
                    result_chirho,
                );
                Ok(sigma_chirho)
            })?;
        let (theta_chirho, ty_chirho) = tc_split_phi_ty_chirho(sigma_chirho);
        let signatures_chirho: Vec<TcIdSigInstChirho> = signature_chirho
            .map(|is_extended_chirho| TcIdSigInstChirho {
                sig_inst_skols_chirho: Vec::new(),
                sig_inst_theta_chirho: theta_chirho,
                sig_inst_tau_chirho: ty_chirho,
                sig_inst_wcs_chirho: Vec::new(),
                sig_inst_wcx_chirho: is_extended_chirho
                    .then(|| ty_con_ty_chirho(TyConKeyChirho::UnitKeyChirho)),
            })
            .into_iter()
            .collect();
        let inferred_chirho = tc_chirho.simplify_infer_chirho(
            false,
            level_chirho,
            mode_chirho,
            &signatures_chirho,
            &[(plain_name_chirho(), ty_chirho)],
            wanted_chirho,
        )?;
        self.evidence_chirho
            .borrow_mut()
            .push(inferred_chirho.binds_chirho);
        let theta_chirho: Vec<TypeChirho> = inferred_chirho
            .givens_chirho
            .iter()
            .map(|given_chirho| given_chirho.type_chirho())
            .collect();
        let ty_chirho = mk_inf_for_all_tys_chirho(
            &inferred_chirho.qtvs_chirho,
            mk_invis_fun_tys_chirho(&theta_chirho, zonk_tc_type_chirho(ty_chirho)),
        );
        self.shown_chirho
            .borrow_mut()
            .push(ShownChirho::InferredChirho(ty_chirho));
        Ok(())
    }
}

fn herald_chirho(item_chirho: &ItemChirho<'_>) -> ExpectedFunTyOriginChirho {
    ExpectedFunTyOriginChirho::ExpectedFunTyLamChirho(at_chirho(item_chirho))
}

fn signature_chirho(
    report_chirho: ReportRedundantConstraintsChirho,
    sigma_chirho: TypeChirho,
) -> SkolemInfoAnonChirho {
    let ctxt_chirho = UserTypeCtxtChirho::FunSigCtxtChirho(plain_name_chirho(), report_chirho);
    SkolemInfoAnonChirho::SigSkolChirho(ctxt_chirho, sigma_chirho, Vec::new())
}
