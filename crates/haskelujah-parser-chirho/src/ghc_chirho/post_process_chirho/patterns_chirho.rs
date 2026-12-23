// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! An ambiguous phrase read as a pattern, and equations told apart into functions and
//! pattern bindings: the instance of `DisambECP` for `PatBuilder` in GHC's
//! `PostProcess.hs`, `checkPattern`, `checkValDef` and `isFunLhs`.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (ambiguous phrases)

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BoxLChirho, BoxityChirho, HsBindChirho, HsConDetailsChirho, HsExprChirho, HsFieldBindChirho,
    HsLitChirho, HsMatchContextChirho, HsMultAnnChirho, HsOverLitChirho, HsPatSigTypeChirho,
    HsRecFieldsChirho, HsTyPatChirho, LChirho, LexicalFixityChirho, MatchChirho, MatchGroupChirho,
    NameSpaceChirho, OverLitValChirho, PatChirho, PsChirho, RdrNameChirho, SrcStrictnessChirho,
    cover_chirho,
};

use super::super::ambiguous_chirho::{
    EcpChirho, FbindsChirho, InfixOpChirho, LEcpChirho, LExprChirho, LNameChirho, LPatternChirho,
    LTypeChirho, RightSidesChirho, SumOrTupleChirho, try_map_matches_chirho,
    try_map_statements_chirho,
};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;
use super::expressions_chirho::{
    check_record_syntax_chirho, expression_chirho, record_fields_chirho,
};
use super::types_chirho::with_sign_chirho;

pub type LPatBuilderChirho = BoxLChirho<PatBuilderChirho>;

/// A pattern, or the left-hand side of an equation, before its head is known.
pub enum PatBuilderChirho {
    PatChirho(PatChirho<PsChirho>),
    ParChirho(LPatBuilderChirho),
    AppChirho(LPatBuilderChirho, LPatBuilderChirho),
    AppTypeChirho(LPatBuilderChirho, LTypeChirho),
    OpAppChirho(LPatBuilderChirho, LNameChirho, LPatBuilderChirho),
    VarChirho(LNameChirho),
    OverLitChirho(OverLitValChirho),
}

/// A phrase that must be a pattern.
pub fn pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrase_chirho: LEcpChirho,
) -> PResultChirho<LPatternChirho> {
    let builder_chirho = pattern_builder_chirho(p_chirho, phrase_chirho)?;
    check_pattern_chirho(p_chirho, builder_chirho)
}

fn patterns_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrases_chirho: Vec<LEcpChirho>,
) -> PResultChirho<Vec<LPatternChirho>> {
    phrases_chirho
        .into_iter()
        .map(|phrase_chirho| pattern_chirho(p_chirho, phrase_chirho))
        .collect()
}

/// `unECP` at `PatBuilder`.
pub fn pattern_builder_chirho(
    p_chirho: &mut PStateChirho<'_>,
    phrase_chirho: LEcpChirho,
) -> PResultChirho<LPatBuilderChirho> {
    use EcpChirho as E;
    use PatBuilderChirho as B;
    use PatChirho as P;
    use PsErrorChirho as X;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *phrase_chirho;
    let builder_chirho = match node_chirho {
        E::PatChirho(pattern_chirho) => B::PatChirho(pattern_chirho),
        E::OpAppChirho(left_chirho, operator_chirho, right_chirho) => {
            let operator_chirho = match operator_chirho {
                InfixOpChirho::NameChirho(name_chirho) => name_chirho,
                InfixOpChirho::HoleChirho(at_chirho) => {
                    return p_chirho.fatal_chirho(at_chirho, X::PsErrInvalidInfixHoleChirho);
                }
            };
            B::OpAppChirho(
                pattern_builder_chirho(p_chirho, left_chirho)?,
                operator_chirho,
                pattern_builder_chirho(p_chirho, right_chirho)?,
            )
        }
        E::AppChirho(function_chirho, argument_chirho) => B::AppChirho(
            pattern_builder_chirho(p_chirho, function_chirho)?,
            pattern_builder_chirho(p_chirho, argument_chirho)?,
        ),
        E::AppTypeChirho(function_chirho, type_chirho) => B::AppTypeChirho(
            pattern_builder_chirho(p_chirho, function_chirho)?,
            type_chirho,
        ),
        E::ParChirho(inner_chirho) => B::ParChirho(pattern_builder_chirho(p_chirho, inner_chirho)?),
        E::VarChirho(name_chirho) => B::VarChirho(name_chirho),
        E::OverLitChirho(literal_chirho) => B::OverLitChirho(literal_chirho),
        E::LitChirho(literal_chirho) => {
            match literal_chirho {
                HsLitChirho::HsStringPrimChirho(_) => {
                    p_chirho.error_chirho(at_chirho, X::PsErrIllegalUnboxedStringInPatChirho);
                }
                HsLitChirho::HsFloatPrimChirho(_) | HsLitChirho::HsDoublePrimChirho(_) => {
                    p_chirho.error_chirho(at_chirho, X::PsErrIllegalUnboxedFloatingLitInPatChirho);
                }
                _ => {}
            }
            B::PatChirho(P::LitPatChirho(literal_chirho))
        }
        E::WildCardChirho => B::PatChirho(P::WildPatChirho),
        E::TySigChirho(inner_chirho, type_chirho) => {
            let inner_chirho = pattern_chirho(p_chirho, inner_chirho)?;
            let signed_chirho = with_signature_chirho(at_chirho, inner_chirho, type_chirho);
            return Ok(Box::new(signed_chirho.map_chirho(B::PatChirho)));
        }
        E::ExplicitListChirho(elements_chirho) => B::PatChirho(P::ListPatChirho(patterns_chirho(
            p_chirho,
            elements_chirho,
        )?)),
        E::SpliceChirho(splice_chirho) => B::PatChirho(P::SplicePatChirho((), splice_chirho)),
        E::RecordChirho(record_chirho, binds_chirho) => {
            let record_chirho = pattern_builder_chirho(p_chirho, record_chirho)?;
            let pattern_chirho = record_pattern_chirho(p_chirho, *record_chirho, binds_chirho)?;
            check_record_syntax_chirho(p_chirho, at_chirho);
            B::PatChirho(pattern_chirho)
        }
        E::NegAppChirho(inner_chirho) => {
            let inner_chirho = pattern_builder_chirho(p_chirho, inner_chirho)?;
            let B::OverLitChirho(literal_chirho) = inner_chirho.node_chirho else {
                return p_chirho.fatal_chirho(at_chirho, X::PsErrInPatChirho);
            };
            B::PatChirho(P::NPatChirho {
                literal_chirho: over_lit_chirho(inner_chirho.span_chirho, literal_chirho),
                negate_chirho: Some(()),
                equal_chirho: (),
            })
        }
        E::ArrowChirho(left_chirho, HsMultAnnChirho::HsUnannotatedChirho, right_chirho)
            if arrow_is_view_chirho(p_chirho) =>
        {
            let function_chirho = expression_chirho(p_chirho, left_chirho)?;
            B::PatChirho(P::ViewPatChirho(
                (),
                function_chirho,
                pattern_chirho(p_chirho, right_chirho)?,
            ))
        }
        E::AsPatChirho(name_chirho, inner_chirho) => B::PatChirho(P::AsPatChirho(
            name_chirho,
            pattern_chirho(p_chirho, inner_chirho)?,
        )),
        E::LazyPatChirho(inner_chirho) => {
            B::PatChirho(P::LazyPatChirho(pattern_chirho(p_chirho, inner_chirho)?))
        }
        E::BangPatChirho(inner_chirho) => {
            let inner_chirho = pattern_chirho(p_chirho, inner_chirho)?;
            if !p_chirho.on_chirho(ExtensionChirho::BangPatternsChirho) {
                p_chirho.error_chirho(at_chirho, X::PsErrIllegalBangPatternChirho);
            }
            B::PatChirho(P::BangPatChirho(inner_chirho))
        }
        E::SumOrTupleChirho(boxity_chirho, parts_chirho) => B::PatChirho(tuple_pattern_chirho(
            p_chirho,
            at_chirho,
            boxity_chirho,
            parts_chirho,
        )?),
        E::EmbTyChirho(type_chirho) => B::PatChirho(P::EmbTyPatChirho(ty_pat_chirho(type_chirho))),
        other_chirho => return refused_pattern_chirho(p_chirho, at_chirho, other_chirho),
    };
    Ok(LChirho::boxed_chirho(at_chirho, builder_chirho))
}

/// What is no pattern. The phrases inside are read first, so that the first error in the
/// source is the one that is reported.
fn refused_pattern_chirho<T>(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    phrase_chirho: EcpChirho,
) -> PResultChirho<T> {
    use EcpChirho as E;
    use PsErrorChirho as X;
    let mut at_chirho = at_chirho;
    let mut read_chirho = |inner_chirho| pattern_builder_chirho(p_chirho, inner_chirho);
    let error_chirho = match phrase_chirho {
        E::ExpChirho(_) => X::PsErrArrowExprInPatChirho,
        E::CmdChirho(_) => X::PsErrArrowCmdInPatChirho,
        E::LetChirho(_, body_chirho) => {
            read_chirho(body_chirho)?;
            X::PsErrLetInPatChirho
        }
        E::CaseChirho(_, matches_chirho) => {
            try_map_matches_chirho(matches_chirho, &mut read_chirho)?;
            X::PsErrCaseInPatChirho
        }
        E::LamChirho(_, matches_chirho) => {
            try_map_matches_chirho(matches_chirho, &mut read_chirho)?;
            X::PsErrLambdaInPatChirho
        }
        E::IfChirho {
            then_chirho,
            else_chirho,
            ..
        } => {
            read_chirho(then_chirho)?;
            read_chirho(else_chirho)?;
            X::PsErrIfThenElseInPatChirho
        }
        E::DoChirho(_, statements_chirho) => {
            try_map_statements_chirho(statements_chirho, &mut read_chirho)?;
            X::PsErrDoNotationInPatChirho
        }
        E::SectionRChirho(_, operand_chirho) => {
            read_chirho(operand_chirho)?;
            X::PsErrParseRightOpSectionInPatChirho
        }
        // Arrows, `forall` and contexts.
        E::ArrowChirho(
            left_chirho,
            HsMultAnnChirho::HsExplicitMultChirho(multiplicity_chirho),
            _,
        ) => {
            read_chirho(left_chirho)?;
            at_chirho = with_sign_chirho(multiplicity_chirho.span_chirho);
            read_chirho(multiplicity_chirho)?;
            X::PsErrTypeSyntaxInPatChirho
        }
        E::ArrowChirho(left_chirho, _, right_chirho) => {
            read_chirho(left_chirho)?;
            read_chirho(right_chirho)?;
            X::PsErrTypeSyntaxInPatChirho
        }
        E::QualChirho(context_chirho, _) => {
            at_chirho = context_chirho.span_chirho;
            read_chirho(context_chirho)?;
            X::PsErrTypeSyntaxInPatChirho
        }
        E::ForallChirho(_, body_chirho) => {
            read_chirho(body_chirho)?;
            X::PsErrTypeSyntaxInPatChirho
        }
        _ => X::PsErrInPatChirho,
    };
    p_chirho.fatal_chirho(at_chirho, error_chirho)
}

/// `withArrowParsingMode`: whether `e -> p` is a view pattern and not a function type.
pub fn arrow_is_view_chirho(p_chirho: &PStateChirho<'_>) -> bool {
    p_chirho.on_chirho(ExtensionChirho::ViewPatternsChirho)
        || !p_chirho.on_chirho(ExtensionChirho::RequiredTypeArgumentsChirho)
}

/// `mkHsTyPat`.
pub fn ty_pat_chirho(type_chirho: LTypeChirho) -> HsTyPatChirho<PsChirho> {
    HsTyPatChirho {
        ext_chirho: (),
        body_chirho: type_chirho,
    }
}

/// `mkHsPatSigType`.
pub fn pat_sig_type_chirho(type_chirho: LTypeChirho) -> HsPatSigTypeChirho<PsChirho> {
    HsPatSigTypeChirho {
        ext_chirho: (),
        body_chirho: type_chirho,
    }
}

/// `addSigPatP`: the signature of `f -> p :: t` belongs to `p`.
fn with_signature_chirho(
    at_chirho: SpanChirho,
    pattern_chirho: LPatternChirho,
    type_chirho: LTypeChirho,
) -> LChirho<PatChirho<PsChirho>> {
    let LChirho {
        span_chirho,
        node_chirho,
    } = *pattern_chirho;
    let signed_chirho = match node_chirho {
        PatChirho::ViewPatChirho((), function_chirho, inner_chirho) => {
            let inner_at_chirho = cover_chirho(inner_chirho.span_chirho, type_chirho.span_chirho);
            PatChirho::ViewPatChirho(
                (),
                function_chirho,
                Box::new(with_signature_chirho(
                    inner_at_chirho,
                    inner_chirho,
                    type_chirho,
                )),
            )
        }
        other_chirho => PatChirho::SigPatChirho(
            LChirho::boxed_chirho(span_chirho, other_chirho),
            pat_sig_type_chirho(type_chirho),
        ),
    };
    LChirho::new_chirho(at_chirho, signed_chirho)
}

/// `mkPatRec`.
fn record_pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    record_chirho: LChirho<PatBuilderChirho>,
    binds_chirho: FbindsChirho<LEcpChirho>,
) -> PResultChirho<PatChirho<PsChirho>> {
    let binds_chirho = record_fields_chirho(p_chirho, binds_chirho)?;
    let con_chirho = match record_chirho.node_chirho {
        PatBuilderChirho::VarChirho(name_chirho)
            if name_chirho.node_chirho.is_data_con_chirho() =>
        {
            name_chirho
        }
        _ => {
            return p_chirho.fatal_chirho(
                record_chirho.span_chirho,
                PsErrorChirho::PsErrInvalidRecordConChirho,
            );
        }
    };
    let mut fields_chirho = Vec::with_capacity(binds_chirho.fields_chirho.len());
    for LChirho {
        span_chirho,
        node_chirho: field_chirho,
    } in binds_chirho.fields_chirho
    {
        fields_chirho.push(LChirho::new_chirho(
            span_chirho,
            HsFieldBindChirho {
                lhs_chirho: field_chirho.lhs_chirho,
                rhs_chirho: pattern_chirho(p_chirho, field_chirho.rhs_chirho)?,
                pun_chirho: field_chirho.pun_chirho,
            },
        ));
    }
    Ok(PatChirho::ConPatChirho {
        con_chirho,
        args_chirho: HsConDetailsChirho::RecConChirho(HsRecFieldsChirho {
            fields_chirho,
            dotdot_chirho: binds_chirho.dotdot_chirho,
        }),
    })
}

/// `mkSumOrTuplePat`.
fn tuple_pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    boxity_chirho: BoxityChirho,
    parts_chirho: SumOrTupleChirho<LEcpChirho>,
) -> PResultChirho<PatChirho<PsChirho>> {
    match parts_chirho {
        SumOrTupleChirho::TupleChirho(parts_chirho) => {
            let mut components_chirho = Vec::with_capacity(parts_chirho.len());
            for part_chirho in parts_chirho {
                let Some(part_chirho) = part_chirho else {
                    return p_chirho
                        .fatal_chirho(at_chirho, PsErrorChirho::PsErrTupleSectionInPatChirho);
                };
                components_chirho.push(pattern_chirho(p_chirho, part_chirho)?);
            }
            Ok(PatChirho::TuplePatChirho(components_chirho, boxity_chirho))
        }
        SumOrTupleChirho::SumChirho { .. } if boxity_chirho == BoxityChirho::BoxedChirho => {
            p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrUnsupportedBoxedSumPatChirho)
        }
        SumOrTupleChirho::SumChirho {
            tag_chirho,
            arity_chirho,
            body_chirho,
        } => Ok(PatChirho::SumPatChirho {
            pattern_chirho: pattern_chirho(p_chirho, body_chirho)?,
            tag_chirho,
            arity_chirho,
        }),
    }
}

/// `checkLPat`: finds the constructor at the head of an application.
pub fn check_pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    builder_chirho: LPatBuilderChirho,
) -> PResultChirho<LPatternChirho> {
    use PatBuilderChirho as B;
    let at_chirho = builder_chirho.span_chirho;
    let mut head_chirho = builder_chirho;
    // The last argument first.
    let mut arguments_chirho: Vec<LPatternChirho> = Vec::new();
    let node_chirho = loop {
        match head_chirho.node_chirho {
            B::VarChirho(name_chirho) if is_constructor_chirho(name_chirho.node_chirho) => {
                arguments_chirho.reverse();
                break PatChirho::ConPatChirho {
                    con_chirho: name_chirho,
                    args_chirho: HsConDetailsChirho::PrefixConChirho(arguments_chirho),
                };
            }
            B::AppTypeChirho(function_chirho, type_chirho) => {
                arguments_chirho.push(LChirho::boxed_chirho(
                    with_sign_chirho(type_chirho.span_chirho),
                    PatChirho::InvisPatChirho(ty_pat_chirho(type_chirho)),
                ));
                head_chirho = function_chirho;
            }
            B::AppChirho(function_chirho, argument_chirho) => {
                arguments_chirho.push(check_pattern_chirho(p_chirho, argument_chirho)?);
                head_chirho = function_chirho;
            }
            node_chirho if arguments_chirho.is_empty() => {
                break simple_pattern_chirho(p_chirho, at_chirho, node_chirho)?;
            }
            // `patIsRec`: a `rec` without the extension for it.
            B::VarChirho(name_chirho)
                if name_chirho.node_chirho.is_unqual_chirho()
                    && name_chirho.node_chirho.text_chirho() == "rec" =>
            {
                return p_chirho
                    .fatal_chirho(head_chirho.span_chirho, PsErrorChirho::PsErrInPatChirho);
            }
            _ => return p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrInPatChirho),
        }
    };
    Ok(LChirho::boxed_chirho(at_chirho, node_chirho))
}

fn is_constructor_chirho(name_chirho: RdrNameChirho) -> bool {
    name_chirho.is_data_con_chirho() || name_chirho.is_type_con_chirho()
}

fn is_operator_chirho(name_chirho: RdrNameChirho, text_chirho: &str) -> bool {
    name_chirho == RdrNameChirho::unqual_chirho(NameSpaceChirho::VarNameChirho, text_chirho)
}

fn over_lit_chirho(
    at_chirho: SpanChirho,
    value_chirho: OverLitValChirho,
) -> LChirho<HsOverLitChirho<PsChirho>> {
    LChirho::new_chirho(
        at_chirho,
        HsOverLitChirho {
            ext_chirho: (),
            value_chirho,
        },
    )
}

/// `checkAPat`.
fn simple_pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    builder_chirho: PatBuilderChirho,
) -> PResultChirho<PatChirho<PsChirho>> {
    use PatBuilderChirho as B;
    match builder_chirho {
        B::PatChirho(pattern_chirho) => Ok(pattern_chirho),
        B::VarChirho(name_chirho) => Ok(PatChirho::VarPatChirho(name_chirho)),
        B::OverLitChirho(literal_chirho) => Ok(PatChirho::NPatChirho {
            literal_chirho: over_lit_chirho(at_chirho, literal_chirho),
            negate_chirho: None,
            equal_chirho: (),
        }),
        B::ParChirho(inner_chirho) => Ok(PatChirho::ParPatChirho(check_pattern_chirho(
            p_chirho,
            inner_chirho,
        )?)),
        B::OpAppChirho(left_chirho, operator_chirho, right_chirho) => {
            if p_chirho.on_chirho(ExtensionChirho::NPlusKPatternsChirho)
                && is_operator_chirho(operator_chirho.node_chirho, "+")
                && let B::VarChirho(var_chirho) = &left_chirho.node_chirho
                && let B::OverLitChirho(literal_chirho @ OverLitValChirho::HsIntegralChirho(_)) =
                    &right_chirho.node_chirho
            {
                return Ok(PatChirho::NPlusKPatChirho {
                    var_chirho: *var_chirho,
                    literal_chirho: over_lit_chirho(
                        right_chirho.span_chirho,
                        literal_chirho.clone(),
                    ),
                    greater_equal_chirho: (),
                    minus_chirho: (),
                });
            }
            if is_operator_chirho(operator_chirho.node_chirho, "@") {
                p_chirho.error_chirho(
                    operator_chirho.span_chirho,
                    PsErrorChirho::PsErrAtInPatPosChirho,
                );
                return Ok(PatChirho::WildPatChirho);
            }
            if !is_constructor_chirho(operator_chirho.node_chirho) {
                return p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrInPatChirho);
            }
            Ok(PatChirho::ConPatChirho {
                con_chirho: operator_chirho,
                args_chirho: HsConDetailsChirho::InfixConChirho(
                    check_pattern_chirho(p_chirho, left_chirho)?,
                    check_pattern_chirho(p_chirho, right_chirho)?,
                ),
            })
        }
        B::AppChirho(..) | B::AppTypeChirho(..) => {
            p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrInPatChirho)
        }
    }
}

/// `checkValDef`: `lhs = rhs`, with the multiplicity and the signature its left-hand side
/// may have.
pub fn check_val_def_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    lhs_chirho: LPatBuilderChirho,
    multiplicity_chirho: HsMultAnnChirho<LTypeChirho>,
    signature_chirho: Option<LTypeChirho>,
    rhs_chirho: RightSidesChirho<LExprChirho>,
) -> PResultChirho<HsBindChirho<PsChirho>> {
    let mut lhs_chirho = lhs_chirho;
    if let Some(type_chirho) = signature_chirho {
        let signed_at_chirho = cover_chirho(lhs_chirho.span_chirho, type_chirho.span_chirho);
        let pattern_chirho = check_pattern_chirho(p_chirho, lhs_chirho)?;
        let signed_chirho = with_signature_chirho(signed_at_chirho, pattern_chirho, type_chirho);
        return Ok(pattern_binding_chirho(
            at_chirho,
            Box::new(signed_chirho),
            multiplicity_chirho,
            rhs_chirho,
        ));
    }
    if matches!(multiplicity_chirho, HsMultAnnChirho::HsUnannotatedChirho)
        && let Some(fixity_chirho) = function_fixity_chirho(&lhs_chirho, false)
    {
        let mut arguments_chirho = Vec::new();
        let name_chirho = loop {
            match take_function_chirho(lhs_chirho, &mut arguments_chirho) {
                Ok(name_chirho) => break name_chirho,
                Err(rest_chirho) => lhs_chirho = rest_chirho,
            }
        };
        arguments_chirho.reverse();
        let mut patterns_chirho = Vec::with_capacity(arguments_chirho.len());
        for argument_chirho in arguments_chirho {
            patterns_chirho.push(check_pattern_chirho(p_chirho, argument_chirho)?);
        }
        return Ok(function_binding_chirho(
            at_chirho,
            name_chirho,
            fixity_chirho,
            SrcStrictnessChirho::NoSrcStrictChirho,
            patterns_chirho,
            rhs_chirho,
        ));
    }
    let pattern_chirho = check_pattern_chirho(p_chirho, lhs_chirho)?;
    Ok(pattern_binding_chirho(
        at_chirho,
        pattern_chirho,
        multiplicity_chirho,
        rhs_chirho,
    ))
}

/// `isFunLhs`, the question: whether the phrase defines a function or a variable, and how
/// it is written. `x : y` is a pattern and ``x : y `f` z`` defines `f`.
fn function_fixity_chirho(
    lhs_chirho: &LPatBuilderChirho,
    has_arguments_chirho: bool,
) -> Option<LexicalFixityChirho> {
    use PatBuilderChirho as B;
    match &lhs_chirho.node_chirho {
        B::VarChirho(name_chirho) => (!name_chirho.node_chirho.is_data_con_chirho())
            .then_some(LexicalFixityChirho::PrefixChirho),
        B::AppChirho(function_chirho, _) | B::AppTypeChirho(function_chirho, _) => {
            function_fixity_chirho(function_chirho, true)
        }
        B::ParChirho(inner_chirho) if has_arguments_chirho => {
            function_fixity_chirho(inner_chirho, true)
        }
        B::OpAppChirho(left_chirho, operator_chirho, _) => {
            if operator_chirho.node_chirho.is_data_con_chirho() {
                function_fixity_chirho(left_chirho, has_arguments_chirho)
                    .filter(|fixity_chirho| *fixity_chirho == LexicalFixityChirho::InfixChirho)
            } else {
                Some(LexicalFixityChirho::InfixChirho)
            }
        }
        _ => None,
    }
}

/// `isFunLhs`, the answer, one step at a time: the name defined, or what stands to the left
/// of the argument just taken. The arguments come last first.
fn take_function_chirho(
    lhs_chirho: LPatBuilderChirho,
    arguments_chirho: &mut Vec<LPatBuilderChirho>,
) -> Result<LNameChirho, LPatBuilderChirho> {
    use PatBuilderChirho as B;
    let LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } = *lhs_chirho;
    match node_chirho {
        B::VarChirho(name_chirho) => Ok(name_chirho),
        B::AppChirho(function_chirho, argument_chirho) => {
            arguments_chirho.push(argument_chirho);
            Err(function_chirho)
        }
        B::AppTypeChirho(function_chirho, type_chirho) => {
            arguments_chirho.push(LChirho::boxed_chirho(
                with_sign_chirho(type_chirho.span_chirho),
                B::PatChirho(PatChirho::InvisPatChirho(ty_pat_chirho(type_chirho))),
            ));
            Err(function_chirho)
        }
        B::ParChirho(inner_chirho) => Err(inner_chirho),
        B::OpAppChirho(left_chirho, operator_chirho, right_chirho)
            if operator_chirho.node_chirho.is_data_con_chirho() =>
        {
            // ``j `f` k : r`` is ``j `f` (k : r)``.
            let mut inner_chirho = Vec::new();
            let mut left_chirho = left_chirho;
            let name_chirho = loop {
                match take_function_chirho(left_chirho, &mut inner_chirho) {
                    Ok(name_chirho) => break name_chirho,
                    Err(rest_chirho) => left_chirho = rest_chirho,
                }
            };
            let first_chirho = inner_chirho.pop();
            if let Some(second_chirho) = inner_chirho.pop() {
                inner_chirho.push(LChirho::boxed_chirho(
                    at_chirho,
                    B::OpAppChirho(second_chirho, operator_chirho, right_chirho),
                ));
            }
            inner_chirho.extend(first_chirho);
            arguments_chirho.append(&mut inner_chirho);
            Ok(name_chirho)
        }
        B::OpAppChirho(left_chirho, operator_chirho, right_chirho) => {
            arguments_chirho.push(right_chirho);
            arguments_chirho.push(left_chirho);
            Ok(operator_chirho)
        }
        // `function_fixity_chirho` has said that a function stands here.
        B::PatChirho(_) | B::OverLitChirho(_) => Ok(LChirho::new_chirho(
            at_chirho,
            RdrNameChirho::unqual_chirho(NameSpaceChirho::VarNameChirho, "_"),
        )),
    }
}

/// `checkFunBind` and `makeFunBind`: one equation of a function.
fn function_binding_chirho(
    at_chirho: SpanChirho,
    name_chirho: LNameChirho,
    fixity_chirho: LexicalFixityChirho,
    strictness_chirho: SrcStrictnessChirho,
    patterns_chirho: Vec<LPatternChirho>,
    rhs_chirho: RightSidesChirho<LExprChirho>,
) -> HsBindChirho<PsChirho> {
    let patterns_at_chirho = patterns_chirho
        .iter()
        .fold(SpanChirho::DUMMY_CHIRHO, |span_chirho, pattern_chirho| {
            cover_chirho(span_chirho, pattern_chirho.span_chirho)
        });
    HsBindChirho::FunBindChirho {
        ext_chirho: (),
        id_chirho: name_chirho,
        matches_chirho: MatchGroupChirho::from_source_chirho(LChirho::new_chirho(
            at_chirho,
            vec![LChirho::new_chirho(
                at_chirho,
                MatchChirho {
                    context_chirho: HsMatchContextChirho::FunRhsChirho {
                        fun_chirho: name_chirho,
                        fixity_chirho,
                        strictness_chirho,
                    },
                    patterns_chirho: LChirho::new_chirho(patterns_at_chirho, patterns_chirho),
                    grhss_chirho: rhs_chirho,
                },
            )],
        )),
    }
}

/// `checkPatBind`: `!x = e` binds the variable `x`, any other pattern itself.
fn pattern_binding_chirho(
    at_chirho: SpanChirho,
    lhs_chirho: LPatternChirho,
    multiplicity_chirho: HsMultAnnChirho<LTypeChirho>,
    rhs_chirho: RightSidesChirho<LExprChirho>,
) -> HsBindChirho<PsChirho> {
    if matches!(multiplicity_chirho, HsMultAnnChirho::HsUnannotatedChirho)
        && let PatChirho::BangPatChirho(inner_chirho) = &lhs_chirho.node_chirho
        && let PatChirho::VarPatChirho(name_chirho) = &inner_chirho.node_chirho
    {
        return function_binding_chirho(
            at_chirho,
            *name_chirho,
            LexicalFixityChirho::PrefixChirho,
            SrcStrictnessChirho::SrcStrictChirho,
            Vec::new(),
            rhs_chirho,
        );
    }
    HsBindChirho::PatBindChirho {
        ext_chirho: (),
        lhs_chirho,
        multiplicity_chirho,
        rhs_chirho,
    }
}

/// `checkValSigLhs`: what a type signature may be for.
pub fn check_val_sig_lhs_chirho(
    p_chirho: &mut PStateChirho<'_>,
    lhs_chirho: &LExprChirho,
) -> PResultChirho<LNameChirho> {
    if let HsExprChirho::HsVarChirho(name_chirho) = &lhs_chirho.node_chirho
        && name_chirho.node_chirho.is_unqual_chirho()
        && !name_chirho.node_chirho.is_data_con_chirho()
    {
        return Ok(*name_chirho);
    }
    p_chirho.fatal_chirho(
        lhs_chirho.span_chirho,
        PsErrorChirho::PsErrInvalidTypeSignatureChirho,
    )
}
