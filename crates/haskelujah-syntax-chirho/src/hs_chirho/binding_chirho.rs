// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Bindings and signatures as written: `compiler/Language/Haskell/Syntax/Binds.hs`.

use super::basic_chirho::{
    BooleanFormulaChirho, FixityChirho, HsConDetailsChirho, InlinePragmaChirho, LChirho,
};
use super::expression_chirho::{GRHSsChirho, LHsExprChirho, MatchGroupChirho};
use super::literal_chirho::HsTextChirho;
use super::pass_chirho::PassChirho;
use super::pattern_chirho::LPatChirho;
use super::type_chirho::{
    FieldOccChirho, HsIPNameChirho, HsMultAnnChirho, HsPatSigTypeChirho, LHsSigTypeChirho,
    LHsSigWcTypeChirho, LHsTyVarBndrChirho, LHsTypeChirho, LIdChirho,
};

pub type LHsBindChirho<P> = LChirho<HsBindChirho<P>>;
pub type LHsBindsChirho<P> = Vec<LHsBindChirho<P>>;
pub type LSigChirho<P> = LChirho<SigChirho<P>>;
pub type LRuleBndrChirho<P> = LChirho<RuleBndrChirho<P>>;
pub type HsPatSynDetailsChirho<P> =
    HsConDetailsChirho<LIdChirho<P>, Vec<RecordPatSynFieldChirho<P>>>;

/// What `let` or `where` binds.
#[derive(Clone, Debug)]
pub enum HsLocalBindsChirho<P: PassChirho> {
    HsValBindsChirho(HsValBindsChirho<P>),
    /// `let ?x = e`.
    HsIPBindsChirho(Vec<LIPBindChirho<P>>),
    EmptyLocalBindsChirho,
}

#[derive(Clone, Debug)]
pub enum HsValBindsChirho<P: PassChirho> {
    /// As written.
    ValBindsChirho(LHsBindsChirho<P>, Vec<LSigChirho<P>>),
    /// In dependency order, after renaming.
    XValBindsChirho(<P as PassChirho>::XValBindsChirho),
}

#[derive(Clone, Debug)]
pub enum HsBindChirho<P: PassChirho> {
    /// A function, or a variable without patterns: all its equations.
    FunBindChirho {
        ext_chirho: <P as PassChirho>::XBindChirho,
        id_chirho: LIdChirho<P>,
        matches_chirho: MatchGroupChirho<P, LHsExprChirho<P>>,
    },
    PatBindChirho {
        ext_chirho: <P as PassChirho>::XBindChirho,
        lhs_chirho: LPatChirho<P>,
        multiplicity_chirho: HsMultAnnChirho<LHsTypeChirho<P>>,
        rhs_chirho: GRHSsChirho<P, LHsExprChirho<P>>,
    },
    PatSynBindChirho(PatSynBindChirho<P>),
}

#[derive(Clone, Debug)]
pub struct PatSynBindChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XBindChirho,
    pub id_chirho: LIdChirho<P>,
    pub args_chirho: HsPatSynDetailsChirho<P>,
    pub definition_chirho: LPatChirho<P>,
    pub direction_chirho: HsPatSynDirChirho<P>,
}

#[derive(Clone, Debug)]
pub enum HsPatSynDirChirho<P: PassChirho> {
    /// `pattern P x <- p`.
    UnidirectionalChirho,
    /// `pattern P x = p`.
    ImplicitBidirectionalChirho,
    /// `pattern P x <- p where P x = e`.
    ExplicitBidirectionalChirho(MatchGroupChirho<P, LHsExprChirho<P>>),
}

/// A field of a record pattern synonym: its label, and the variable of the pattern it
/// selects.
#[derive(Clone, Debug)]
pub struct RecordPatSynFieldChirho<P: PassChirho> {
    pub field_chirho: FieldOccChirho<P>,
    pub pat_var_chirho: LIdChirho<P>,
}

pub type LIPBindChirho<P> = LChirho<IPBindChirho<P>>;

#[derive(Clone, Debug)]
pub struct IPBindChirho<P: PassChirho> {
    pub name_chirho: LChirho<HsIPNameChirho>,
    pub value_chirho: LHsExprChirho<P>,
}

#[derive(Clone, Debug)]
pub enum SigChirho<P: PassChirho> {
    TypeSigChirho(Vec<LIdChirho<P>>, LHsSigWcTypeChirho<P>),
    PatSynSigChirho(Vec<LIdChirho<P>>, LHsSigTypeChirho<P>),
    ClassOpSigChirho {
        /// `default f :: t`.
        is_default_chirho: bool,
        names_chirho: Vec<LIdChirho<P>>,
        type_chirho: LHsSigTypeChirho<P>,
    },
    FixSigChirho(FixitySigChirho<P>),
    InlineSigChirho(LIdChirho<P>, InlinePragmaChirho),
    SpecSigChirho(LIdChirho<P>, Vec<LHsSigTypeChirho<P>>, InlinePragmaChirho),
    /// `{-# SPECIALISE forall x. f x True #-}`.
    SpecSigEChirho(
        <P as PassChirho>::XSpecSigEChirho,
        RuleBndrsChirho<P>,
        LHsExprChirho<P>,
        InlinePragmaChirho,
    ),
    SpecInstSigChirho(LHsSigTypeChirho<P>),
    MinimalSigChirho(LChirho<BooleanFormulaChirho<LIdChirho<P>>>),
    SCCFunSigChirho(LIdChirho<P>, Option<LChirho<HsTextChirho>>),
    CompleteMatchSigChirho(Vec<LIdChirho<P>>, Option<LIdChirho<P>>),
}

/// Which names a fixity declaration may mean.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NamespaceSpecifierChirho {
    NoNamespaceSpecifierChirho,
    TypeNamespaceSpecifierChirho,
    DataNamespaceSpecifierChirho,
}

#[derive(Clone, Debug)]
pub struct FixitySigChirho<P: PassChirho> {
    pub namespace_chirho: NamespaceSpecifierChirho,
    pub names_chirho: Vec<LIdChirho<P>>,
    pub fixity_chirho: FixityChirho,
}

/// The variables of a rewrite rule or a `SPECIALISE` expression.
#[derive(Clone, Debug)]
pub struct RuleBndrsChirho<P: PassChirho> {
    pub type_vars_chirho: Option<Vec<LHsTyVarBndrChirho<(), P>>>,
    pub term_vars_chirho: Vec<LRuleBndrChirho<P>>,
}

#[derive(Clone, Debug)]
pub enum RuleBndrChirho<P: PassChirho> {
    RuleBndrChirho(LIdChirho<P>),
    RuleBndrSigChirho(LIdChirho<P>, HsPatSigTypeChirho<P>),
}

impl<P: PassChirho> SigChirho<P> {
    /// `isFixityLSig` and its relatives ask what a signature is for.
    pub fn is_fixity_chirho(&self) -> bool {
        matches!(self, Self::FixSigChirho(_))
    }

    /// `isTypeLSig`.
    pub fn is_type_chirho(&self) -> bool {
        matches!(
            self,
            Self::TypeSigChirho(..) | Self::ClassOpSigChirho { .. }
        )
    }
}
