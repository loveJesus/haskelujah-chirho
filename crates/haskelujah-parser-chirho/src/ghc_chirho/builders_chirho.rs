// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the grammar's actions are written with: places and lists, names, and the small
//! trees and checks that GHC writes out in the actions themselves or keeps at the end of
//! `Parser.y`.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (making the parser)

use std::collections::VecDeque;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    ArithSeqInfoChirho, FamilyInfoChirho, FieldLabelChirho, FieldOccChirho, GRHSChirho,
    HsArrAppTypeChirho, HsBindChirho, HsCmdChirho, HsDeclChirho, HsDoFlavourChirho, HsExprChirho,
    HsModuleChirho, HsPatSynDetailsChirho, HsPatSynDirChirho, HsQuoteChirho, HsTextChirho,
    HsTypeChirho, HsUntypedSpliceChirho, HsWildCardBndrsChirho, InlineSpecChirho, InstDeclChirho,
    LChirho, LConDeclChirho, LIEChirho, LImportDeclChirho, LTyFamInstDeclChirho, ModuleNameChirho,
    NameSpaceChirho, ParStmtBlockChirho, PatChirho, PatSynBindChirho, PromotionFlagChirho,
    PsChirho, RdrNameChirho, RecordPatSynFieldChirho, RuleMatchInfoChirho, SigChirho, StmtChirho,
    SymbolChirho, TopLevelFlagChirho, TransFormChirho, WarningTxtChirho, WiredThingChirho,
    cover_chirho,
};
use num_bigint::BigInt;

use super::ambiguous_chirho::{
    EcpChirho, LDeclChirho, LEcpChirho, LExprChirho, LNameChirho, LPatternChirho, LRightSideChirho,
    LSigTypeChirho, LStatementChirho, LStatementsChirho, LTypeChirho, try_map_right_sides_chirho,
    try_map_statement_chirho,
};
use super::message_chirho::{PResultChirho, PsErrorChirho};
use super::post_process_chirho::declarations_chirho::{FamilyResultChirho, family_decl_chirho};
use super::post_process_chirho::expressions_chirho::expression_chirho;
use super::state_chirho::PStateChirho;
use super::token_chirho::QuasiQuoteChirho;

pub type LModuleChirho = LChirho<HsModuleChirho<PsChirho>>;
pub type ImportsChirho = Vec<LImportDeclChirho<PsChirho>>;
pub type ModuleBodyChirho = (ImportsChirho, Vec<LDeclChirho>);
pub type LImpExpsChirho = LChirho<Vec<LIEChirho<PsChirho>>>;

// Places and lists.

pub fn placed_chirho<T>(at_chirho: SpanChirho, node_chirho: T) -> LChirho<T> {
    LChirho::new_chirho(at_chirho, node_chirho)
}

/// For a list whose rule begins with itself.
pub fn push_chirho<T>(mut items_chirho: Vec<T>, item_chirho: T) -> Vec<T> {
    items_chirho.push(item_chirho);
    items_chirho
}

/// For a list whose rule ends with itself.
pub fn front_chirho<T>(item_chirho: T, mut items_chirho: VecDeque<T>) -> VecDeque<T> {
    items_chirho.push_front(item_chirho);
    items_chirho
}

/// The places that commas leave empty before what follows them in a tuple.
pub fn absent_parts_chirho<T>(
    count_chirho: usize,
    mut parts_chirho: VecDeque<Option<T>>,
) -> VecDeque<Option<T>> {
    for _ in 0..count_chirho {
        parts_chirho.push_front(None);
    }
    parts_chirho
}

// Names.

pub fn unqualified_chirho(
    at_chirho: SpanChirho,
    space_chirho: NameSpaceChirho,
    text_chirho: impl Into<SymbolChirho>,
) -> LNameChirho {
    placed_chirho(
        at_chirho,
        RdrNameChirho::unqual_chirho(space_chirho, text_chirho),
    )
}

pub fn qualified_chirho(
    at_chirho: SpanChirho,
    space_chirho: NameSpaceChirho,
    name_chirho: (SymbolChirho, SymbolChirho),
) -> LNameChirho {
    placed_chirho(
        at_chirho,
        RdrNameChirho::qual_chirho(space_chirho, name_chirho),
    )
}

pub fn wired_name_chirho(at_chirho: SpanChirho, thing_chirho: WiredThingChirho) -> LNameChirho {
    placed_chirho(at_chirho, RdrNameChirho::wired_chirho(thing_chirho))
}

// Numbers. What does not fit is as large as can be: the checks refuse it, where they look.

pub fn small_number_chirho(number_chirho: &BigInt) -> i32 {
    i32::try_from(number_chirho).unwrap_or(i32::MAX)
}

pub fn phase_chirho(number_chirho: &BigInt) -> u32 {
    u32::try_from(number_chirho).unwrap_or(u32::MAX)
}

// Modules and declarations.

pub fn module_chirho(
    at_chirho: SpanChirho,
    name_chirho: Option<LChirho<ModuleNameChirho>>,
    deprecation_chirho: Option<LChirho<WarningTxtChirho>>,
    exports_chirho: Option<LImpExpsChirho>,
    (imports_chirho, declarations_chirho): ModuleBodyChirho,
) -> LModuleChirho {
    placed_chirho(
        at_chirho,
        HsModuleChirho {
            name_chirho,
            deprecation_chirho,
            exports_chirho,
            imports_chirho,
            declarations_chirho,
        },
    )
}

/// A family that a class declares.
pub fn associated_family_chirho(
    p_chirho: &mut PStateChirho<'_>,
    info_chirho: FamilyInfoChirho<PsChirho>,
    head_chirho: LTypeChirho,
    result_chirho: FamilyResultChirho,
) -> PResultChirho<HsDeclChirho<PsChirho>> {
    let family_chirho = family_decl_chirho(
        p_chirho,
        info_chirho,
        TopLevelFlagChirho::NotTopLevelChirho,
        head_chirho,
        result_chirho,
    )?;
    Ok(HsDeclChirho::TyClDChirho(Box::new(family_chirho)))
}

pub fn type_instance_chirho(
    equation_chirho: LTyFamInstDeclChirho<PsChirho>,
) -> HsDeclChirho<PsChirho> {
    HsDeclChirho::InstDChirho(Box::new(InstDeclChirho::TyFamInstDChirho(
        equation_chirho.node_chirho,
    )))
}

/// `checkEmptyGADTs`.
pub fn check_empty_gadts_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    constructors_chirho: Vec<LConDeclChirho<PsChirho>>,
) -> Vec<LConDeclChirho<PsChirho>> {
    if constructors_chirho.is_empty() && !p_chirho.on_chirho(ExtensionChirho::GADTSyntaxChirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrIllegalWhereInDataDeclChirho);
    }
    constructors_chirho
}

/// `mkPatSynBind`.
pub fn pattern_synonym_chirho(
    (id_chirho, args_chirho): (LNameChirho, HsPatSynDetailsChirho<PsChirho>),
    definition_chirho: LPatternChirho,
    direction_chirho: HsPatSynDirChirho<PsChirho>,
) -> HsDeclChirho<PsChirho> {
    HsDeclChirho::ValDChirho(HsBindChirho::PatSynBindChirho(PatSynBindChirho {
        ext_chirho: (),
        id_chirho,
        args_chirho,
        definition_chirho,
        direction_chirho,
    }))
}

pub fn pattern_synonym_field_chirho(name_chirho: LNameChirho) -> RecordPatSynFieldChirho<PsChirho> {
    RecordPatSynFieldChirho {
        field_chirho: FieldOccChirho {
            ext_chirho: (),
            label_chirho: name_chirho,
        },
        pat_var_chirho: name_chirho,
    }
}

pub fn signature_decl_chirho(
    at_chirho: SpanChirho,
    signature_chirho: SigChirho<PsChirho>,
) -> LDeclChirho {
    placed_chirho(at_chirho, HsDeclChirho::SigDChirho(signature_chirho))
}

pub fn type_signature_chirho(
    names_chirho: Vec<LNameChirho>,
    type_chirho: LSigTypeChirho,
) -> SigChirho<PsChirho> {
    SigChirho::TypeSigChirho(
        names_chirho,
        HsWildCardBndrsChirho {
            ext_chirho: (),
            body_chirho: type_chirho,
        },
    )
}

/// `getSPEC_INLINE`: `SPECIALISE INLINE` or `SPECIALISE NOINLINE`.
pub fn specialise_inline_chirho(inline_chirho: bool) -> (InlineSpecChirho, RuleMatchInfoChirho) {
    let spec_chirho = if inline_chirho {
        InlineSpecChirho::InlineChirho
    } else {
        InlineSpecChirho::NoInlineChirho
    };
    (spec_chirho, RuleMatchInfoChirho::FunLikeChirho)
}

/// `getSCC`.
pub fn cost_centre_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    name_chirho: HsTextChirho,
) -> PResultChirho<HsTextChirho> {
    if name_chirho.0.contains(&u32::from(' ')) {
        return p_chirho.fatal_chirho(at_chirho, PsErrorChirho::PsErrSpaceInSCCChirho);
    }
    Ok(name_chirho)
}

// Types.

pub fn type_name_chirho(
    at_chirho: SpanChirho,
    promotion_chirho: PromotionFlagChirho,
    name_chirho: LNameChirho,
) -> LTypeChirho {
    LChirho::boxed_chirho(
        at_chirho,
        HsTypeChirho::HsTyVarChirho(promotion_chirho, name_chirho),
    )
}

pub fn splice_type_chirho(splice_chirho: LChirho<HsUntypedSpliceChirho<PsChirho>>) -> LTypeChirho {
    Box::new(
        splice_chirho.map_chirho(|splice_chirho| HsTypeChirho::HsSpliceTyChirho((), splice_chirho)),
    )
}

pub fn field_occurrence_chirho(name_chirho: LNameChirho) -> LChirho<FieldOccChirho<PsChirho>> {
    placed_chirho(
        name_chirho.span_chirho,
        FieldOccChirho {
            ext_chirho: (),
            label_chirho: name_chirho,
        },
    )
}

pub fn field_occurrences_chirho(
    names_chirho: Vec<LNameChirho>,
) -> Vec<LChirho<FieldOccChirho<PsChirho>>> {
    names_chirho
        .into_iter()
        .map(field_occurrence_chirho)
        .collect()
}

// Expressions.

/// What can be nothing but an expression.
pub fn sure_expression_chirho(
    at_chirho: SpanChirho,
    expression_chirho: HsExprChirho<PsChirho>,
) -> LEcpChirho {
    LChirho::boxed_chirho(at_chirho, EcpChirho::ExpChirho(expression_chirho))
}

pub fn quote_chirho(at_chirho: SpanChirho, quote_chirho: HsQuoteChirho<PsChirho>) -> LEcpChirho {
    sure_expression_chirho(
        at_chirho,
        HsExprChirho::HsUntypedBracketChirho((), quote_chirho),
    )
}

pub fn quasi_quote_chirho(quote_chirho: QuasiQuoteChirho) -> HsUntypedSpliceChirho<PsChirho> {
    let space_chirho = NameSpaceChirho::VarNameChirho;
    let quoter_chirho = match quote_chirho.module_chirho {
        Some(module_chirho) => qualified_chirho(
            quote_chirho.quoter_span_chirho,
            space_chirho,
            (module_chirho, quote_chirho.quoter_chirho),
        ),
        None => unqualified_chirho(
            quote_chirho.quoter_span_chirho,
            space_chirho,
            quote_chirho.quoter_chirho,
        ),
    };
    HsUntypedSpliceChirho::HsQuasiQuoteChirho(
        quoter_chirho,
        placed_chirho(quote_chirho.text_span_chirho, quote_chirho.text_chirho),
    )
}

/// `f -< x` and its three relatives.
pub fn arrow_application_chirho(
    at_chirho: SpanChirho,
    arrow_chirho: LExprChirho,
    argument_chirho: LExprChirho,
    kind_chirho: HsArrAppTypeChirho,
    left_to_right_chirho: bool,
) -> LEcpChirho {
    LChirho::boxed_chirho(
        at_chirho,
        EcpChirho::CmdChirho(HsCmdChirho::HsCmdArrAppChirho {
            arrow_chirho,
            argument_chirho,
            kind_chirho,
            left_to_right_chirho,
        }),
    )
}

pub fn sequence_chirho(info_chirho: ArithSeqInfoChirho<PsChirho>) -> EcpChirho {
    EcpChirho::ExpChirho(HsExprChirho::ArithSeqChirho(None, info_chirho))
}

/// `DotFieldOcc`: the place of a field after a dot has the dot in it.
pub fn dotted_chirho(
    dot_chirho: SpanChirho,
    field_chirho: LChirho<FieldLabelChirho>,
) -> LChirho<FieldLabelChirho> {
    placed_chirho(
        cover_chirho(dot_chirho, field_chirho.span_chirho),
        field_chirho.node_chirho,
    )
}

/// The path `a.b.c` of an update.
pub fn field_path_chirho(
    first_chirho: LChirho<FieldLabelChirho>,
    dot_chirho: SpanChirho,
    rest_chirho: Vec<LChirho<FieldLabelChirho>>,
) -> Vec<LChirho<FieldLabelChirho>> {
    let mut rest_chirho = rest_chirho.into_iter();
    let second_chirho = rest_chirho
        .next()
        .map(|field_chirho| dotted_chirho(dot_chirho, field_chirho));
    std::iter::once(first_chirho)
        .chain(second_chirho)
        .chain(rest_chirho)
        .collect()
}

/// `mkHsProjUpdatePV` with a pun: `r{a.b}` gives the field the variable `b`.
pub fn last_field_chirho(path_chirho: &[LChirho<FieldLabelChirho>]) -> LEcpChirho {
    let name_chirho = path_chirho.last().map_or_else(
        || LChirho::no_place_chirho(SymbolChirho::from("")),
        |field_chirho| placed_chirho(field_chirho.span_chirho, field_chirho.node_chirho),
    );
    LChirho::boxed_chirho(
        name_chirho.span_chirho,
        EcpChirho::VarChirho(unqualified_chirho(
            name_chirho.span_chirho,
            NameSpaceChirho::VarNameChirho,
            name_chirho.node_chirho,
        )),
    )
}

/// `unguardedRHS`.
pub fn unguarded_chirho<Body>(at_chirho: SpanChirho, body_chirho: Body) -> LRightSideChirho<Body> {
    placed_chirho(
        at_chirho,
        GRHSChirho {
            guards_chirho: Vec::new(),
            body_chirho,
        },
    )
}

pub fn expression_sides_chirho(
    p_chirho: &mut PStateChirho<'_>,
    sides_chirho: Vec<LRightSideChirho<LEcpChirho>>,
) -> PResultChirho<Vec<LRightSideChirho<LExprChirho>>> {
    try_map_right_sides_chirho(sides_chirho, &mut |body_chirho| {
        expression_chirho(p_chirho, body_chirho)
    })
}

/// Several patterns between semicolons are one or-pattern.
pub fn or_pattern_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    mut patterns_chirho: VecDeque<LPatternChirho>,
) -> LPatternChirho {
    if patterns_chirho.len() == 1
        && let Some(pattern_chirho) = patterns_chirho.pop_front()
    {
        return pattern_chirho;
    }
    hint_or_pats_chirho(p_chirho, at_chirho);
    LChirho::boxed_chirho(at_chirho, PatChirho::OrPatChirho(patterns_chirho.into()))
}

// Statements.

pub fn expression_statement_chirho(
    p_chirho: &mut PStateChirho<'_>,
    statement_chirho: LStatementChirho<LEcpChirho>,
) -> PResultChirho<LStatementChirho<LExprChirho>> {
    try_map_statement_chirho(statement_chirho, &mut |body_chirho| {
        expression_chirho(p_chirho, body_chirho)
    })
}

/// `mkRecStmt`.
pub fn recursive_statement_chirho<Body>(
    statements_chirho: LStatementsChirho<Body>,
) -> StmtChirho<PsChirho, Body> {
    StmtChirho::RecStmtChirho {
        statements_chirho,
        later_ids_chirho: Vec::new(),
        rec_ids_chirho: Vec::new(),
        bind_chirho: (),
        return_chirho: (),
        mfix_chirho: (),
    }
}

/// `then f by e`, which works on all the statements before it.
pub struct TransformChirho {
    pub form_chirho: TransFormChirho,
    pub using_chirho: LExprChirho,
    pub by_chirho: Option<LExprChirho>,
}

/// `mkTransformStmt` and its relatives.
pub fn transform_statement_chirho(
    statements_chirho: Vec<LStatementChirho<LExprChirho>>,
    transform_chirho: TransformChirho,
) -> StmtChirho<PsChirho, LExprChirho> {
    StmtChirho::TransStmtChirho {
        form_chirho: transform_chirho.form_chirho,
        statements_chirho,
        binders_chirho: Vec::new(),
        using_chirho: transform_chirho.using_chirho,
        by_chirho: transform_chirho.by_chirho,
        return_chirho: (),
        bind_chirho: (),
        fmap_chirho: (),
    }
}

/// `flattenedpquals`: qualifiers between bars run beside each other.
pub fn parallel_statements_chirho(
    at_chirho: SpanChirho,
    mut groups_chirho: VecDeque<Vec<LStatementChirho<LExprChirho>>>,
) -> Vec<LStatementChirho<LExprChirho>> {
    if groups_chirho.len() == 1 {
        return groups_chirho.pop_front().unwrap_or_default();
    }
    let blocks_chirho = groups_chirho
        .into_iter()
        .map(|statements_chirho| ParStmtBlockChirho {
            statements_chirho,
            binders_chirho: Vec::new(),
            return_chirho: (),
        })
        .collect();
    vec![placed_chirho(
        at_chirho,
        StmtChirho::ParStmtChirho {
            blocks_chirho,
            zip_chirho: (),
            bind_chirho: (),
        },
    )]
}

/// `mkHsCompAnns`: a comprehension is a `do` that ends in its body.
pub fn comprehension_chirho(
    p_chirho: &PStateChirho<'_>,
    body_chirho: LExprChirho,
    mut statements_chirho: Vec<LStatementChirho<LExprChirho>>,
) -> EcpChirho {
    let flavour_chirho = if p_chirho.on_chirho(ExtensionChirho::MonadComprehensionsChirho) {
        HsDoFlavourChirho::MonadCompChirho
    } else {
        HsDoFlavourChirho::ListCompChirho
    };
    statements_chirho.push(placed_chirho(
        body_chirho.span_chirho,
        StmtChirho::LastStmtChirho {
            body_chirho,
            stripped_chirho: None,
            return_chirho: (),
        },
    ));
    let at_chirho = statements_chirho
        .iter()
        .fold(SpanChirho::DUMMY_CHIRHO, |span_chirho, statement_chirho| {
            cover_chirho(span_chirho, statement_chirho.span_chirho)
        });
    EcpChirho::ExpChirho(HsExprChirho::HsDoChirho(
        flavour_chirho,
        placed_chirho(at_chirho, statements_chirho),
    ))
}

// The checks of extensions: `hintLinear` and the others at the end of `Parser.y`.

pub fn hint_linear_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::LinearTypesChirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrLinearFunctionChirho);
    }
}

/// `looksLikeMult`: `a %m`, where a prefix occurrence would have been a multiplicity.
pub fn looks_like_mult_chirho(
    left_chirho: SpanChirho,
    operator_chirho: LNameChirho,
    right_chirho: SpanChirho,
) -> bool {
    let at_chirho = operator_chirho.span_chirho;
    operator_chirho.node_chirho.is_unqual_chirho()
        && operator_chirho.node_chirho.text_chirho() == "%"
        && left_chirho.end_chirho() != at_chirho.start_chirho()
        && at_chirho.end_chirho() == right_chirho.start_chirho()
}

pub fn hint_or_pats_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::OrPatternsChirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrIllegalOrPatChirho);
    }
}

pub fn hint_multi_way_if_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::MultiWayIfChirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrMultiWayIfChirho);
    }
}

pub fn hint_explicit_forall_chirho(p_chirho: &mut PStateChirho<'_>, at_chirho: SpanChirho) {
    if !p_chirho.on_chirho(ExtensionChirho::ExplicitForAllChirho) && !p_chirho.in_rule_pragma_chirho
    {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrExplicitForallChirho);
    }
}

/// `hintQualifiedDo`, and the module's name as the tree has it.
pub fn qualified_do_chirho(
    p_chirho: &mut PStateChirho<'_>,
    at_chirho: SpanChirho,
    module_chirho: Option<SymbolChirho>,
) -> Option<ModuleNameChirho> {
    if module_chirho.is_some() && !p_chirho.on_chirho(ExtensionChirho::QualifiedDoChirho) {
        p_chirho.error_chirho(at_chirho, PsErrorChirho::PsErrIllegalQualifiedDoChirho);
    }
    module_chirho.map(ModuleNameChirho)
}
