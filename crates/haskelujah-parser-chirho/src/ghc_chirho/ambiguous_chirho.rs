// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Phrases whose kind shows only when more of the source is read. `f x` begins a pattern
//! when `<-` follows, an equation when `=` follows, and is an expression otherwise; under
//! `proc` it may be an arrow command.
//!
//! GHC keeps such a phrase as a function over the three kinds (`ECP`, class `DisambECP` in
//! `compiler/GHC/Parser/PostProcess.hs`). Here it is a tree with one node for each method
//! of that class, and the three instances are three functions that read it:
//! `expression_chirho`, `command_chirho` and `pattern_chirho`. The class `DisambTD`, for a
//! phrase that is a type or a constructor being declared, is treated the same way.
//! workflow: next-pipeline-chirho/front-end-chirho/parse-chirho (ambiguous phrases)

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BoxLChirho, BoxityChirho, FieldLabelChirho, FieldOccChirho, GRHSChirho, GRHSsChirho,
    HsBindChirho, HsCmdChirho, HsDeclChirho, HsExprChirho, HsFieldBindChirho,
    HsForAllTelescopeChirho, HsLamVariantChirho, HsLitChirho, HsLocalBindsChirho, HsMultAnnChirho,
    HsTyVarBndrChirho, HsTypeChirho, HsUntypedSpliceChirho, LChirho, LGRHSChirho, LHsContextChirho,
    LHsSigTypeChirho, LMatchChirho, LStmtChirho, MatchChirho, ModuleNameChirho, NameSpaceChirho,
    OverLitValChirho, PatChirho, PromotionFlagChirho, PsChirho, RdrNameChirho, SigChirho,
    SrcUnpackednessChirho, StmtChirho,
};

use super::message_chirho::PResultChirho;

// The tree of a parsed source, with the places that GHC gives its nodes.
pub type LExprChirho = BoxLChirho<HsExprChirho<PsChirho>>;
pub type LCmdChirho = BoxLChirho<HsCmdChirho<PsChirho>>;
pub type LPatternChirho = BoxLChirho<PatChirho<PsChirho>>;
pub type LTypeChirho = BoxLChirho<HsTypeChirho<PsChirho>>;
pub type LSigTypeChirho = LHsSigTypeChirho<PsChirho>;
pub type LContextChirho = LHsContextChirho<PsChirho>;
pub type LBinderChirho<Flag> = LChirho<HsTyVarBndrChirho<Flag, PsChirho>>;
pub type TelescopeChirho = HsForAllTelescopeChirho<PsChirho>;
pub type LNameChirho = LChirho<RdrNameChirho>;
pub type LDeclChirho = LChirho<HsDeclChirho<PsChirho>>;
pub type LBindingChirho = LChirho<HsBindChirho<PsChirho>>;
pub type LSignatureChirho = LChirho<SigChirho<PsChirho>>;
pub type LocalsChirho = HsLocalBindsChirho<PsChirho>;
pub type LMatchesChirho<Body> = LChirho<Vec<LMatchChirho<PsChirho, Body>>>;
pub type LStatementChirho<Body> = LStmtChirho<PsChirho, Body>;
pub type LStatementsChirho<Body> = LChirho<Vec<LStatementChirho<Body>>>;
pub type RightSidesChirho<Body> = GRHSsChirho<PsChirho, Body>;
pub type LRightSideChirho<Body> = LGRHSChirho<PsChirho, Body>;

pub type LEcpChirho = BoxLChirho<EcpChirho>;

/// An expression, a command or a pattern: GHC's `ECP`.
pub enum EcpChirho {
    /// What can only be an expression.
    ExpChirho(HsExprChirho<PsChirho>),
    /// What can only be a command.
    CmdChirho(HsCmdChirho<PsChirho>),
    /// What can only be a pattern.
    PatChirho(PatChirho<PsChirho>),
    LetChirho(LocalsChirho, LEcpChirho),
    OpAppChirho(LEcpChirho, InfixOpChirho, LEcpChirho),
    CaseChirho(LExprChirho, LMatchesChirho<LEcpChirho>),
    LamChirho(HsLamVariantChirho, LMatchesChirho<LEcpChirho>),
    AppChirho(LEcpChirho, LEcpChirho),
    AppTypeChirho(LEcpChirho, LTypeChirho),
    IfChirho {
        condition_chirho: LExprChirho,
        then_chirho: LEcpChirho,
        else_chirho: LEcpChirho,
        /// Whether a semicolon stands before the `then` or the `else`.
        semicolons_chirho: bool,
    },
    DoChirho(Option<ModuleNameChirho>, LStatementsChirho<LEcpChirho>),
    ParChirho(LEcpChirho),
    VarChirho(LNameChirho),
    LitChirho(HsLitChirho),
    OverLitChirho(OverLitValChirho),
    WildCardChirho,
    TySigChirho(LEcpChirho, LTypeChirho),
    ExplicitListChirho(Vec<LEcpChirho>),
    SpliceChirho(HsUntypedSpliceChirho<PsChirho>),
    RecordChirho(LEcpChirho, FbindsChirho<LEcpChirho>),
    NegAppChirho(LEcpChirho),
    /// `op e` between parentheses.
    SectionRChirho(InfixOpChirho, LEcpChirho),
    ArrowChirho(LEcpChirho, HsMultAnnChirho<LEcpChirho>, LEcpChirho),
    ForallChirho(TelescopeChirho, LEcpChirho),
    QualChirho(LEcpChirho, LEcpChirho),
    AsPatChirho(LNameChirho, LEcpChirho),
    LazyPatChirho(LEcpChirho),
    BangPatChirho(LEcpChirho),
    SumOrTupleChirho(BoxityChirho, SumOrTupleChirho<LEcpChirho>),
    EmbTyChirho(LTypeChirho),
}

/// An operator between two phrases: `DisambInfixOp`.
#[derive(Clone, Copy, Debug)]
pub enum InfixOpChirho {
    NameChirho(LNameChirho),
    /// `` `_` ``.
    HoleChirho(SpanChirho),
}

/// What stands between tuple parentheses.
pub enum SumOrTupleChirho<B> {
    SumChirho {
        /// Which alternative, counted from one.
        tag_chirho: usize,
        arity_chirho: usize,
        body_chirho: B,
    },
    /// An absent component makes the tuple a section.
    TupleChirho(Vec<Option<B>>),
}

/// One field between the braces of a record.
pub enum FbindChirho<B> {
    FieldChirho(LChirho<HsFieldBindChirho<LChirho<FieldOccChirho<PsChirho>>, B>>),
    /// `x.y.z = e`, which only an update has.
    ProjectionChirho(LChirho<HsFieldBindChirho<LChirho<Vec<LChirho<FieldLabelChirho>>>, B>>),
}

pub struct FbindsChirho<B> {
    pub fields_chirho: Vec<FbindChirho<B>>,
    /// Where `..` stands.
    pub dotdot_chirho: Option<SpanChirho>,
}

pub type LTypeTreeChirho = BoxLChirho<TypeTreeChirho>;

/// A type, or the constructor a declaration makes: `DisambTD`.
pub enum TypeTreeChirho {
    HeadChirho(HsTypeChirho<PsChirho>),
    /// An operator with nothing before it, which is an error once the whole type is read.
    OperatorChirho(LNameChirho),
    AppChirho(LTypeTreeChirho, LTypeChirho),
    /// `t @k`, with the place of the `@`.
    AppKindChirho(LTypeTreeChirho, SpanChirho, LTypeChirho),
    OpChirho(
        PromotionFlagChirho,
        LTypeTreeChirho,
        LNameChirho,
        LTypeTreeChirho,
    ),
    /// `{-# UNPACK #-} t`.
    UnpackednessChirho(LChirho<SrcUnpackednessChirho>, LTypeTreeChirho),
}

/// The value of a field written alone, `C { x }`: `pun_RDR`.
pub fn pun_name_chirho() -> RdrNameChirho {
    RdrNameChirho::unqual_chirho(NameSpaceChirho::VarNameChirho, "pun-right-hand-side")
}

impl<B> FbindChirho<B> {
    pub fn try_map_chirho<C>(
        self,
        change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
    ) -> PResultChirho<FbindChirho<C>> {
        Ok(match self {
            Self::FieldChirho(field_chirho) => {
                FbindChirho::FieldChirho(try_map_field_chirho(field_chirho, change_chirho)?)
            }
            Self::ProjectionChirho(field_chirho) => {
                FbindChirho::ProjectionChirho(try_map_field_chirho(field_chirho, change_chirho)?)
            }
        })
    }
}

fn try_map_field_chirho<Lhs, B, C>(
    field_chirho: LChirho<HsFieldBindChirho<Lhs, B>>,
    change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
) -> PResultChirho<LChirho<HsFieldBindChirho<Lhs, C>>> {
    let LChirho {
        span_chirho,
        node_chirho,
    } = field_chirho;
    Ok(LChirho::new_chirho(
        span_chirho,
        HsFieldBindChirho {
            lhs_chirho: node_chirho.lhs_chirho,
            rhs_chirho: change_chirho(node_chirho.rhs_chirho)?,
            pun_chirho: node_chirho.pun_chirho,
        },
    ))
}

/// Reads the bodies of alternatives.
pub fn try_map_matches_chirho<B, C>(
    matches_chirho: LMatchesChirho<B>,
    change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
) -> PResultChirho<LMatchesChirho<C>> {
    let mut changed_chirho = Vec::with_capacity(matches_chirho.node_chirho.len());
    for match_chirho in matches_chirho.node_chirho {
        let MatchChirho {
            context_chirho,
            patterns_chirho,
            grhss_chirho,
        } = match_chirho.node_chirho;
        changed_chirho.push(LChirho::new_chirho(
            match_chirho.span_chirho,
            MatchChirho {
                context_chirho,
                patterns_chirho,
                grhss_chirho: GRHSsChirho {
                    alternatives_chirho: try_map_right_sides_chirho(
                        grhss_chirho.alternatives_chirho,
                        change_chirho,
                    )?,
                    locals_chirho: grhss_chirho.locals_chirho,
                },
            },
        ));
    }
    Ok(LChirho::new_chirho(
        matches_chirho.span_chirho,
        changed_chirho,
    ))
}

/// Reads the bodies of guarded right-hand sides.
pub fn try_map_right_sides_chirho<B, C>(
    sides_chirho: Vec<LRightSideChirho<B>>,
    change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
) -> PResultChirho<Vec<LRightSideChirho<C>>> {
    sides_chirho
        .into_iter()
        .map(|side_chirho| {
            Ok(LChirho::new_chirho(
                side_chirho.span_chirho,
                GRHSChirho {
                    guards_chirho: side_chirho.node_chirho.guards_chirho,
                    body_chirho: change_chirho(side_chirho.node_chirho.body_chirho)?,
                },
            ))
        })
        .collect()
}

/// Reads the bodies of the statements of a `do`. The statements only a comprehension has
/// hold expressions and stay as they are.
pub fn try_map_statements_chirho<B, C>(
    statements_chirho: LStatementsChirho<B>,
    change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
) -> PResultChirho<LStatementsChirho<C>> {
    let mut changed_chirho = Vec::with_capacity(statements_chirho.node_chirho.len());
    for statement_chirho in statements_chirho.node_chirho {
        changed_chirho.push(try_map_statement_chirho(statement_chirho, change_chirho)?);
    }
    Ok(LChirho::new_chirho(
        statements_chirho.span_chirho,
        changed_chirho,
    ))
}

pub fn try_map_statement_chirho<B, C>(
    statement_chirho: LStatementChirho<B>,
    change_chirho: &mut impl FnMut(B) -> PResultChirho<C>,
) -> PResultChirho<LStatementChirho<C>> {
    use StmtChirho as S;
    let changed_chirho = match statement_chirho.node_chirho {
        S::LastStmtChirho {
            body_chirho,
            stripped_chirho,
            return_chirho,
        } => S::LastStmtChirho {
            body_chirho: change_chirho(body_chirho)?,
            stripped_chirho,
            return_chirho,
        },
        S::BindStmtChirho {
            pattern_chirho,
            body_chirho,
            bind_chirho,
            fail_chirho,
        } => S::BindStmtChirho {
            pattern_chirho,
            body_chirho: change_chirho(body_chirho)?,
            bind_chirho,
            fail_chirho,
        },
        S::BodyStmtChirho {
            body_chirho,
            then_chirho,
            guard_chirho,
        } => S::BodyStmtChirho {
            body_chirho: change_chirho(body_chirho)?,
            then_chirho,
            guard_chirho,
        },
        S::LetStmtChirho(locals_chirho) => S::LetStmtChirho(locals_chirho),
        S::ParStmtChirho {
            blocks_chirho,
            zip_chirho,
            bind_chirho,
        } => S::ParStmtChirho {
            blocks_chirho,
            zip_chirho,
            bind_chirho,
        },
        S::TransStmtChirho {
            form_chirho,
            statements_chirho,
            binders_chirho,
            using_chirho,
            by_chirho,
            return_chirho,
            bind_chirho,
            fmap_chirho,
        } => S::TransStmtChirho {
            form_chirho,
            statements_chirho,
            binders_chirho,
            using_chirho,
            by_chirho,
            return_chirho,
            bind_chirho,
            fmap_chirho,
        },
        S::RecStmtChirho {
            statements_chirho,
            later_ids_chirho,
            rec_ids_chirho,
            bind_chirho,
            return_chirho,
            mfix_chirho,
        } => S::RecStmtChirho {
            statements_chirho: try_map_statements_chirho(statements_chirho, change_chirho)?,
            later_ids_chirho,
            rec_ids_chirho,
            bind_chirho,
            return_chirho,
            mfix_chirho,
        },
        S::XStmtChirho(never_chirho) => match never_chirho {},
    };
    Ok(LChirho::new_chirho(
        statement_chirho.span_chirho,
        changed_chirho,
    ))
}
