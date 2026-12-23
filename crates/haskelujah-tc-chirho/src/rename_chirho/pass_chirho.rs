// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the renamer adds to the tree: the instances for `GhcRn` of
//! `compiler/GHC/Hs/{Binds,Decls,Expr,Pat,Type}.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    BoxLChirho, ExprLStmtChirho, FixityChirho, HsDoFlavourChirho, HsExprChirho, LChirho,
    LHsBindChirho, LHsDeclChirho, LHsExprChirho, LHsTypeChirho, LPatChirho, LSigChirho, NameChirho,
    PassChirho, PatChirho, PsChirho, RdrNameChirho, StmtChirho, WithUserRdrChirho,
};

use super::reader_chirho::{ConLikeNameChirho, GreChirho, NameSetChirho, ThLevelIndexChirho};
use crate::checker_chirho::types_chirho::TypeChirho;

/// The source with its names looked up: `GhcRn`.
#[derive(Clone, Debug)]
pub enum RnChirho {}

/// `SyntaxExprRn`; nothing where the notation needs no operation.
pub type SyntaxExprRnChirho = Option<Box<HsExprChirho<RnChirho>>>;

/// `OverLitRn`: the function a literal goes through, and whether that is the one in scope
/// rather than the standard one.
#[derive(Clone, Copy, Debug)]
pub struct OverLitRnChirho {
    pub ol_rebindable_chirho: bool,
    pub ol_from_fun_chirho: NameChirho,
}

/// `HsRecUpdParent`: records a record update may be of: its fields among those of each
/// name, and the constructors that have all of them.
#[derive(Clone, Debug)]
pub struct RnRecUpdParentChirho {
    pub rn_rec_upd_labels_chirho: Vec<GreChirho>,
    pub rn_rec_upd_cons_chirho: Vec<ConLikeNameChirho>,
}

/// `HsPSRn`: what the signature of a pattern binds.
#[derive(Clone, Default, Debug)]
pub struct HsPsRnChirho {
    /// Named wildcards.
    pub hsps_nwcs_chirho: Vec<NameChirho>,
    /// Type variables bound without saying so.
    pub hsps_imp_tvs_chirho: Vec<NameChirho>,
}

/// `HsTyPatRn`: what a type pattern binds.
#[derive(Clone, Default, Debug)]
pub struct HsTyPatRnChirho {
    pub hstp_nwcs_chirho: Vec<NameChirho>,
    /// In the kinds of its variables.
    pub hstp_imp_tvs_chirho: Vec<NameChirho>,
    /// The variables themselves.
    pub hstp_exp_tvs_chirho: Vec<NameChirho>,
}

/// `NValBinds`: bindings in dependency order, with whether each group is recursive.
#[derive(Clone, Default, Debug)]
pub struct NValBindsChirho {
    pub groups_chirho: Vec<(bool, Vec<LHsBindChirho<RnChirho>>)>,
    pub signatures_chirho: Vec<LSigChirho<RnChirho>>,
}

/// `DataDeclRn`, and the free variables of the other type declarations.
#[derive(Clone, Default, Debug)]
pub struct TyClRnChirho {
    /// Whether a data declaration gives its whole kind.
    pub tcd_data_cusk_chirho: bool,
    pub tcd_fvs_chirho: NameSetChirho,
}

/// `HsRuleRn`.
#[derive(Clone, Default, Debug)]
pub struct HsRuleRnChirho {
    pub lhs_fvs_chirho: NameSetChirho,
    pub rhs_fvs_chirho: NameSetChirho,
}

/// `UntypedSpliceFlavour`: what a splice stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UntypedSpliceFlavourChirho {
    ExpChirho,
    PatChirho,
    TypeChirho,
    DeclChirho,
}

/// `PendingRnSplice`: a splice inside a quotation, and the name its place got.
#[derive(Clone, Debug)]
pub struct PendingRnSpliceChirho {
    pub flavour_chirho: UntypedSpliceFlavourChirho,
    pub name_chirho: NameChirho,
    pub expression_chirho: LHsExprChirho<RnChirho>,
}

/// `HsUntypedSpliceResult` and `XTypedSplice`: what became of a splice.
#[derive(Clone, Debug)]
pub enum SpliceRnChirho {
    /// A typed splice at the top: the checker runs it.
    TypedTopChirho,
    /// Inside a quotation: it waits under this name.
    NestedChirho(NameChirho),
    /// What an expression splice gave.
    ExpressionChirho(LHsExprChirho<RnChirho>),
    /// What a pattern splice gave; its names are bound where the splice stands.
    PatternChirho(LPatChirho<RnChirho>),
    /// What a type splice gave.
    TypeChirho(LHsTypeChirho<RnChirho>),
}

/// `HsImplicitLiftSplice`: a variable of an outer level inside a quotation, which `lift`
/// has to carry in.
#[derive(Clone, Debug)]
pub struct HsImplicitLiftSpliceChirho {
    pub bind_levels_chirho: Vec<ThLevelIndexChirho>,
    pub used_level_chirho: ThLevelIndexChirho,
    pub gre_chirho: Option<GreChirho>,
    pub id_chirho: LChirho<WithUserRdrChirho>,
}

/// `HsThingRn`: the source an expression was made from.
#[derive(Clone, Debug)]
pub enum HsThingRnChirho {
    OrigExprChirho(Box<HsExprChirho<RnChirho>>),
    OrigStmtChirho(
        Box<StmtChirho<RnChirho, LHsExprChirho<RnChirho>>>,
        HsDoFlavourChirho,
    ),
    OrigPatChirho(LPatChirho<RnChirho>),
}

/// `XXExprGhcRn`: expressions only the renamer makes.
#[derive(Clone, Debug)]
pub enum XExprRnChirho {
    /// `ExpandedThingRn`: notation, and what it stands for.
    ExpandedChirho {
        original_chirho: HsThingRnChirho,
        expanded_chirho: Box<HsExprChirho<RnChirho>>,
    },
    /// `PopErrCtxt`: messages about the inside leave out the innermost context.
    PopErrCtxtChirho(LHsExprChirho<RnChirho>),
    /// `HsRecSelRn`: a record field used as a function.
    RecSelChirho(RdrNameChirho, NameChirho),
    /// `HsImplicitLiftSplice` in a typed quotation.
    TypedLiftChirho(HsImplicitLiftSpliceChirho),
}

/// `HsPatExpansion`: notation in a pattern, and what it stands for.
#[derive(Clone, Debug)]
pub struct HsPatExpansionChirho {
    pub original_chirho: Box<PatChirho<RnChirho>>,
    pub expanded_chirho: Box<PatChirho<RnChirho>>,
}

/// `ApplicativeStmt`: statements that do not need each other's results. Each has the
/// operation before it, except the first.
#[derive(Clone, Debug)]
pub struct ApplicativeStmtChirho {
    pub arguments_chirho: Vec<(SyntaxExprRnChirho, ApplicativeArgChirho)>,
    /// `join`, if the body needs it.
    pub join_chirho: Option<SyntaxExprRnChirho>,
}

/// `ApplicativeArg`.
#[derive(Clone, Debug)]
pub enum ApplicativeArgChirho {
    /// `ApplicativeArgOne`: `pattern <- expression`.
    OneChirho {
        fail_chirho: Option<SyntaxExprRnChirho>,
        pattern_chirho: LPatChirho<RnChirho>,
        expression_chirho: LHsExprChirho<RnChirho>,
        /// The source has only the expression.
        is_body_stmt_chirho: bool,
    },
    /// `ApplicativeArgMany`: `pattern <- do { statements; return pattern }`.
    ManyChirho {
        statements_chirho: Vec<ExprLStmtChirho<RnChirho>>,
        final_expr_chirho: Box<HsExprChirho<RnChirho>>,
        pattern_chirho: LPatChirho<RnChirho>,
        flavour_chirho: HsDoFlavourChirho,
    },
}

impl PassChirho for RnChirho {
    type IdChirho = NameChirho;
    type OccurrenceChirho = WithUserRdrChirho;
    type ConLikeChirho = WithUserRdrChirho;
    type SyntaxChirho = SyntaxExprRnChirho;
    type XOverLitChirho = OverLitRnChirho;
    type XOpAppChirho = FixityChirho;
    type XFieldOccChirho = RdrNameChirho;
    type XRecUpdLabelsChirho = Vec<RnRecUpdParentChirho>;
    type XWildCardsChirho = Vec<NameChirho>;
    type XPatSigChirho = HsPsRnChirho;
    type XTyPatChirho = HsTyPatRnChirho;
    type XQTvsChirho = Vec<NameChirho>;
    type XOuterImplicitChirho = Vec<NameChirho>;
    type XBindChirho = NameSetChirho;
    type XValBindsChirho = NValBindsChirho;
    type XSpecSigEChirho = NameChirho;
    type XTyClChirho = TyClRnChirho;
    type XTyClGroupChirho = NameSetChirho;
    type XRuleChirho = HsRuleRnChirho;
    type XStaticChirho = NameSetChirho;
    type XBracketChirho = Vec<PendingRnSpliceChirho>;
    type XSpliceChirho = SpliceRnChirho;
    type XUntypedSpliceChirho = HsImplicitLiftSpliceChirho;
    type XCmdTopChirho = Vec<(NameChirho, HsExprChirho<RnChirho>)>;
    type XCmdArrFormChirho = Option<FixityChirho>;
    type XViewPatChirho = Option<BoxLChirho<HsExprChirho<RnChirho>>>;
    type XExprChirho = XExprRnChirho;
    type XPatChirho = HsPatExpansionChirho;
    type XStmtChirho = ApplicativeStmtChirho;
    type XTypeChirho = TypeChirho;
}

/// What running a declaration splice, or parsing one, gives the renamer to go on with.
pub type SplicedDeclsChirho = Vec<LHsDeclChirho<PsChirho>>;
