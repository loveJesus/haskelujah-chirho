// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types as written: `compiler/Language/Haskell/Syntax/Type.hs`.

use super::basic_chirho::{
    BoxLChirho, HsArgChirho, LChirho, PromotionFlagChirho, SpecificityChirho, SrcStrictnessChirho,
    SrcUnpackednessChirho,
};
use super::expression_chirho::HsUntypedSpliceChirho;
use super::literal_chirho::HsTyLitChirho;
use super::pass_chirho::PassChirho;
use super::symbol_chirho::SymbolChirho;

pub type LIdChirho<P> = LChirho<<P as PassChirho>::IdChirho>;
pub type LIdOccChirho<P> = LChirho<<P as PassChirho>::OccurrenceChirho>;
pub type LHsTypeChirho<P> = BoxLChirho<HsTypeChirho<P>>;
pub type LHsKindChirho<P> = LHsTypeChirho<P>;
pub type LHsContextChirho<P> = LChirho<Vec<LHsTypeChirho<P>>>;
pub type LHsSigTypeChirho<P> = BoxLChirho<HsSigTypeChirho<P>>;
pub type LHsWcTypeChirho<P> = HsWildCardBndrsChirho<P, LHsTypeChirho<P>>;
pub type LHsSigWcTypeChirho<P> = HsWildCardBndrsChirho<P, LHsSigTypeChirho<P>>;
pub type LHsTyVarBndrChirho<Flag, P> = LChirho<HsTyVarBndrChirho<Flag, P>>;
pub type LHsTypeArgChirho<P> = HsArgChirho<LHsTypeChirho<P>, LHsKindChirho<P>>;
/// `HsOuterSigTyVarBndrs`: what an outermost `forall` of a signature binds.
pub type HsOuterSigTyVarBndrsChirho<P> = HsOuterTyVarBndrsChirho<SpecificityChirho, P>;
/// `HsOuterFamEqnTyVarBndrs`: what the `forall` of a type family equation binds.
pub type HsOuterFamEqnTyVarBndrsChirho<P> = HsOuterTyVarBndrsChirho<(), P>;

/// `?x`, without the mark.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HsIPNameChirho(pub SymbolChirho);

#[derive(Clone, Debug)]
pub enum HsTypeChirho<P: PassChirho> {
    HsForAllTyChirho {
        telescope_chirho: HsForAllTelescopeChirho<P>,
        body_chirho: LHsTypeChirho<P>,
    },
    HsQualTyChirho {
        context_chirho: LHsContextChirho<P>,
        body_chirho: LHsTypeChirho<P>,
    },
    /// A type variable, constructor or class.
    HsTyVarChirho(PromotionFlagChirho, LIdOccChirho<P>),
    HsAppTyChirho(LHsTypeChirho<P>, LHsTypeChirho<P>),
    /// `f @k`.
    HsAppKindTyChirho(LHsTypeChirho<P>, LHsKindChirho<P>),
    HsFunTyChirho(
        HsMultAnnChirho<LHsTypeChirho<P>>,
        LHsTypeChirho<P>,
        LHsTypeChirho<P>,
    ),
    HsListTyChirho(LHsTypeChirho<P>),
    HsTupleTyChirho(HsTupleSortChirho, Vec<LHsTypeChirho<P>>),
    HsSumTyChirho(Vec<LHsTypeChirho<P>>),
    HsOpTyChirho(
        PromotionFlagChirho,
        LHsTypeChirho<P>,
        LIdOccChirho<P>,
        LHsTypeChirho<P>,
    ),
    HsParTyChirho(LHsTypeChirho<P>),
    HsIParamTyChirho(LChirho<HsIPNameChirho>, LHsTypeChirho<P>),
    /// `*` where it means `Type`.
    HsStarTyChirho,
    HsKindSigChirho(LHsTypeChirho<P>, LHsKindChirho<P>),
    HsSpliceTyChirho(<P as PassChirho>::XSpliceChirho, HsUntypedSpliceChirho<P>),
    HsExplicitListTyChirho(PromotionFlagChirho, Vec<LHsTypeChirho<P>>),
    HsExplicitTupleTyChirho(PromotionFlagChirho, Vec<LHsTypeChirho<P>>),
    HsTyLitChirho(HsTyLitChirho),
    HsWildCardTyChirho,
    XHsTypeChirho(<P as PassChirho>::XTypeChirho),
}

/// Whether parentheses that may hold constraints or types do so is not known until kinds
/// are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HsTupleSortChirho {
    HsUnboxedTupleChirho,
    HsBoxedOrConstraintTupleChirho,
}

/// How a function arrow, or a field, says how often its argument is used.
#[derive(Clone, Debug)]
pub enum HsMultAnnChirho<Mult> {
    HsUnannotatedChirho,
    /// `%1 ->` or `⊸`.
    HsLinearAnnChirho,
    /// `%m ->`.
    HsExplicitMultChirho(Mult),
}

#[derive(Clone, Debug)]
pub enum HsForAllTelescopeChirho<P: PassChirho> {
    /// `forall a ->`.
    HsForAllVisChirho(Vec<LHsTyVarBndrChirho<(), P>>),
    /// `forall a.`.
    HsForAllInvisChirho(Vec<LHsTyVarBndrChirho<SpecificityChirho, P>>),
}

#[derive(Clone, Debug)]
pub struct HsTyVarBndrChirho<Flag, P: PassChirho> {
    pub flag_chirho: Flag,
    pub var_chirho: HsBndrVarChirho<P>,
    pub kind_chirho: Option<LHsKindChirho<P>>,
}

#[derive(Clone, Debug)]
pub enum HsBndrVarChirho<P: PassChirho> {
    HsBndrVarChirho(LIdChirho<P>),
    HsBndrWildCardChirho,
}

/// Whether a declaration's binder stands for an argument every use gives: `a` or `@a`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HsBndrVisChirho {
    HsBndrRequiredChirho,
    HsBndrInvisibleChirho,
}

/// `LHsQTyVars`: the binders of a type or class declaration.
#[derive(Clone, Debug)]
pub struct LHsQTyVarsChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XQTvsChirho,
    pub explicit_chirho: Vec<LHsTyVarBndrChirho<HsBndrVisChirho, P>>,
}

/// The variables an outermost `forall` binds, or, without one, those the body mentions.
#[derive(Clone, Debug)]
pub enum HsOuterTyVarBndrsChirho<Flag, P: PassChirho> {
    HsOuterImplicitChirho(<P as PassChirho>::XOuterImplicitChirho),
    HsOuterExplicitChirho(Vec<LHsTyVarBndrChirho<Flag, P>>),
}

#[derive(Clone, Debug)]
pub struct HsWildCardBndrsChirho<P: PassChirho, Thing> {
    pub ext_chirho: <P as PassChirho>::XWildCardsChirho,
    pub body_chirho: Thing,
}

/// The type in `(p :: t)`, whose variables it may bind.
#[derive(Clone, Debug)]
pub struct HsPatSigTypeChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XPatSigChirho,
    pub body_chirho: LHsTypeChirho<P>,
}

/// The type in a pattern `@t` or `type t`.
#[derive(Clone, Debug)]
pub struct HsTyPatChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XTyPatChirho,
    pub body_chirho: LHsTypeChirho<P>,
}

#[derive(Clone, Debug)]
pub struct HsSigTypeChirho<P: PassChirho> {
    pub binders_chirho: HsOuterSigTyVarBndrsChirho<P>,
    pub body_chirho: LHsTypeChirho<P>,
}

/// `x, y :: t` in a record declaration.
#[derive(Clone, Debug)]
pub struct HsConDeclRecFieldChirho<P: PassChirho> {
    pub names_chirho: Vec<LChirho<FieldOccChirho<P>>>,
    pub spec_chirho: HsConDeclFieldChirho<P>,
}

/// One argument of a constructor being declared.
#[derive(Clone, Debug)]
pub struct HsConDeclFieldChirho<P: PassChirho> {
    pub unpackedness_chirho: SrcUnpackednessChirho,
    pub strictness_chirho: SrcStrictnessChirho,
    pub multiplicity_chirho: HsMultAnnChirho<LHsTypeChirho<P>>,
    pub type_chirho: LHsTypeChirho<P>,
}

#[derive(Clone, Debug)]
pub struct FieldOccChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XFieldOccChirho,
    pub label_chirho: LIdChirho<P>,
}
