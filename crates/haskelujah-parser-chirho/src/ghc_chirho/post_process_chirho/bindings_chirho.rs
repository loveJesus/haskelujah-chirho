// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Bindings and signatures: the equations of a function gathered, blocks sorted by kind,
//! pattern synonyms, rewrite rules and specialisations (`getMonoBindAll`,
//! `cvBindsAndSigs`, `mkPatSynMatchGroup`, `mkRuleBndrs`, `mkSpecSig` in GHC's
//! `PostProcess.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (declarations)

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    ActivationChirho, FixityChirho, HsBindChirho, HsBndrVarChirho, HsConDetailsChirho,
    HsDeclChirho, HsExprChirho, HsLocalBindsChirho, HsMatchContextChirho, HsTyVarBndrChirho,
    HsValBindsChirho, HsWildCardBndrsChirho, InlinePragmaChirho, InlineSpecChirho, InstDeclChirho,
    LChirho, LDataFamInstDeclChirho, LFamilyDeclChirho, LTyFamInstDeclChirho, LexicalFixityChirho,
    MatchChirho, MatchGroupChirho, NameSpaceChirho, PatChirho, PsChirho, RdrNameChirho,
    RuleBndrChirho, RuleBndrsChirho, RuleMatchInfoChirho, SigChirho, SrcStrictnessChirho,
    TyClDeclChirho, WiredThingChirho, cover_chirho,
};

use super::super::ambiguous_chirho::{
    LBindingChirho, LDeclChirho, LExprChirho, LNameChirho, LSigTypeChirho, LSignatureChirho,
    LTypeChirho, LocalsChirho,
};
use super::super::message_chirho::{PResultChirho, PsErrorChirho};
use super::super::state_chirho::PStateChirho;
use super::patterns_chirho::pat_sig_type_chirho;

/// What a block of declarations holds: `cvBindsAndSigs`.
#[derive(Default)]
pub struct SortedDeclsChirho {
    pub binds_chirho: Vec<LBindingChirho>,
    pub signatures_chirho: Vec<LSignatureChirho>,
    pub families_chirho: Vec<LFamilyDeclChirho<PsChirho>>,
    pub type_instances_chirho: Vec<LTyFamInstDeclChirho<PsChirho>>,
    pub data_instances_chirho: Vec<LDataFamInstDeclChirho<PsChirho>>,
}

/// `getMonoBindAll`, which is `cvTopDecls`: equations of one function that follow each
/// other become one binding. A variable without arguments is not gathered: its second
/// equation is a second definition.
pub fn cv_top_decls_chirho(declarations_chirho: Vec<LDeclChirho>) -> Vec<LDeclChirho> {
    let mut gathered_chirho: Vec<LDeclChirho> = Vec::with_capacity(declarations_chirho.len());
    for mut declaration_chirho in declarations_chirho {
        if let HsDeclChirho::ValDChirho(HsBindChirho::FunBindChirho {
            id_chirho: next_id_chirho,
            matches_chirho: next_chirho,
            ..
        }) = &mut declaration_chirho.node_chirho
            && let Some(LChirho {
                span_chirho,
                node_chirho:
                    HsDeclChirho::ValDChirho(HsBindChirho::FunBindChirho {
                        id_chirho,
                        matches_chirho,
                        ..
                    }),
            }) = gathered_chirho.last_mut()
            && id_chirho.node_chirho == next_id_chirho.node_chirho
            && takes_arguments_chirho(matches_chirho)
        {
            *span_chirho = cover_chirho(*span_chirho, declaration_chirho.span_chirho);
            matches_chirho.alternatives_chirho.span_chirho = *span_chirho;
            matches_chirho
                .alternatives_chirho
                .node_chirho
                .append(&mut next_chirho.alternatives_chirho.node_chirho);
            continue;
        }
        gathered_chirho.push(declaration_chirho);
    }
    gathered_chirho
}

/// `has_args`.
fn takes_arguments_chirho<Body>(matches_chirho: &MatchGroupChirho<PsChirho, Body>) -> bool {
    matches_chirho
        .alternatives_chirho
        .node_chirho
        .first()
        .is_some_and(|match_chirho| {
            !match_chirho
                .node_chirho
                .patterns_chirho
                .node_chirho
                .is_empty()
        })
}

/// `cvBindsAndSigs`.
pub fn cv_binds_and_sigs_chirho(
    p_chirho: &mut PStateChirho<'_>,
    mut declarations_chirho: Vec<LDeclChirho>,
) -> SortedDeclsChirho {
    declarations_chirho.retain(|declaration_chirho| {
        let splice_chirho = matches!(
            declaration_chirho.node_chirho,
            HsDeclChirho::SpliceDChirho(_)
        );
        if splice_chirho {
            p_chirho.error_chirho(
                declaration_chirho.span_chirho,
                PsErrorChirho::PsErrDeclSpliceNotAtTopLevelChirho,
            );
        }
        !splice_chirho
    });
    let mut sorted_chirho = SortedDeclsChirho::default();
    for LChirho {
        span_chirho,
        node_chirho,
    } in cv_top_decls_chirho(declarations_chirho)
    {
        match node_chirho {
            HsDeclChirho::ValDChirho(bind_chirho) => sorted_chirho
                .binds_chirho
                .push(LChirho::new_chirho(span_chirho, bind_chirho)),
            HsDeclChirho::SigDChirho(signature_chirho) => sorted_chirho
                .signatures_chirho
                .push(LChirho::new_chirho(span_chirho, signature_chirho)),
            HsDeclChirho::TyClDChirho(declaration_chirho) => {
                if let TyClDeclChirho::FamDeclChirho(family_chirho) = *declaration_chirho {
                    sorted_chirho
                        .families_chirho
                        .push(LChirho::new_chirho(span_chirho, family_chirho));
                }
            }
            HsDeclChirho::InstDChirho(instance_chirho) => match *instance_chirho {
                InstDeclChirho::TyFamInstDChirho(equation_chirho) => sorted_chirho
                    .type_instances_chirho
                    .push(LChirho::new_chirho(span_chirho, equation_chirho)),
                InstDeclChirho::DataFamInstDChirho(equation_chirho) => sorted_chirho
                    .data_instances_chirho
                    .push(LChirho::new_chirho(span_chirho, equation_chirho)),
                InstDeclChirho::ClsInstDChirho(_) => {}
            },
            // The grammar lets nothing else into a block.
            _ => {}
        }
    }
    sorted_chirho
}

/// `cvBindGroup`: the bindings of a `let` or `where`.
pub fn cv_bind_group_chirho(
    p_chirho: &mut PStateChirho<'_>,
    declarations_chirho: Vec<LDeclChirho>,
) -> LocalsChirho {
    let sorted_chirho = cv_binds_and_sigs_chirho(p_chirho, declarations_chirho);
    HsLocalBindsChirho::HsValBindsChirho(HsValBindsChirho::ValBindsChirho(
        sorted_chirho.binds_chirho,
        sorted_chirho.signatures_chirho,
    ))
}

/// `mkClassOpSigs`: a signature in a class or an instance is a method's.
pub fn class_op_sigs_chirho(signatures_chirho: Vec<LSignatureChirho>) -> Vec<LSignatureChirho> {
    signatures_chirho
        .into_iter()
        .map(|signature_chirho| {
            signature_chirho.map_chirho(|signature_chirho| match signature_chirho {
                SigChirho::TypeSigChirho(names_chirho, type_chirho) => {
                    SigChirho::ClassOpSigChirho {
                        is_default_chirho: false,
                        names_chirho,
                        type_chirho: type_chirho.body_chirho,
                    }
                }
                other_chirho => other_chirho,
            })
        })
        .collect()
}

/// `mkPatSynMatchGroup`: the equations after the `where` of a pattern synonym. The grammar
/// has read `P x = e` as a binding of the pattern `P x`.
pub fn pattern_synonym_matches_chirho(
    p_chirho: &mut PStateChirho<'_>,
    synonym_chirho: LNameChirho,
    declarations_chirho: LChirho<Vec<LDeclChirho>>,
) -> PResultChirho<MatchGroupChirho<PsChirho, LExprChirho>> {
    use PsErrorChirho as X;
    if declarations_chirho.node_chirho.is_empty() {
        return p_chirho.fatal_chirho(
            synonym_chirho.span_chirho,
            X::PsErrEmptyWhereInPatSynDeclChirho,
        );
    }
    let mut matches_chirho = Vec::with_capacity(declarations_chirho.node_chirho.len());
    for LChirho {
        span_chirho: at_chirho,
        node_chirho,
    } in declarations_chirho.node_chirho
    {
        let HsDeclChirho::ValDChirho(HsBindChirho::PatBindChirho {
            lhs_chirho,
            rhs_chirho,
            ..
        }) = node_chirho
        else {
            return p_chirho.fatal_chirho(at_chirho, X::PsErrNoSingleWhereBindInPatSynDeclChirho);
        };
        let PatChirho::ConPatChirho {
            con_chirho,
            args_chirho,
        } = lhs_chirho.node_chirho
        else {
            return p_chirho.fatal_chirho(at_chirho, X::PsErrNoSingleWhereBindInPatSynDeclChirho);
        };
        if con_chirho.node_chirho != synonym_chirho.node_chirho {
            return p_chirho.fatal_chirho(at_chirho, X::PsErrInvalidWhereBindInPatSynDeclChirho);
        }
        let (fixity_chirho, patterns_chirho) = match args_chirho {
            HsConDetailsChirho::PrefixConChirho(patterns_chirho) => {
                (LexicalFixityChirho::PrefixChirho, patterns_chirho)
            }
            HsConDetailsChirho::InfixConChirho(left_chirho, right_chirho) => (
                LexicalFixityChirho::InfixChirho,
                vec![left_chirho, right_chirho],
            ),
            HsConDetailsChirho::RecConChirho(_) => {
                return p_chirho.fatal_chirho(at_chirho, X::PsErrRecordSyntaxInPatSynDeclChirho);
            }
        };
        let patterns_at_chirho = patterns_chirho
            .iter()
            .fold(SpanChirho::DUMMY_CHIRHO, |span_chirho, pattern_chirho| {
                cover_chirho(span_chirho, pattern_chirho.span_chirho)
            });
        matches_chirho.push(LChirho::new_chirho(
            at_chirho,
            MatchChirho {
                context_chirho: HsMatchContextChirho::FunRhsChirho {
                    fun_chirho: con_chirho,
                    fixity_chirho,
                    strictness_chirho: SrcStrictnessChirho::NoSrcStrictChirho,
                },
                patterns_chirho: LChirho::new_chirho(patterns_at_chirho, patterns_chirho),
                grhss_chirho: rhs_chirho,
            },
        ));
    }
    Ok(MatchGroupChirho::from_source_chirho(LChirho::new_chirho(
        declarations_chirho.span_chirho,
        matches_chirho,
    )))
}

/// `RuleTyTmVar`: a variable of a rule, a type's or a term's, with its type when it has one.
pub type LRuleVarChirho = LChirho<(LNameChirho, Option<LTypeChirho>)>;

/// `mkRuleBndrs`.
pub fn rule_binders_chirho(
    type_vars_chirho: Option<Vec<LRuleVarChirho>>,
    term_vars_chirho: Vec<LRuleVarChirho>,
) -> RuleBndrsChirho<PsChirho> {
    let type_vars_chirho = type_vars_chirho.map(|vars_chirho| {
        vars_chirho
            .into_iter()
            .map(|var_chirho| {
                var_chirho.map_chirho(|(name_chirho, kind_chirho)| HsTyVarBndrChirho {
                    flag_chirho: (),
                    var_chirho: HsBndrVarChirho::HsBndrVarChirho(name_chirho.map_chirho(
                        |name_chirho| name_chirho.in_space_chirho(NameSpaceChirho::TvNameChirho),
                    )),
                    kind_chirho,
                })
            })
            .collect()
    });
    let term_vars_chirho = term_vars_chirho
        .into_iter()
        .map(|var_chirho| {
            var_chirho.map_chirho(|(name_chirho, type_chirho)| match type_chirho {
                None => RuleBndrChirho::RuleBndrChirho(name_chirho),
                Some(type_chirho) => {
                    RuleBndrChirho::RuleBndrSigChirho(name_chirho, pat_sig_type_chirho(type_chirho))
                }
            })
        })
        .collect();
    RuleBndrsChirho {
        type_vars_chirho,
        term_vars_chirho,
    }
}

/// `checkRuleTyVarBndrNames`: `family` and `role` are words of types.
pub fn check_rule_type_vars_chirho(
    p_chirho: &mut PStateChirho<'_>,
    vars_chirho: &[LRuleVarChirho],
) -> PResultChirho<()> {
    for var_chirho in vars_chirho {
        let name_chirho = var_chirho.node_chirho.0;
        let text_chirho = name_chirho.node_chirho.text_chirho();
        if matches!(text_chirho, "family" | "role") {
            return p_chirho.fatal_about_chirho(
                name_chirho.span_chirho,
                PsErrorChirho::PsErrParseErrorOnInputChirho,
                text_chirho,
            );
        }
    }
    Ok(())
}

/// `mkSpecSig`: `{-# SPECIALISE e :: t1, t2 #-}`.
pub fn specialise_chirho(
    p_chirho: &mut PStateChirho<'_>,
    pragma_chirho: InlinePragmaChirho,
    binders_chirho: Option<RuleBndrsChirho<PsChirho>>,
    expression_chirho: LExprChirho,
    types_chirho: LChirho<Vec<LSigTypeChirho>>,
) -> PResultChirho<SigChirho<PsChirho>> {
    let at_chirho = types_chirho.span_chirho;
    let mut types_chirho = types_chirho.node_chirho;
    if types_chirho.len() > 1 {
        if binders_chirho.is_none()
            && let HsExprChirho::HsVarChirho(name_chirho) = &expression_chirho.node_chirho
        {
            return Ok(SigChirho::SpecSigChirho(
                *name_chirho,
                types_chirho,
                pragma_chirho,
            ));
        }
        return p_chirho.fatal_chirho(
            at_chirho,
            PsErrorChirho::PsErrSpecExprMultipleTypeAscriptionChirho,
        );
    }
    let expression_chirho = match types_chirho.pop() {
        None => expression_chirho,
        Some(type_chirho) => LChirho::boxed_chirho(
            cover_chirho(expression_chirho.span_chirho, type_chirho.span_chirho),
            HsExprChirho::ExprWithTySigChirho(
                expression_chirho,
                HsWildCardBndrsChirho {
                    ext_chirho: (),
                    body_chirho: type_chirho,
                },
            ),
        ),
    };
    Ok(SigChirho::SpecSigEChirho(
        (),
        binders_chirho.unwrap_or_else(|| rule_binders_chirho(None, Vec::new())),
        expression_chirho,
        pragma_chirho,
    ))
}

/// `mkInlinePragma`: without a phase, `NOINLINE` holds in none and the others in all.
pub fn inline_pragma_chirho(
    (spec_chirho, rule_chirho): (InlineSpecChirho, RuleMatchInfoChirho),
    activation_chirho: Option<ActivationChirho>,
) -> InlinePragmaChirho {
    InlinePragmaChirho {
        spec_chirho,
        activation_chirho: activation_chirho.unwrap_or(match spec_chirho {
            InlineSpecChirho::NoInlineChirho | InlineSpecChirho::OpaqueChirho => {
                ActivationChirho::NeverActiveChirho
            }
            _ => ActivationChirho::AlwaysActiveChirho,
        }),
        rule_chirho,
    }
}

/// `checkPrecP`: a precedence is 0 to 9, and -1 for `->` alone, as `GHC.Prim` declares it.
pub fn check_precedence_chirho(
    p_chirho: &mut PStateChirho<'_>,
    precedence_chirho: LChirho<i32>,
    names_chirho: &[LNameChirho],
) -> PResultChirho<()> {
    let arrow_chirho = RdrNameChirho::wired_chirho(WiredThingChirho::FunTyConChirho);
    if (0..=FixityChirho::MAX_PRECEDENCE_CHIRHO).contains(&precedence_chirho.node_chirho)
        || names_chirho
            .iter()
            .all(|name_chirho| name_chirho.node_chirho == arrow_chirho)
    {
        return Ok(());
    }
    p_chirho.fatal_chirho(
        precedence_chirho.span_chirho,
        PsErrorChirho::PsErrPrecedenceOutOfRangeChirho,
    )
}
