// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Expressions, commands, alternatives and statements as written:
//! `compiler/Language/Haskell/Syntax/Expr.hs`.

use super::basic_chirho::{
    BoxLChirho, BoxityChirho, LChirho, LexicalFixityChirho, SrcStrictnessChirho,
};
use super::binding_chirho::HsLocalBindsChirho;
use super::declaration_chirho::{HsGroupChirho, LHsDeclChirho};
use super::literal_chirho::{HsLitChirho, HsTextChirho, OverLitValChirho};
use super::name_chirho::ModuleNameChirho;
use super::pass_chirho::PassChirho;
use super::pattern_chirho::{HsFieldBindChirho, HsRecFieldsChirho, LPatChirho};
use super::rdr_name_chirho::RdrNameChirho;
use super::symbol_chirho::SymbolChirho;
use super::type_chirho::{
    FieldOccChirho, HsForAllTelescopeChirho, HsIPNameChirho, HsMultAnnChirho, LHsSigWcTypeChirho,
    LHsTypeChirho, LHsWcTypeChirho, LIdChirho, LIdOccChirho,
};

pub type LHsExprChirho<P> = BoxLChirho<HsExprChirho<P>>;
pub type LHsCmdChirho<P> = BoxLChirho<HsCmdChirho<P>>;
pub type LStmtChirho<P, Body> = LChirho<StmtChirho<P, Body>>;
pub type ExprLStmtChirho<P> = LStmtChirho<P, LHsExprChirho<P>>;
pub type CmdLStmtChirho<P> = LStmtChirho<P, LHsCmdChirho<P>>;
pub type LMatchChirho<P, Body> = LChirho<MatchChirho<P, Body>>;
pub type LGRHSChirho<P, Body> = LChirho<GRHSChirho<P, Body>>;
pub type HsRecordBindsChirho<P> = HsRecFieldsChirho<P, LHsExprChirho<P>>;
/// `.x.y = e` in an update through `getField` and `setField`.
pub type LHsRecUpdProjChirho<P> =
    LChirho<HsFieldBindChirho<LChirho<Vec<LChirho<FieldLabelChirho>>>, LHsExprChirho<P>>>;
pub type LHsRecUpdFieldChirho<P> =
    LChirho<HsFieldBindChirho<LChirho<FieldOccChirho<P>>, LHsExprChirho<P>>>;
/// The text of a field after a dot.
pub type FieldLabelChirho = SymbolChirho;

/// `HsOverLit`: a literal that stands for a call, `1` for `fromInteger 1`.
#[derive(Clone, Debug)]
pub struct HsOverLitChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XOverLitChirho,
    pub value_chirho: OverLitValChirho,
}

#[derive(Clone, Debug)]
pub enum HsExprChirho<P: PassChirho> {
    /// A variable or a constructor.
    HsVarChirho(LIdOccChirho<P>),
    /// `#label`.
    HsOverLabelChirho(HsTextChirho),
    HsIPVarChirho(HsIPNameChirho),
    HsOverLitChirho(HsOverLitChirho<P>),
    HsLitChirho(HsLitChirho),
    HsLamChirho(HsLamVariantChirho, MatchGroupChirho<P, LHsExprChirho<P>>),
    HsAppChirho(LHsExprChirho<P>, LHsExprChirho<P>),
    HsAppTypeChirho(LHsExprChirho<P>, LHsWcTypeChirho<P>),
    OpAppChirho(
        <P as PassChirho>::XOpAppChirho,
        LHsExprChirho<P>,
        LHsExprChirho<P>,
        LHsExprChirho<P>,
    ),
    NegAppChirho(LHsExprChirho<P>, <P as PassChirho>::SyntaxChirho),
    HsParChirho(LHsExprChirho<P>),
    /// `(e op)`.
    SectionLChirho(LHsExprChirho<P>, LHsExprChirho<P>),
    /// `(op e)`, the operator first.
    SectionRChirho(LHsExprChirho<P>, LHsExprChirho<P>),
    /// A tuple; an absent component makes it a section.
    ExplicitTupleChirho(Vec<Option<LHsExprChirho<P>>>, BoxityChirho),
    ExplicitSumChirho {
        /// Which alternative, counted from one.
        tag_chirho: usize,
        arity_chirho: usize,
        body_chirho: LHsExprChirho<P>,
    },
    HsCaseChirho(LHsExprChirho<P>, MatchGroupChirho<P, LHsExprChirho<P>>),
    HsIfChirho(LHsExprChirho<P>, LHsExprChirho<P>, LHsExprChirho<P>),
    HsMultiIfChirho(Vec<LGRHSChirho<P, LHsExprChirho<P>>>),
    HsLetChirho(Box<HsLocalBindsChirho<P>>, LHsExprChirho<P>),
    HsDoChirho(HsDoFlavourChirho, LChirho<Vec<ExprLStmtChirho<P>>>),
    ExplicitListChirho(Vec<LHsExprChirho<P>>),
    RecordConChirho {
        con_chirho: LChirho<<P as PassChirho>::ConLikeChirho>,
        fields_chirho: HsRecordBindsChirho<P>,
    },
    RecordUpdChirho {
        record_chirho: LHsExprChirho<P>,
        fields_chirho: LHsRecUpdFieldsChirho<P>,
    },
    /// `e.x`.
    HsGetFieldChirho(LHsExprChirho<P>, LChirho<FieldLabelChirho>),
    /// `(.x.y)`.
    HsProjectionChirho(Vec<LChirho<FieldLabelChirho>>),
    ExprWithTySigChirho(LHsExprChirho<P>, LHsSigWcTypeChirho<P>),
    /// `[a ..]`, with `fromListN` when lists are overloaded.
    ArithSeqChirho(
        Option<<P as PassChirho>::SyntaxChirho>,
        ArithSeqInfoChirho<P>,
    ),
    HsTypedBracketChirho(<P as PassChirho>::XBracketChirho, LHsExprChirho<P>),
    HsUntypedBracketChirho(<P as PassChirho>::XBracketChirho, HsQuoteChirho<P>),
    HsTypedSpliceChirho(<P as PassChirho>::XSpliceChirho, LHsExprChirho<P>),
    HsUntypedSpliceChirho(<P as PassChirho>::XSpliceChirho, HsUntypedSpliceChirho<P>),
    /// `proc p -> c`.
    HsProcChirho(LPatChirho<P>, LHsCmdTopChirho<P>),
    HsStaticChirho(<P as PassChirho>::XStaticChirho, LHsExprChirho<P>),
    /// `{-# SCC "name" #-} e`.
    HsPragSCCChirho(HsTextChirho, LHsExprChirho<P>),
    /// `type t` as an argument.
    HsEmbTyChirho(LHsWcTypeChirho<P>),
    /// `_`.
    HsHoleChirho(LChirho<RdrNameChirho>),
    /// `forall a. e`, `c => e` and `a -> b`: types written where an expression stands.
    HsForAllChirho(HsForAllTelescopeChirho<P>, LHsExprChirho<P>),
    HsQualChirho(LChirho<Vec<LHsExprChirho<P>>>, LHsExprChirho<P>),
    HsFunArrChirho(
        HsMultAnnChirho<LHsExprChirho<P>>,
        LHsExprChirho<P>,
        LHsExprChirho<P>,
    ),
    XExprChirho(<P as PassChirho>::XExprChirho),
}

/// The fields of a record update, by their names or through their labels.
#[derive(Clone, Debug)]
pub enum LHsRecUpdFieldsChirho<P: PassChirho> {
    RegularRecUpdFieldsChirho(
        <P as PassChirho>::XRecUpdLabelsChirho,
        Vec<LHsRecUpdFieldChirho<P>>,
    ),
    OverloadedRecUpdFieldsChirho(Vec<LHsRecUpdProjChirho<P>>),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HsLamVariantChirho {
    LamSingleChirho,
    LamCaseChirho,
    LamCasesChirho,
}

#[derive(Clone, Debug)]
pub enum HsCmdChirho<P: PassChirho> {
    /// `f -< x`, `f -<< x` and the same turned round.
    HsCmdArrAppChirho {
        arrow_chirho: LHsExprChirho<P>,
        argument_chirho: LHsExprChirho<P>,
        kind_chirho: HsArrAppTypeChirho,
        /// Whether the arrow stands on the left, as in `f -< x`.
        left_to_right_chirho: bool,
    },
    /// `(| e c1 ... cn |)`, or an operator between commands.
    HsCmdArrFormChirho(
        <P as PassChirho>::XCmdArrFormChirho,
        LHsExprChirho<P>,
        LexicalFixityChirho,
        Vec<LHsCmdTopChirho<P>>,
    ),
    HsCmdAppChirho(LHsCmdChirho<P>, LHsExprChirho<P>),
    HsCmdLamChirho(HsLamVariantChirho, MatchGroupChirho<P, LHsCmdChirho<P>>),
    HsCmdParChirho(LHsCmdChirho<P>),
    HsCmdCaseChirho(LHsExprChirho<P>, MatchGroupChirho<P, LHsCmdChirho<P>>),
    HsCmdIfChirho(
        <P as PassChirho>::SyntaxChirho,
        LHsExprChirho<P>,
        LHsCmdChirho<P>,
        LHsCmdChirho<P>,
    ),
    HsCmdLetChirho(Box<HsLocalBindsChirho<P>>, LHsCmdChirho<P>),
    HsCmdDoChirho(LChirho<Vec<CmdLStmtChirho<P>>>),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HsArrAppTypeChirho {
    /// `-<<`.
    HsHigherOrderAppChirho,
    /// `-<`.
    HsFirstOrderAppChirho,
}

/// `HsCmdTop`: a command that is an argument of a form, or the body of a `proc`.
#[derive(Clone, Debug)]
pub struct HsCmdTopChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XCmdTopChirho,
    pub command_chirho: LHsCmdChirho<P>,
}
pub type LHsCmdTopChirho<P> = LChirho<HsCmdTopChirho<P>>;

/// Whether the alternatives stand in the source or the compiler wrote them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OriginChirho {
    FromSourceChirho,
    GeneratedChirho,
}

#[derive(Clone, Debug)]
pub struct MatchGroupChirho<P: PassChirho, Body> {
    pub origin_chirho: OriginChirho,
    pub alternatives_chirho: LChirho<Vec<LMatchChirho<P, Body>>>,
}

#[derive(Clone, Debug)]
pub struct MatchChirho<P: PassChirho, Body> {
    pub context_chirho: HsMatchContextChirho<LIdChirho<P>>,
    pub patterns_chirho: LChirho<Vec<LPatChirho<P>>>,
    pub grhss_chirho: GRHSsChirho<P, Body>,
}

/// The right-hand sides of an equation or alternative, with its `where`.
#[derive(Clone, Debug)]
pub struct GRHSsChirho<P: PassChirho, Body> {
    pub alternatives_chirho: Vec<LGRHSChirho<P, Body>>,
    pub locals_chirho: HsLocalBindsChirho<P>,
}

#[derive(Clone, Debug)]
pub struct GRHSChirho<P: PassChirho, Body> {
    pub guards_chirho: Vec<ExprLStmtChirho<P>>,
    pub body_chirho: Body,
}

#[derive(Clone, Debug)]
pub enum StmtChirho<P: PassChirho, Body> {
    /// The last expression of a `do` or the head of a comprehension.
    LastStmtChirho {
        body_chirho: Body,
        /// What `return` was taken off the body, for `ApplicativeDo`: `Some(true)` for
        /// `return $ e`.
        stripped_chirho: Option<bool>,
        return_chirho: <P as PassChirho>::SyntaxChirho,
    },
    BindStmtChirho {
        pattern_chirho: LPatChirho<P>,
        body_chirho: Body,
        bind_chirho: <P as PassChirho>::SyntaxChirho,
        /// `fail`, for a pattern that can fail.
        fail_chirho: Option<<P as PassChirho>::SyntaxChirho>,
    },
    BodyStmtChirho {
        body_chirho: Body,
        then_chirho: <P as PassChirho>::SyntaxChirho,
        guard_chirho: <P as PassChirho>::SyntaxChirho,
    },
    LetStmtChirho(HsLocalBindsChirho<P>),
    /// The branches of a parallel comprehension.
    ParStmtChirho {
        blocks_chirho: Vec<ParStmtBlockChirho<P>>,
        zip_chirho: <P as PassChirho>::SyntaxChirho,
        bind_chirho: <P as PassChirho>::SyntaxChirho,
    },
    /// `then f by e` and `then group by e using f`.
    TransStmtChirho {
        form_chirho: TransFormChirho,
        statements_chirho: Vec<ExprLStmtChirho<P>>,
        binders_chirho: Vec<(<P as PassChirho>::IdChirho, <P as PassChirho>::IdChirho)>,
        using_chirho: LHsExprChirho<P>,
        by_chirho: Option<LHsExprChirho<P>>,
        return_chirho: <P as PassChirho>::SyntaxChirho,
        bind_chirho: <P as PassChirho>::SyntaxChirho,
        fmap_chirho: <P as PassChirho>::SyntaxChirho,
    },
    RecStmtChirho {
        statements_chirho: LChirho<Vec<LStmtChirho<P, Body>>>,
        later_ids_chirho: Vec<<P as PassChirho>::IdChirho>,
        rec_ids_chirho: Vec<<P as PassChirho>::IdChirho>,
        bind_chirho: <P as PassChirho>::SyntaxChirho,
        return_chirho: <P as PassChirho>::SyntaxChirho,
        mfix_chirho: <P as PassChirho>::SyntaxChirho,
    },
    XStmtChirho(<P as PassChirho>::XStmtChirho),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TransFormChirho {
    ThenFormChirho,
    GroupFormChirho,
}

#[derive(Clone, Debug)]
pub struct ParStmtBlockChirho<P: PassChirho> {
    pub statements_chirho: Vec<ExprLStmtChirho<P>>,
    pub binders_chirho: Vec<<P as PassChirho>::IdChirho>,
    pub return_chirho: <P as PassChirho>::SyntaxChirho,
}

#[derive(Clone, Debug)]
pub enum HsUntypedSpliceChirho<P: PassChirho> {
    HsUntypedSpliceExprChirho(LHsExprChirho<P>),
    HsQuasiQuoteChirho(LIdChirho<P>, LChirho<HsTextChirho>),
    XUntypedSpliceChirho(<P as PassChirho>::XUntypedSpliceChirho),
}

#[derive(Clone, Debug)]
pub enum HsQuoteChirho<P: PassChirho> {
    ExpBrChirho(LHsExprChirho<P>),
    PatBrChirho(LPatChirho<P>),
    DecBrLChirho(Vec<LHsDeclChirho<P>>),
    DecBrGChirho(Box<HsGroupChirho<P>>),
    TypBrChirho(LHsTypeChirho<P>),
    /// `'x` or `''T`; true for the first.
    VarBrChirho(bool, LIdChirho<P>),
}

#[derive(Clone, Debug)]
pub enum ArithSeqInfoChirho<P: PassChirho> {
    FromChirho(LHsExprChirho<P>),
    FromThenChirho(LHsExprChirho<P>, LHsExprChirho<P>),
    FromToChirho(LHsExprChirho<P>, LHsExprChirho<P>),
    FromThenToChirho(LHsExprChirho<P>, LHsExprChirho<P>, LHsExprChirho<P>),
}

/// Where a group of alternatives stands. `F` is the name of the function defined.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HsMatchContextChirho<F> {
    FunRhsChirho {
        fun_chirho: F,
        fixity_chirho: LexicalFixityChirho,
        strictness_chirho: SrcStrictnessChirho,
    },
    CaseAltChirho,
    LamAltChirho(HsLamVariantChirho),
    IfAltChirho,
    ArrowMatchCtxtChirho(HsArrowMatchContextChirho),
    PatBindRhsChirho,
    PatBindGuardsChirho,
    RecUpdChirho,
    StmtCtxtChirho(Box<HsStmtContextChirho<F>>),
    ThPatSpliceChirho,
    ThPatQuoteChirho,
    PatSynChirho,
    LazyPatCtxChirho,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HsStmtContextChirho<F> {
    HsDoStmtChirho(HsDoFlavourChirho),
    PatGuardChirho(HsMatchContextChirho<F>),
    ParStmtCtxtChirho(Box<HsStmtContextChirho<F>>),
    TransStmtCtxtChirho(Box<HsStmtContextChirho<F>>),
    ArrowExprChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HsArrowMatchContextChirho {
    ProcExprChirho,
    ArrowCaseAltChirho,
    ArrowLamAltChirho(HsLamVariantChirho),
}

/// Which kind of `do`, with the module of a qualified one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HsDoFlavourChirho {
    DoExprChirho(Option<ModuleNameChirho>),
    MDoExprChirho(Option<ModuleNameChirho>),
    GhciStmtCtxtChirho,
    ListCompChirho,
    MonadCompChirho,
}

impl<P: PassChirho, Body> MatchGroupChirho<P, Body> {
    /// `mkMatchGroup` for alternatives of the source.
    pub fn from_source_chirho(alternatives_chirho: LChirho<Vec<LMatchChirho<P, Body>>>) -> Self {
        Self {
            origin_chirho: OriginChirho::FromSourceChirho,
            alternatives_chirho,
        }
    }
}
