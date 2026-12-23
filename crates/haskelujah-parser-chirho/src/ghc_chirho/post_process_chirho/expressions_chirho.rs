// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! An ambiguous phrase read as an expression or as an arrow command: the instances of
//! `DisambECP` for `HsExpr` and `HsCmd` in GHC's `PostProcess.hs`, with the checks on
//! records, block arguments and contexts they make.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (ambiguous phrases)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, HsCmdChirho, HsCmdTopChirho, HsDoFlavourChirho, HsExprChirho, HsFieldBindChirho,
    HsLamVariantChirho, HsMatchContextChirho, HsMultAnnChirho, HsOverLitChirho, HsRecFieldsChirho,
    LChirho, LHsRecUpdFieldsChirho, LexicalFixityChirho, MatchGroupChirho, NameSpaceChirho,
    OverLitValChirho, PsChirho, RdrNameChirho, WiredThingChirho, cover_chirho,
};

use super::super::ambiguous_chirho::{
    EcpChirho, FbindChirho, FbindsChirho, InfixOpChirho, LCmdChirho, LEcpChirho, LExprChirho,
    LMatchesChirho, LStatementsChirho, SumOrTupleChirho, try_map_matches_chirho,
    try_map_statements_chirho,
};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;
use super::patterns_chirho::arrow_is_view_chirho;
use super::types_chirho::{
    is_linear_one_chirho, sig_wc_type_chirho, telescope_in_space_chirho, wc_type_chirho,
    with_sign_chirho,
};

/// `unECP` at `HsExpr`.
pub fn expression_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrase_chirho: LEcpChirho,
) -> PResultChirho<LExprChirho> {
    use EcpChirho as E;
    use HsExprChirho as H;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *phrase_chirho;
    let node_chirho = match node_chirho {
        E::ExpChirho(expression_chirho) => expression_chirho,
        E::CmdChirho(_) => {
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrArrowCmdInExprChirho);
            hole_chirho(at_chirho)
        }
        E::PatChirho(_) => {
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrOrPatInExprChirho);
            hole_chirho(at_chirho)
        }
        E::LetChirho(locals_chirho, body_chirho) => H::HsLetChirho(
            Box::new(locals_chirho),
            expression_chirho(p_chirho, body_chirho)?,
        ),
        E::OpAppChirho(left_chirho, operator_chirho, right_chirho) => {
            let left_chirho = expression_chirho(p_chirho, left_chirho)?;
            let right_chirho = expression_chirho(p_chirho, right_chirho)?;
            reject_pragma_chirho(p_chirho, &left_chirho);
            H::OpAppChirho(
                (),
                left_chirho,
                infix_expression_chirho(operator_chirho),
                right_chirho,
            )
        }
        E::CaseChirho(scrutinee_chirho, matches_chirho) => H::HsCaseChirho(
            scrutinee_chirho,
            MatchGroupChirho::from_source_chirho(expression_matches_chirho(
                p_chirho,
                matches_chirho,
            )?),
        ),
        E::LamChirho(variant_chirho, matches_chirho) => {
            let matches_chirho = expression_matches_chirho(p_chirho, matches_chirho)?;
            if variant_chirho == HsLamVariantChirho::LamSingleChirho
                && matches_chirho
                    .node_chirho
                    .first()
                    .is_some_and(|match_chirho| {
                        match_chirho
                            .node_chirho
                            .patterns_chirho
                            .node_chirho
                            .is_empty()
                    })
            {
                p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrEmptyLambdaChirho);
            }
            H::HsLamChirho(
                variant_chirho,
                lambda_group_chirho(variant_chirho, matches_chirho),
            )
        }
        E::AppChirho(function_chirho, argument_chirho) => {
            let function_chirho = expression_chirho(p_chirho, function_chirho)?;
            let argument_chirho = expression_chirho(p_chirho, argument_chirho)?;
            check_block_argument_chirho(p_chirho, &function_chirho);
            check_block_argument_chirho(p_chirho, &argument_chirho);
            H::HsAppChirho(function_chirho, argument_chirho)
        }
        E::AppTypeChirho(function_chirho, type_chirho) => {
            let function_chirho = expression_chirho(p_chirho, function_chirho)?;
            check_block_argument_chirho(p_chirho, &function_chirho);
            H::HsAppTypeChirho(function_chirho, wc_type_chirho(type_chirho))
        }
        E::IfChirho {
            condition_chirho,
            then_chirho,
            else_chirho,
            semicolons_chirho,
        } => {
            let then_chirho = expression_chirho(p_chirho, then_chirho)?;
            let else_chirho = expression_chirho(p_chirho, else_chirho)?;
            if semicolons_chirho {
                check_if_semicolons_chirho(
                    p_chirho,
                    cover_chirho(condition_chirho.span_chirho, else_chirho.span_chirho),
                    PsErrorChirho::PsErrSemiColonsInCondExprChirho,
                );
            }
            H::HsIfChirho(condition_chirho, then_chirho, else_chirho)
        }
        E::DoChirho(module_chirho, statements_chirho) => H::HsDoChirho(
            HsDoFlavourChirho::DoExprChirho(module_chirho),
            expression_statements_chirho(p_chirho, statements_chirho)?,
        ),
        E::ParChirho(inner_chirho) => H::HsParChirho(expression_chirho(p_chirho, inner_chirho)?),
        E::VarChirho(name_chirho) => H::HsVarChirho(name_chirho),
        E::LitChirho(literal_chirho) => H::HsLitChirho(literal_chirho),
        E::OverLitChirho(value_chirho) => H::HsOverLitChirho(HsOverLitChirho {
            ext_chirho: (),
            value_chirho,
        }),
        E::WildCardChirho => hole_chirho(at_chirho),
        E::TySigChirho(inner_chirho, type_chirho) => {
            let inner_chirho = expression_chirho(p_chirho, inner_chirho)?;
            reject_pragma_chirho(p_chirho, &inner_chirho);
            H::ExprWithTySigChirho(inner_chirho, sig_wc_type_chirho(type_chirho))
        }
        E::ExplicitListChirho(elements_chirho) => {
            H::ExplicitListChirho(expressions_chirho(p_chirho, elements_chirho)?)
        }
        E::SpliceChirho(splice_chirho) => H::HsUntypedSpliceChirho((), splice_chirho),
        E::RecordChirho(record_chirho, binds_chirho) => {
            let record_chirho = expression_chirho(p_chirho, record_chirho)?;
            let made_chirho = record_expression_chirho(p_chirho, record_chirho, binds_chirho)?;
            check_record_syntax_chirho(p_chirho, at_chirho);
            made_chirho
        }
        E::NegAppChirho(inner_chirho) => {
            H::NegAppChirho(expression_chirho(p_chirho, inner_chirho)?, ())
        }
        E::SectionRChirho(operator_chirho, inner_chirho) => H::SectionRChirho(
            infix_expression_chirho(operator_chirho),
            expression_chirho(p_chirho, inner_chirho)?,
        ),
        E::ArrowChirho(argument_chirho, multiplicity_chirho, result_chirho) => {
            let argument_chirho = expression_chirho(p_chirho, argument_chirho)?;
            let result_chirho = expression_chirho(p_chirho, result_chirho)?;
            H::HsFunArrChirho(
                multiplicity_expression_chirho(p_chirho, multiplicity_chirho)?,
                argument_chirho,
                result_chirho,
            )
        }
        E::ForallChirho(telescope_chirho, body_chirho) => H::HsForAllChirho(
            telescope_in_space_chirho(telescope_chirho, NameSpaceChirho::VarNameChirho),
            expression_chirho(p_chirho, body_chirho)?,
        ),
        E::QualChirho(context_chirho, body_chirho) => {
            let context_chirho = expression_chirho(p_chirho, context_chirho)?;
            H::HsQualChirho(
                context_of_expression_chirho(context_chirho),
                expression_chirho(p_chirho, body_chirho)?,
            )
        }
        E::AsPatChirho(_, inner_chirho) => {
            expression_chirho(p_chirho, inner_chirho)?;
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrTypeAppWithoutSpaceChirho);
            hole_chirho(at_chirho)
        }
        E::LazyPatChirho(inner_chirho) => {
            expression_chirho(p_chirho, inner_chirho)?;
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrLazyPatWithoutSpaceChirho);
            hole_chirho(at_chirho)
        }
        E::BangPatChirho(inner_chirho) => {
            expression_chirho(p_chirho, inner_chirho)?;
            p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrBangPatWithoutSpaceChirho);
            hole_chirho(at_chirho)
        }
        E::SumOrTupleChirho(boxity_chirho, parts_chirho) => match parts_chirho {
            SumOrTupleChirho::TupleChirho(parts_chirho) => {
                let mut components_chirho = Vec::with_capacity(parts_chirho.len());
                for part_chirho in parts_chirho {
                    components_chirho.push(match part_chirho {
                        Some(part_chirho) => Some(expression_chirho(p_chirho, part_chirho)?),
                        None => None,
                    });
                }
                H::ExplicitTupleChirho(components_chirho, boxity_chirho)
            }
            SumOrTupleChirho::SumChirho {
                tag_chirho,
                arity_chirho,
                body_chirho,
            } => {
                let body_chirho = expression_chirho(p_chirho, body_chirho)?;
                if boxity_chirho == BoxityChirho::BoxedChirho {
                    return p_chirho.fatal_chirho(
                        at_chirho,
                        PsErrorChirho::PsErrUnsupportedBoxedSumExprChirho,
                    );
                }
                H::ExplicitSumChirho {
                    tag_chirho,
                    arity_chirho,
                    body_chirho,
                }
            }
        },
        E::EmbTyChirho(type_chirho) => H::HsEmbTyChirho(wc_type_chirho(type_chirho)),
    };
    Ok(LChirho::boxed_chirho(at_chirho, node_chirho))
}

/// `unECP` at `HsCmd`. What is no command stops the parser.
pub fn command_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrase_chirho: LEcpChirho,
) -> PResultChirho<LCmdChirho> {
    use EcpChirho as E;
    use HsCmdChirho as H;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *phrase_chirho;
    let node_chirho = match node_chirho {
        E::CmdChirho(command_chirho) => command_chirho,
        E::LetChirho(locals_chirho, body_chirho) => H::HsCmdLetChirho(
            Box::new(locals_chirho),
            command_chirho(p_chirho, body_chirho)?,
        ),
        E::OpAppChirho(left_chirho, operator_chirho, right_chirho) => {
            let left_chirho = command_chirho(p_chirho, left_chirho)?;
            let right_chirho = command_chirho(p_chirho, right_chirho)?;
            H::HsCmdArrFormChirho(
                (),
                infix_expression_chirho(operator_chirho),
                LexicalFixityChirho::InfixChirho,
                [left_chirho, right_chirho].map(command_top_chirho).into(),
            )
        }
        E::CaseChirho(scrutinee_chirho, matches_chirho) => {
            let matches_chirho = command_matches_chirho(p_chirho, matches_chirho)?;
            H::HsCmdCaseChirho(
                scrutinee_chirho,
                MatchGroupChirho::from_source_chirho(matches_chirho),
            )
        }
        E::LamChirho(variant_chirho, matches_chirho) => {
            let matches_chirho = command_matches_chirho(p_chirho, matches_chirho)?;
            H::HsCmdLamChirho(
                variant_chirho,
                lambda_group_chirho(variant_chirho, matches_chirho),
            )
        }
        E::AppChirho(function_chirho, argument_chirho) => {
            let function_chirho = command_chirho(p_chirho, function_chirho)?;
            let argument_chirho = expression_chirho(p_chirho, argument_chirho)?;
            check_block_command_chirho(p_chirho, &function_chirho);
            check_block_argument_chirho(p_chirho, &argument_chirho);
            H::HsCmdAppChirho(function_chirho, argument_chirho)
        }
        E::IfChirho {
            condition_chirho,
            then_chirho,
            else_chirho,
            semicolons_chirho,
        } => {
            let then_chirho = command_chirho(p_chirho, then_chirho)?;
            let else_chirho = command_chirho(p_chirho, else_chirho)?;
            if semicolons_chirho {
                check_if_semicolons_chirho(
                    p_chirho,
                    cover_chirho(condition_chirho.span_chirho, else_chirho.span_chirho),
                    PsErrorChirho::PsErrSemiColonsInCondCmdChirho,
                );
            }
            H::HsCmdIfChirho((), condition_chirho, then_chirho, else_chirho)
        }
        E::DoChirho(None, statements_chirho) => H::HsCmdDoChirho(try_map_statements_chirho(
            statements_chirho,
            &mut |body_chirho| command_chirho(p_chirho, body_chirho),
        )?),
        E::DoChirho(Some(_), _) => {
            return p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrQualifiedDoInCmdChirho);
        }
        E::ParChirho(inner_chirho) => H::HsCmdParChirho(command_chirho(p_chirho, inner_chirho)?),
        other_chirho => return refused_command_chirho(p_chirho, at_chirho, other_chirho),
    };
    Ok(LChirho::boxed_chirho(at_chirho, node_chirho))
}

/// What is no command. As with patterns, the phrases inside are read first.
fn refused_command_chirho<T>(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    phrase_chirho: EcpChirho,
) -> PResultChirho<T> {
    use EcpChirho as E;
    let mut at_chirho = at_chirho;
    let mut parts_chirho = Vec::new();
    match phrase_chirho {
        E::TySigChirho(part_chirho, _)
        | E::NegAppChirho(part_chirho)
        | E::SectionRChirho(_, part_chirho)
        | E::AppTypeChirho(part_chirho, _)
        | E::ForallChirho(_, part_chirho)
        | E::AsPatChirho(_, part_chirho)
        | E::LazyPatChirho(part_chirho)
        | E::BangPatChirho(part_chirho)
        | E::RecordChirho(part_chirho, _)
        | E::SumOrTupleChirho(
            _,
            SumOrTupleChirho::SumChirho {
                body_chirho: part_chirho,
                ..
            },
        ) => parts_chirho.push(part_chirho),
        E::ExplicitListChirho(elements_chirho) => parts_chirho = elements_chirho,
        E::SumOrTupleChirho(_, SumOrTupleChirho::TupleChirho(components_chirho)) => {
            parts_chirho.extend(components_chirho.into_iter().flatten());
        }
        E::ArrowChirho(
            left_chirho,
            HsMultAnnChirho::HsExplicitMultChirho(multiplicity_chirho),
            _,
        ) => {
            at_chirho = with_sign_chirho(multiplicity_chirho.span_chirho);
            parts_chirho.extend([left_chirho, multiplicity_chirho]);
        }
        E::ArrowChirho(left_chirho, HsMultAnnChirho::HsUnannotatedChirho, right_chirho)
            if arrow_is_view_chirho(p_chirho) =>
        {
            expression_chirho(p_chirho, left_chirho)?;
            parts_chirho.push(right_chirho);
        }
        E::ArrowChirho(left_chirho, _, right_chirho) => {
            parts_chirho.extend([left_chirho, right_chirho]);
        }
        E::QualChirho(context_chirho, _) => {
            at_chirho = context_chirho.span_chirho;
            parts_chirho.push(context_chirho);
        }
        _ => {}
    }
    for part_chirho in parts_chirho {
        command_chirho(p_chirho, part_chirho)?;
    }
    p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrParseErrorInCmdChirho)
}

pub fn command_top_chirho(command_chirho: LCmdChirho) -> LChirho<HsCmdTopChirho<PsChirho>> {
    LChirho::new_chirho(
        command_chirho.span_chirho,
        HsCmdTopChirho {
            ext_chirho: (),
            command_chirho,
        },
    )
}

pub fn expressions_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrases_chirho: Vec<LEcpChirho>,
) -> PResultChirho<Vec<LExprChirho>> {
    phrases_chirho
        .into_iter()
        .map(|phrase_chirho| expression_chirho(p_chirho, phrase_chirho))
        .collect()
}

pub fn expression_matches_chirho(
    p_chirho: &mut PStateChirho<'_>,
    matches_chirho: LMatchesChirho<LEcpChirho>,
) -> PResultChirho<LMatchesChirho<LExprChirho>> {
    try_map_matches_chirho(matches_chirho, &mut |body_chirho| {
        expression_chirho(p_chirho, body_chirho)
    })
}

fn command_matches_chirho(
    p_chirho: &mut PStateChirho<'_>,
    matches_chirho: LMatchesChirho<LEcpChirho>,
) -> PResultChirho<LMatchesChirho<LCmdChirho>> {
    try_map_matches_chirho(matches_chirho, &mut |body_chirho| {
        command_chirho(p_chirho, body_chirho)
    })
}

pub fn expression_statements_chirho(
    p_chirho: &mut PStateChirho<'_>,
    statements_chirho: LStatementsChirho<LEcpChirho>,
) -> PResultChirho<LStatementsChirho<LExprChirho>> {
    try_map_statements_chirho(statements_chirho, &mut |body_chirho| {
        expression_chirho(p_chirho, body_chirho)
    })
}

/// `mkLamCaseMatchGroup`: the alternatives stand under a lambda, `\case` among them.
fn lambda_group_chirho<Body>(
    variant_chirho: HsLamVariantChirho,
    mut matches_chirho: LMatchesChirho<Body>,
) -> MatchGroupChirho<PsChirho, Body> {
    for match_chirho in &mut matches_chirho.node_chirho {
        match_chirho.node_chirho.context_chirho =
            HsMatchContextChirho::LamAltChirho(variant_chirho);
    }
    MatchGroupChirho::from_source_chirho(matches_chirho)
}

/// `unnamedHoleRdrName`: the hole that `_` is in an expression.
fn hole_chirho(at_chirho: SpanChirho) -> HsExprChirho<PsChirho> {
    HsExprChirho::HsHoleChirho(LChirho::new_chirho(
        at_chirho,
        RdrNameChirho::unqual_chirho(NameSpaceChirho::VarNameChirho, "_"),
    ))
}

/// The operator between two expressions.
pub fn infix_expression_chirho(operator_chirho: InfixOpChirho) -> LExprChirho {
    match operator_chirho {
        InfixOpChirho::NameChirho(name_chirho) => LChirho::boxed_chirho(
            name_chirho.span_chirho,
            HsExprChirho::HsVarChirho(name_chirho),
        ),
        InfixOpChirho::HoleChirho(at_chirho) => {
            LChirho::boxed_chirho(at_chirho, hole_chirho(at_chirho))
        }
    }
}

/// `mkMultExpr`.
fn multiplicity_expression_chirho(
    p_chirho: &mut PStateChirho<'_>,
    multiplicity_chirho: HsMultAnnChirho<LEcpChirho>,
) -> PResultChirho<HsMultAnnChirho<LExprChirho>> {
    Ok(match multiplicity_chirho {
        HsMultAnnChirho::HsUnannotatedChirho => HsMultAnnChirho::HsUnannotatedChirho,
        HsMultAnnChirho::HsLinearAnnChirho => HsMultAnnChirho::HsLinearAnnChirho,
        HsMultAnnChirho::HsExplicitMultChirho(phrase_chirho) => {
            let expression_chirho = expression_chirho(p_chirho, phrase_chirho)?;
            match &expression_chirho.node_chirho {
                HsExprChirho::HsOverLitChirho(HsOverLitChirho {
                    value_chirho: OverLitValChirho::HsIntegralChirho(literal_chirho),
                    ..
                }) if !literal_chirho.negative_chirho
                    && is_linear_one_chirho(
                        expression_chirho.span_chirho,
                        &literal_chirho.value_chirho,
                    ) =>
                {
                    HsMultAnnChirho::HsLinearAnnChirho
                }
                _ => HsMultAnnChirho::HsExplicitMultChirho(expression_chirho),
            }
        }
    })
}

/// `rejectPragmaPV`: `{-# SCC "x" #-} e` takes all that follows, so it cannot stand on the
/// left of an operator.
pub fn reject_pragma_chirho(p_chirho: &mut PStateChirho<'_>, expression_chirho: &LExprChirho) {
    let mut last_chirho = expression_chirho;
    while let HsExprChirho::OpAppChirho(_, _, _, right_chirho) = &last_chirho.node_chirho {
        last_chirho = right_chirho;
    }
    if matches!(last_chirho.node_chirho, HsExprChirho::HsPragSCCChirho(..)) {
        p_chirho.error_chirho(
            last_chirho.span_chirho,
            PsErrorChirho::PsErrUnallowedPragmaChirho,
        );
    }
}

/// `checkDoAndIfThenElse`, when a semicolon was read.
fn check_if_semicolons_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    error_chirho: PsErrorChirho,
) {
    if !p_chirho.on_chirho(ExtensionChirho::DoAndIfThenElseChirho) {
        p_chirho.error_chirho(at_chirho, error_chirho);
    }
}

/// `checkExpBlockArguments`.
fn check_block_argument_chirho(p_chirho: &mut PStateChirho<'_>, expression_chirho: &LExprChirho) {
    use HsExprChirho as H;
    use PsErrorChirho as E;
    let error_chirho = match &expression_chirho.node_chirho {
        H::HsDoChirho(HsDoFlavourChirho::DoExprChirho(_), _) => E::PsErrDoInFunAppExprChirho,
        H::HsDoChirho(HsDoFlavourChirho::MDoExprChirho(_), _) => E::PsErrMDoInFunAppExprChirho,
        H::HsCaseChirho(..) => E::PsErrCaseInFunAppExprChirho,
        H::HsLamChirho(..) => E::PsErrLambdaInFunAppExprChirho,
        H::HsLetChirho(..) => E::PsErrLetInFunAppExprChirho,
        H::HsIfChirho(..) => E::PsErrIfInFunAppExprChirho,
        H::HsProcChirho(..) => E::PsErrProcInFunAppExprChirho,
        _ => return,
    };
    require_block_arguments_chirho(p_chirho, expression_chirho.span_chirho, error_chirho);
}

/// `checkCmdBlockArguments`.
pub fn check_block_command_chirho(p_chirho: &mut PStateChirho<'_>, command_chirho: &LCmdChirho) {
    use HsCmdChirho as H;
    use PsErrorChirho as E;
    let error_chirho = match &command_chirho.node_chirho {
        H::HsCmdLamChirho(..) => E::PsErrLambdaCmdInFunAppCmdChirho,
        H::HsCmdCaseChirho(..) => E::PsErrCaseCmdInFunAppCmdChirho,
        H::HsCmdIfChirho(..) => E::PsErrIfCmdInFunAppCmdChirho,
        H::HsCmdLetChirho(..) => E::PsErrLetCmdInFunAppCmdChirho,
        H::HsCmdDoChirho(..) => E::PsErrDoCmdInFunAppCmdChirho,
        _ => return,
    };
    require_block_arguments_chirho(p_chirho, command_chirho.span_chirho, error_chirho);
}

fn require_block_arguments_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    error_chirho: PsErrorChirho,
) {
    if !p_chirho.on_chirho(ExtensionChirho::BlockArgumentsChirho) {
        p_chirho.error_chirho(at_chirho, error_chirho);
    }
}

/// `checkRecordSyntax`.
pub fn check_record_syntax_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::TraditionalRecordSyntaxChirho) {
        p_chirho.error_chirho(
            at_chirho,
            PsErrorChirho::PsErrIllegalTraditionalRecordSyntaxChirho,
        );
    }
}

/// `mkRecConstrOrUpdate`: `C { .. }` builds and `e { .. }` updates.
fn record_expression_chirho(
    p_chirho: &mut PStateChirho<'_>,
    record_chirho: LExprChirho,
    binds_chirho: FbindsChirho<LEcpChirho>,
) -> PResultChirho<HsExprChirho<PsChirho>> {
    let mut fields_chirho = Vec::with_capacity(binds_chirho.fields_chirho.len());
    for bind_chirho in binds_chirho.fields_chirho {
        fields_chirho.push(
            bind_chirho
                .try_map_chirho(&mut |body_chirho| expression_chirho(p_chirho, body_chirho))?,
        );
    }
    if let HsExprChirho::HsVarChirho(name_chirho) = &record_chirho.node_chirho
        && name_chirho.node_chirho.is_data_con_chirho()
    {
        return Ok(HsExprChirho::RecordConChirho {
            con_chirho: *name_chirho,
            fields_chirho: record_fields_chirho(
                p_chirho,
                FbindsChirho {
                    fields_chirho,
                    dotdot_chirho: binds_chirho.dotdot_chirho,
                },
            )?,
        });
    }
    if let Some(at_chirho) = binds_chirho.dotdot_chirho {
        return p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrDotsInRecordUpdateChirho);
    }
    let fields_chirho = if p_chirho.on_chirho(ExtensionChirho::OverloadedRecordUpdateChirho) {
        let mut projections_chirho = Vec::with_capacity(fields_chirho.len());
        for field_chirho in fields_chirho {
            projections_chirho.push(match field_chirho {
                FbindChirho::ProjectionChirho(field_chirho) => field_chirho,
                FbindChirho::FieldChirho(LChirho {
                    span_chirho,
                    node_chirho: field_chirho,
                }) => {
                    let label_chirho = field_chirho.lhs_chirho.node_chirho.label_chirho;
                    if label_chirho.node_chirho.is_qual_chirho() {
                        return p_chirho.fatal_chirho(
                            label_chirho.span_chirho,
                            PsErrorChirho::PsErrOverloadedRecordUpdateNoQualifiedFieldsChirho,
                        );
                    }
                    let text_chirho = label_chirho.node_chirho.occ_chirho().text_chirho;
                    let value_chirho = if field_chirho.pun_chirho {
                        let name_chirho = RdrNameChirho::unqual_chirho(
                            NameSpaceChirho::VarNameChirho,
                            text_chirho,
                        );
                        Box::new(LChirho::no_place_chirho(HsExprChirho::HsVarChirho(
                            LChirho::no_place_chirho(name_chirho),
                        )))
                    } else {
                        field_chirho.rhs_chirho
                    };
                    let label_chirho = LChirho::new_chirho(label_chirho.span_chirho, text_chirho);
                    LChirho::new_chirho(
                        span_chirho,
                        HsFieldBindChirho {
                            lhs_chirho: LChirho::new_chirho(
                                label_chirho.span_chirho,
                                vec![label_chirho],
                            ),
                            rhs_chirho: value_chirho,
                            pun_chirho: field_chirho.pun_chirho,
                        },
                    )
                }
            });
        }
        LHsRecUpdFieldsChirho::OverloadedRecUpdFieldsChirho(projections_chirho)
    } else {
        let mut plain_chirho = Vec::with_capacity(fields_chirho.len());
        for field_chirho in fields_chirho {
            let FbindChirho::FieldChirho(field_chirho) = field_chirho else {
                return p_chirho.fatal_chirho(
                    record_chirho.span_chirho,
                    PsErrorChirho::PsErrOverloadedRecordUpdateNotEnabledChirho,
                );
            };
            plain_chirho.push(field_chirho);
        }
        LHsRecUpdFieldsChirho::RegularRecUpdFieldsChirho((), plain_chirho)
    };
    Ok(HsExprChirho::RecordUpdChirho {
        record_chirho,
        fields_chirho,
    })
}

/// `mk_rec_fields`, for a construction or a pattern: no nested fields.
pub fn record_fields_chirho<Arg>(
    p_chirho: &mut PStateChirho<'_>,
    binds_chirho: FbindsChirho<Arg>,
) -> PResultChirho<HsRecFieldsChirho<PsChirho, Arg>> {
    let mut fields_chirho = Vec::with_capacity(binds_chirho.fields_chirho.len());
    for bind_chirho in binds_chirho.fields_chirho {
        match bind_chirho {
            FbindChirho::FieldChirho(field_chirho) => fields_chirho.push(field_chirho),
            FbindChirho::ProjectionChirho(field_chirho) => {
                return p_chirho.fatal_chirho(
                    field_chirho.span_chirho,
                    PsErrorChirho::PsErrOverloadedRecordDotInvalidChirho,
                );
            }
        }
    }
    let dotdot_chirho = binds_chirho
        .dotdot_chirho
        .map(|at_chirho| LChirho::new_chirho(at_chirho, fields_chirho.len()));
    Ok(HsRecFieldsChirho {
        fields_chirho,
        dotdot_chirho,
    })
}

/// `checkContextExpr`: the constraints before `=>` in an expression.
fn context_of_expression_chirho(expression_chirho: LExprChirho) -> LChirho<Vec<LExprChirho>> {
    let at_chirho = expression_chirho.span_chirho;
    let mut inner_chirho = &expression_chirho;
    let tuple_chirho = loop {
        match &inner_chirho.node_chirho {
            HsExprChirho::HsParChirho(next_chirho) => inner_chirho = next_chirho,
            HsExprChirho::ExplicitTupleChirho(parts_chirho, BoxityChirho::BoxedChirho) => {
                break parts_chirho.iter().all(Option::is_some);
            }
            HsExprChirho::HsVarChirho(name_chirho) => {
                break name_chirho.node_chirho.is_wired_chirho(
                    WiredThingChirho::TupleDataConChirho(BoxityChirho::BoxedChirho, 0),
                );
            }
            _ => break false,
        }
    };
    if !tuple_chirho {
        return LChirho::new_chirho(at_chirho, vec![expression_chirho]);
    }
    let mut expression_chirho = expression_chirho;
    let parts_chirho = loop {
        match expression_chirho.node_chirho {
            HsExprChirho::HsParChirho(next_chirho) => expression_chirho = next_chirho,
            HsExprChirho::ExplicitTupleChirho(parts_chirho, _) => {
                break parts_chirho.into_iter().flatten().collect();
            }
            _ => break Vec::new(),
        }
    };
    LChirho::new_chirho(at_chirho, parts_chirho)
}
