// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Declarations as written: `compiler/Language/Haskell/Syntax/Decls.hs`.

use super::basic_chirho::{
    ActivationChirho, CCallConvChirho, CImportSpecChirho, CTypeChirho, HsConDetailsChirho, LChirho,
    LexicalFixityChirho, OverlapModeChirho, RoleChirho, SafetyChirho, SpecificityChirho,
    TopLevelFlagChirho, WarningTxtChirho,
};
use super::binding_chirho::{
    FixitySigChirho, HsBindChirho, HsValBindsChirho, LHsBindsChirho, LSigChirho,
    NamespaceSpecifierChirho, RuleBndrsChirho, SigChirho,
};
use super::expression_chirho::{HsUntypedSpliceChirho, LHsExprChirho};
use super::literal_chirho::HsTextChirho;
use super::pass_chirho::PassChirho;
use super::symbol_chirho::SymbolChirho;
use super::type_chirho::{
    HsConDeclFieldChirho, HsConDeclRecFieldChirho, HsForAllTelescopeChirho,
    HsOuterFamEqnTyVarBndrsChirho, HsOuterSigTyVarBndrsChirho, LHsContextChirho, LHsKindChirho,
    LHsQTyVarsChirho, LHsSigTypeChirho, LHsSigWcTypeChirho, LHsTyVarBndrChirho, LHsTypeArgChirho,
    LHsTypeChirho, LIdChirho,
};

pub type LHsDeclChirho<P> = LChirho<HsDeclChirho<P>>;
pub type LTyClDeclChirho<P> = LChirho<TyClDeclChirho<P>>;
pub type LInstDeclChirho<P> = LChirho<InstDeclChirho<P>>;
pub type LConDeclChirho<P> = LChirho<ConDeclChirho<P>>;
pub type LFamilyDeclChirho<P> = LChirho<FamilyDeclChirho<P>>;
pub type LTyFamInstDeclChirho<P> = LChirho<TyFamInstEqnChirho<P>>;
pub type LDataFamInstDeclChirho<P> = LChirho<DataFamInstDeclChirho<P>>;
pub type LDerivStrategyChirho<P> = LChirho<DerivStrategyChirho<P>>;
/// `lhs = type`: an equation of a type family, alone or in a closed family. An associated
/// default is one too.
pub type TyFamInstEqnChirho<P> = FamEqnChirho<P, LHsTypeChirho<P>>;
pub type DataFamInstDeclChirho<P> = FamEqnChirho<P, HsDataDefnChirho<P>>;
pub type HsConDeclH98DetailsChirho<P> =
    HsConDetailsChirho<HsConDeclFieldChirho<P>, LChirho<Vec<LChirho<HsConDeclRecFieldChirho<P>>>>>;

#[derive(Clone, Debug)]
pub enum HsDeclChirho<P: PassChirho> {
    TyClDChirho(Box<TyClDeclChirho<P>>),
    InstDChirho(Box<InstDeclChirho<P>>),
    DerivDChirho(DerivDeclChirho<P>),
    ValDChirho(HsBindChirho<P>),
    SigDChirho(SigChirho<P>),
    KindSigDChirho(StandaloneKindSigChirho<P>),
    DefDChirho(DefaultDeclChirho<P>),
    ForDChirho(ForeignDeclChirho<P>),
    WarningDChirho(Vec<LChirho<WarnDeclChirho<P>>>),
    AnnDChirho(AnnDeclChirho<P>),
    RuleDChirho(Vec<LChirho<RuleDeclChirho<P>>>),
    SpliceDChirho(SpliceDeclChirho<P>),
    RoleAnnotDChirho(RoleAnnotDeclChirho<P>),
}

/// The declarations between two top-level splices, sorted by kind.
#[derive(Clone, Debug)]
pub struct HsGroupChirho<P: PassChirho> {
    pub values_chirho: HsValBindsChirho<P>,
    pub splices_chirho: Vec<LChirho<SpliceDeclChirho<P>>>,
    pub type_groups_chirho: Vec<TyClGroupChirho<P>>,
    pub derivings_chirho: Vec<LChirho<DerivDeclChirho<P>>>,
    pub fixities_chirho: Vec<LChirho<FixitySigChirho<P>>>,
    pub defaults_chirho: Vec<LChirho<DefaultDeclChirho<P>>>,
    pub foreigns_chirho: Vec<LChirho<ForeignDeclChirho<P>>>,
    pub warnings_chirho: Vec<LChirho<WarnDeclChirho<P>>>,
    pub annotations_chirho: Vec<LChirho<AnnDeclChirho<P>>>,
    pub rules_chirho: Vec<LChirho<RuleDeclChirho<P>>>,
}

/// Declarations that depend on each other, with what belongs to them.
#[derive(Clone, Debug)]
pub struct TyClGroupChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XTyClGroupChirho,
    pub declarations_chirho: Vec<LTyClDeclChirho<P>>,
    pub roles_chirho: Vec<LChirho<RoleAnnotDeclChirho<P>>>,
    pub kind_signatures_chirho: Vec<LChirho<StandaloneKindSigChirho<P>>>,
    pub instances_chirho: Vec<LInstDeclChirho<P>>,
}

/// A splice where a declaration stands.
#[derive(Clone, Debug)]
pub struct SpliceDeclChirho<P: PassChirho> {
    pub splice_chirho: LChirho<HsUntypedSpliceChirho<P>>,
    pub decoration_chirho: SpliceDecorationChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpliceDecorationChirho {
    DollarSpliceChirho,
    /// An expression alone, without the `$`.
    BareSpliceChirho,
}

#[derive(Clone, Debug)]
pub enum TyClDeclChirho<P: PassChirho> {
    FamDeclChirho(FamilyDeclChirho<P>),
    SynDeclChirho {
        ext_chirho: <P as PassChirho>::XTyClChirho,
        name_chirho: LIdChirho<P>,
        ty_vars_chirho: LHsQTyVarsChirho<P>,
        fixity_chirho: LexicalFixityChirho,
        rhs_chirho: LHsTypeChirho<P>,
    },
    DataDeclChirho {
        ext_chirho: <P as PassChirho>::XTyClChirho,
        name_chirho: LIdChirho<P>,
        ty_vars_chirho: LHsQTyVarsChirho<P>,
        fixity_chirho: LexicalFixityChirho,
        definition_chirho: HsDataDefnChirho<P>,
    },
    ClassDeclChirho(ClassDeclChirho<P>),
}

#[derive(Clone, Debug)]
pub struct ClassDeclChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XTyClChirho,
    pub context_chirho: Option<LHsContextChirho<P>>,
    pub name_chirho: LIdChirho<P>,
    pub ty_vars_chirho: LHsQTyVarsChirho<P>,
    pub fixity_chirho: LexicalFixityChirho,
    pub fundeps_chirho: Vec<LChirho<FunDepChirho<P>>>,
    pub signatures_chirho: Vec<LSigChirho<P>>,
    pub methods_chirho: LHsBindsChirho<P>,
    pub families_chirho: Vec<LFamilyDeclChirho<P>>,
    pub family_defaults_chirho: Vec<LTyFamInstDeclChirho<P>>,
}

/// `a b -> c`.
#[derive(Clone, Debug)]
pub struct FunDepChirho<P: PassChirho> {
    pub from_chirho: Vec<LIdChirho<P>>,
    pub to_chirho: Vec<LIdChirho<P>>,
}

#[derive(Clone, Debug)]
pub struct FamilyDeclChirho<P: PassChirho> {
    pub info_chirho: FamilyInfoChirho<P>,
    pub top_level_chirho: TopLevelFlagChirho,
    pub name_chirho: LIdChirho<P>,
    pub ty_vars_chirho: LHsQTyVarsChirho<P>,
    pub fixity_chirho: LexicalFixityChirho,
    pub result_chirho: LChirho<FamilyResultSigChirho<P>>,
    pub injectivity_chirho: Option<LChirho<InjectivityAnnChirho<P>>>,
}

#[derive(Clone, Debug)]
pub enum FamilyInfoChirho<P: PassChirho> {
    DataFamilyChirho,
    OpenTypeFamilyChirho,
    /// Without equations when an `hs-boot` file only says `where ..`.
    ClosedTypeFamilyChirho(Option<Vec<LChirho<TyFamInstEqnChirho<P>>>>),
}

#[derive(Clone, Debug)]
pub enum FamilyResultSigChirho<P: PassChirho> {
    NoSigChirho,
    /// `:: k`.
    KindSigChirho(LHsKindChirho<P>),
    /// `= r` or `= (r :: k)`.
    TyVarSigChirho(LHsTyVarBndrChirho<(), P>),
}

/// `r -> a b`.
#[derive(Clone, Debug)]
pub struct InjectivityAnnChirho<P: PassChirho> {
    pub result_chirho: LIdChirho<P>,
    pub determined_chirho: Vec<LIdChirho<P>>,
}

/// What a `data`, `newtype` or `type data` declaration defines, in a type or a family
/// instance.
#[derive(Clone, Debug)]
pub struct HsDataDefnChirho<P: PassChirho> {
    pub context_chirho: Option<LHsContextChirho<P>>,
    pub c_type_chirho: Option<LChirho<CTypeChirho>>,
    pub kind_chirho: Option<LHsKindChirho<P>>,
    pub constructors_chirho: DataDefnConsChirho<LConDeclChirho<P>>,
    pub deriving_chirho: Vec<LChirho<HsDerivingClauseChirho<P>>>,
}

#[derive(Clone, Debug)]
pub enum DataDefnConsChirho<Con> {
    NewTypeConChirho(Con),
    DataTypeConsChirho {
        /// `type data`: the constructors exist only in types.
        is_type_data_chirho: bool,
        constructors_chirho: Vec<Con>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NewOrDataChirho {
    NewTypeChirho,
    DataTypeChirho,
}

impl<Con> DataDefnConsChirho<Con> {
    pub fn new_or_data_chirho(&self) -> NewOrDataChirho {
        match self {
            Self::NewTypeConChirho(_) => NewOrDataChirho::NewTypeChirho,
            Self::DataTypeConsChirho { .. } => NewOrDataChirho::DataTypeChirho,
        }
    }

    pub fn as_slice_chirho(&self) -> &[Con] {
        match self {
            Self::NewTypeConChirho(con_chirho) => std::slice::from_ref(con_chirho),
            Self::DataTypeConsChirho {
                constructors_chirho,
                ..
            } => constructors_chirho,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HsDerivingClauseChirho<P: PassChirho> {
    pub strategy_chirho: Option<LDerivStrategyChirho<P>>,
    /// The classes; `deriving C` without parentheses is one of them.
    pub types_chirho: LChirho<Vec<LHsSigTypeChirho<P>>>,
}

#[derive(Clone, Debug)]
pub enum DerivStrategyChirho<P: PassChirho> {
    StockStrategyChirho,
    AnyclassStrategyChirho,
    NewtypeStrategyChirho,
    ViaStrategyChirho(LHsSigTypeChirho<P>),
}

/// `type T :: k`.
#[derive(Clone, Debug)]
pub struct StandaloneKindSigChirho<P: PassChirho> {
    pub name_chirho: LIdChirho<P>,
    pub kind_chirho: LHsSigTypeChirho<P>,
}

#[derive(Clone, Debug)]
pub enum ConDeclChirho<P: PassChirho> {
    ConDeclGADTChirho {
        names_chirho: Vec<LIdChirho<P>>,
        outer_binders_chirho: LChirho<HsOuterSigTyVarBndrsChirho<P>>,
        inner_binders_chirho: Vec<HsForAllTelescopeChirho<P>>,
        context_chirho: Option<LHsContextChirho<P>>,
        args_chirho: HsConDeclGADTDetailsChirho<P>,
        result_chirho: LHsTypeChirho<P>,
    },
    ConDeclH98Chirho {
        name_chirho: LIdChirho<P>,
        /// Whether a `forall` was written.
        forall_chirho: bool,
        existentials_chirho: Vec<LHsTyVarBndrChirho<SpecificityChirho, P>>,
        context_chirho: Option<LHsContextChirho<P>>,
        args_chirho: HsConDeclH98DetailsChirho<P>,
    },
}

#[derive(Clone, Debug)]
pub enum HsConDeclGADTDetailsChirho<P: PassChirho> {
    PrefixConGADTChirho(Vec<HsConDeclFieldChirho<P>>),
    RecConGADTChirho(LChirho<Vec<LChirho<HsConDeclRecFieldChirho<P>>>>),
}

/// `forall a b. F a b = rhs`.
#[derive(Clone, Debug)]
pub struct FamEqnChirho<P: PassChirho, Rhs> {
    pub ext_chirho: <P as PassChirho>::XTyClChirho,
    pub tycon_chirho: LIdChirho<P>,
    pub binders_chirho: HsOuterFamEqnTyVarBndrsChirho<P>,
    pub patterns_chirho: Vec<LHsTypeArgChirho<P>>,
    pub fixity_chirho: LexicalFixityChirho,
    pub rhs_chirho: Rhs,
}

#[derive(Clone, Debug)]
pub enum InstDeclChirho<P: PassChirho> {
    ClsInstDChirho(ClsInstDeclChirho<P>),
    DataFamInstDChirho(DataFamInstDeclChirho<P>),
    TyFamInstDChirho(TyFamInstEqnChirho<P>),
}

#[derive(Clone, Debug)]
pub struct ClsInstDeclChirho<P: PassChirho> {
    pub warning_chirho: Option<LChirho<WarningTxtChirho>>,
    /// Context and head.
    pub type_chirho: LHsSigTypeChirho<P>,
    pub binds_chirho: LHsBindsChirho<P>,
    pub signatures_chirho: Vec<LSigChirho<P>>,
    pub type_families_chirho: Vec<LTyFamInstDeclChirho<P>>,
    pub data_families_chirho: Vec<LDataFamInstDeclChirho<P>>,
    pub overlap_chirho: Option<LChirho<OverlapModeChirho>>,
}

/// `deriving instance`.
#[derive(Clone, Debug)]
pub struct DerivDeclChirho<P: PassChirho> {
    pub warning_chirho: Option<LChirho<WarningTxtChirho>>,
    pub type_chirho: LHsSigWcTypeChirho<P>,
    pub strategy_chirho: Option<LDerivStrategyChirho<P>>,
    pub overlap_chirho: Option<LChirho<OverlapModeChirho>>,
}

/// `default (t1, t2)`, for a class when one is named.
#[derive(Clone, Debug)]
pub struct DefaultDeclChirho<P: PassChirho> {
    pub class_chirho: Option<LIdChirho<P>>,
    pub types_chirho: Vec<LHsTypeChirho<P>>,
}

#[derive(Clone, Debug)]
pub enum ForeignDeclChirho<P: PassChirho> {
    ForeignImportChirho {
        name_chirho: LIdChirho<P>,
        type_chirho: LHsSigTypeChirho<P>,
        convention_chirho: LChirho<CCallConvChirho>,
        safety_chirho: LChirho<SafetyChirho>,
        header_chirho: Option<SymbolChirho>,
        spec_chirho: CImportSpecChirho,
    },
    ForeignExportChirho {
        name_chirho: LIdChirho<P>,
        type_chirho: LHsSigTypeChirho<P>,
        convention_chirho: LChirho<CCallConvChirho>,
        entity_chirho: SymbolChirho,
    },
}

#[derive(Clone, Debug)]
pub struct RuleDeclChirho<P: PassChirho> {
    pub ext_chirho: <P as PassChirho>::XRuleChirho,
    pub name_chirho: LChirho<HsTextChirho>,
    pub activation_chirho: ActivationChirho,
    pub binders_chirho: RuleBndrsChirho<P>,
    pub lhs_chirho: LHsExprChirho<P>,
    pub rhs_chirho: LHsExprChirho<P>,
}

#[derive(Clone, Debug)]
pub struct WarnDeclChirho<P: PassChirho> {
    pub namespace_chirho: NamespaceSpecifierChirho,
    pub names_chirho: Vec<LIdChirho<P>>,
    pub text_chirho: WarningTxtChirho,
}

#[derive(Clone, Debug)]
pub struct AnnDeclChirho<P: PassChirho> {
    pub provenance_chirho: AnnProvenanceChirho<P>,
    pub value_chirho: LHsExprChirho<P>,
}

/// What an annotation is about.
#[derive(Clone, Debug)]
pub enum AnnProvenanceChirho<P: PassChirho> {
    ValueAnnProvenanceChirho(LIdChirho<P>),
    TypeAnnProvenanceChirho(LIdChirho<P>),
    ModuleAnnProvenanceChirho,
}

/// `type role T nominal _`.
#[derive(Clone, Debug)]
pub struct RoleAnnotDeclChirho<P: PassChirho> {
    pub name_chirho: LIdChirho<P>,
    pub roles_chirho: Vec<LChirho<Option<RoleChirho>>>,
}
