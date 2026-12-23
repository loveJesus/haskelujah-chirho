// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the renamer reports: the constructors of GHC's `TcRnMessage`
//! (`compiler/GHC/Tc/Errors/Types.hs`) that `GHC.Rename` makes, each with GHC's code
//! (`compiler/GHC/Types/Error/Codes.hs`). Where GHC has one constructor with a reason
//! inside, and the reason has the code, the reason is the constructor here. The words are
//! ours.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    FixityChirho, HsDoFlavourChirho, LChirho, LHsTypeChirho, ModuleNameChirho, NameChirho,
    OccNameChirho, PsChirho, RdrNameChirho, SymbolChirho, WarningTxtChirho,
};

use super::pass_chirho::RnChirho;
use super::reader_chirho::{GreChirho, ThLevelIndexChirho};

/// `HsDocContext`: what the renamer was looking at.
#[derive(Clone, Debug)]
pub enum HsDocContextChirho {
    TypeSigCtxChirho(Vec<LChirho<RdrNameChirho>>),
    StandaloneKindSigCtxChirho(LChirho<RdrNameChirho>),
    PatCtxChirho,
    SpecInstSigCtxChirho,
    DefaultDeclCtxChirho,
    ForeignDeclCtxChirho(LChirho<RdrNameChirho>),
    DerivDeclCtxChirho,
    RuleCtxChirho(String),
    SpecECtxChirho(RdrNameChirho),
    TyDataCtxChirho(LChirho<RdrNameChirho>),
    TySynCtxChirho(LChirho<RdrNameChirho>),
    TyFamilyCtxChirho(LChirho<RdrNameChirho>),
    /// The patterns of a family instance.
    FamPatCtxChirho(LChirho<RdrNameChirho>),
    ConDeclCtxChirho(Vec<LChirho<NameChirho>>),
    ClassDeclCtxChirho(LChirho<RdrNameChirho>),
    ExprWithTySigCtxChirho,
    TypBrCtxChirho,
    HsTypeCtxChirho,
    HsTypePatCtxChirho,
    SpliceTypeCtxChirho(LHsTypeChirho<PsChirho>),
    ClassInstanceCtxChirho(LHsTypeChirho<RnChirho>),
    ClassMethodSigCtxChirho(LChirho<RdrNameChirho>),
    SpecialiseSigCtxChirho(LChirho<RdrNameChirho>),
    PatSynSigCtxChirho(Vec<LChirho<RdrNameChirho>>),
}

/// `SigLike`: something that stands beside a binding and names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SigLikeChirho {
    TypeSigChirho,
    PatSynSigChirho,
    ClassOpSigChirho,
    DefaultMethodSigChirho,
    FixSigChirho,
    InlineSigChirho,
    SpecSigChirho,
    SpecInstSigChirho,
    MinimalSigChirho,
    SccFunSigChirho,
    CompleteMatchSigChirho,
    WarningChirho,
    AnnotationChirho,
    StandaloneKindSigChirho,
    RoleAnnotationChirho,
}

/// `Subordinate`: a part of a class.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubordinateChirho {
    MethodOfClassChirho,
    AssociatedTypeOfClassChirho,
}

/// `NestedForallsContextsIn`: a type whose `forall`s and contexts must all stand first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NestedForallsContextsInChirho {
    SpecialiseChirho,
    ViaTypeChirho,
    GadtConSigChirho,
    InstanceHeadChirho,
    StandaloneDerivedInstanceHeadChirho,
    DerivedClassTypeChirho,
}

/// `TermLevelUseErr`: what cannot be used as a term.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TermLevelUseErrChirho {
    ClassChirho,
    TyConChirho,
    TyVarChirho,
}

/// `BadAnonWildcardContext`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BadAnonWildcardContextChirho {
    NotLastInConstraintChirho,
    ExtraConstraintNotAllowedChirho { sole_allowed_chirho: bool },
    NotAllowedAtAllChirho,
    BndrInForallTelescopeChirho,
    BndrInTyFamResultVarChirho,
}

/// `OpName`: an operator, as an operator application remembers it.
#[derive(Clone, Copy, Debug)]
pub enum OpNameChirho {
    NormalOpChirho(NameChirho),
    /// A minus sign before its argument.
    NegateOpChirho,
    /// A hole between backquotes.
    UnboundOpChirho(RdrNameChirho),
    RecFldOpChirho(NameChirho),
}

/// `ShadowedNameProvenance`.
#[derive(Clone, Debug)]
pub enum ShadowedNameProvenanceChirho {
    LocalChirho(SpanChirho),
    GlobalChirho(Vec<GreChirho>),
}

/// `UnusedNameProv`: what bound the name nobody used.
#[derive(Clone, Copy, Debug)]
pub enum UnusedNameProvChirho {
    TopDeclChirho,
    ImportedChirho(ModuleNameChirho),
    TypePatternChirho,
    MatchChirho,
    LocalBindChirho,
}

impl UnusedNameProvChirho {
    /// The warning flag it goes by.
    pub fn flag_chirho(self) -> WarningFlagChirho {
        match self {
            Self::TopDeclChirho => WarningFlagChirho::UnusedTopBindsChirho,
            Self::ImportedChirho(_) => WarningFlagChirho::UnusedTopBindsChirho,
            Self::TypePatternChirho => WarningFlagChirho::UnusedTypePatternsChirho,
            Self::MatchChirho => WarningFlagChirho::UnusedMatchesChirho,
            Self::LocalBindChirho => WarningFlagChirho::UnusedLocalBindsChirho,
        }
    }
}

/// `PragmaWarningInfo`: where the use of a name with a warning came from.
#[derive(Clone, Copy, Debug)]
pub enum PragmaWarningInfoChirho {
    NameChirho {
        occ_chirho: OccNameChirho,
        imported_from_chirho: ModuleNameChirho,
        defined_in_chirho: ModuleNameChirho,
    },
    ExportChirho {
        occ_chirho: OccNameChirho,
        imported_from_chirho: ModuleNameChirho,
    },
    DefaultChirho {
        class_chirho: NameChirho,
        imported_from_chirho: ModuleNameChirho,
    },
}

/// `SpliceType` and `SpliceOrBracket` of a mismatch: which of them is typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpliceMismatchChirho {
    TypedSpliceInUntypedBracketChirho,
    UntypedSpliceInTypedBracketChirho,
    TypedBracketInUntypedSpliceChirho,
    UntypedBracketInTypedSpliceChirho,
}

macro_rules! rn_messages_chirho {
    ($($(#[$doc_chirho:meta])*
       $variant_chirho:ident $(($($field_chirho:ty),+))? = $code_chirho:literal,)+) => {
        /// `TcRnMessage`, as far as the renamer makes it.
        #[derive(Clone, Debug)]
        pub enum RnMessageChirho {
            /// `TcRnWithHsDocContext`.
            WithDocContextChirho(Box<HsDocContextChirho>, Box<RnMessageChirho>),
            /// `DodgyImportsHiding`: `hiding` names something that is not there.
            DodgyImportsHidingChirho(Box<RnMessageChirho>),
            /// `TcRnPragmaWarning`: a use of something with a `WARNING` or `DEPRECATED`.
            PragmaWarningChirho(PragmaWarningInfoChirho, WarningTxtChirho),
            $($(#[$doc_chirho])* $variant_chirho $(($($field_chirho),+))?,)+
        }

        impl RnMessageChirho {
            /// The number GHC prints as `[GHC-nnnnn]`.
            pub fn code_chirho(&self) -> u32 {
                match self {
                    Self::WithDocContextChirho(_, inner_chirho)
                    | Self::DodgyImportsHidingChirho(inner_chirho) => inner_chirho.code_chirho(),
                    Self::PragmaWarningChirho(_, WarningTxtChirho::WarningTxtChirho { .. }) => {
                        63394
                    }
                    Self::PragmaWarningChirho(_, WarningTxtChirho::DeprecatedTxtChirho(_)) => {
                        68441
                    }
                    $(Self::$variant_chirho { .. } => $code_chirho,)+
                }
            }
        }
    };
}

rn_messages_chirho! {
    // Names.
    NotInScopeChirho(RdrNameChirho) = 76037,
    NotARecordFieldChirho(RdrNameChirho) = 22385,
    NoExactNameChirho(NameChirho) = 97784,
    MissingBindingChirho(SigLikeChirho, RdrNameChirho) = 44432,
    NoTopLevelBindingChirho(RdrNameChirho) = 10173,
    UnknownSubordinateChirho(NameChirho, SubordinateChirho, RdrNameChirho) = 54721,
    AmbiguousNameChirho(RdrNameChirho, Vec<GreChirho>) = 87543,
    BindingOfExistingNameChirho(RdrNameChirho) = 58805,
    QualifiedBinderChirho(RdrNameChirho) = 28329,
    BindingNameConflictChirho(RdrNameChirho, Vec<SpanChirho>) = 10498,
    IllegalTypeOperatorDeclChirho(RdrNameChirho) = 50649,
    /// The constructor, and the field it has not.
    InvalidRecordFieldChirho(NameChirho, SymbolChirho) = 53822,
    AmbiguousFieldInUpdateChirho(Vec<GreChirho>) = 56428,
    /// Fields that no constructor has together.
    NoConstructorHasAllFieldsChirho(Vec<SymbolChirho>) = 14392,
    IllegalBuiltinSyntaxChirho(SigLikeChirho, RdrNameChirho) = 39716,
    TypeEqualityOutOfScopeChirho = 12003,
    TypeEqualityRequiresOperatorsChirho = 58520,
    /// A term, where a type stands.
    TermNameInTypeChirho(RdrNameChirho) = 37479,
    IllegalTermLevelUseChirho(RdrNameChirho, NameChirho, TermLevelUseErrChirho) = 1928,
    TupleTooLargeChirho(usize) = 94803,
    CTupleTooLargeChirho(usize) = 89347,
    IllegalInferredTyVarsChirho = 54832,
    VdqInTermTypeChirho = 51580,
    NestedForallsContextsChirho(NestedForallsContextsInChirho) = 71492,
    TypeApplicationsDisabledChirho = 23482,
    ShadowedNameChirho(OccNameChirho, ShadowedNameProvenanceChirho) = 63397,
    UnusedNameChirho(OccNameChirho, UnusedNameProvChirho) = 40910,

    // Imports.
    /// `GenericMissing`.
    ModuleNotFoundChirho(ModuleNameChirho) = 87110,
    /// `MultiplePackages`.
    ModuleInSeveralPackagesChirho(ModuleNameChirho, Vec<SymbolChirho>) = 45102,
    PackageImportsDisabledChirho = 10032,
    SelfImportChirho(ModuleNameChirho) = 43281,
    SafeImportsDisabledChirho(ModuleNameChirho) = 26971,
    NoExplicitImportListChirho(ModuleNameChirho) = 16029,
    MissingImportListChirho = 77037,
    RedundantSourceImportChirho(ModuleNameChirho) = 54478,
    DeprecatedModuleChirho(ModuleNameChirho, WarningTxtChirho) = 15328,
    /// The module, and what it does not export.
    BadImportNotExportedChirho(ModuleNameChirho, RdrNameChirho) = 61689,
    BadImportAvailTyConChirho(ModuleNameChirho, RdrNameChirho) = 56449,
    /// A constructor imported by itself; the type to import it with.
    BadImportAvailDataConChirho(ModuleNameChirho, RdrNameChirho, OccNameChirho) = 35373,
    BadImportNotExportedSubordinatesChirho(ModuleNameChirho, NameChirho, Vec<SymbolChirho>) = 10237,
    BadImportNonTypeSubordinatesChirho(ModuleNameChirho, NameChirho, Vec<NameChirho>) = 51433,
    BadImportNonDataSubordinatesChirho(ModuleNameChirho, NameChirho, Vec<NameChirho>) = 46557,
    BadImportAvailVarChirho(ModuleNameChirho, RdrNameChirho) = 12112,
    ImportLookupQualifiedChirho(RdrNameChirho) = 48795,
    ImportLookupIllegalChirho = 14752,
    ImportLookupAmbiguousChirho(RdrNameChirho, Vec<GreChirho>) = 92057,
    DodgyImportsEmptyParentChirho(NameChirho) = 99623,
    DuplicateDeclsChirho(OccNameChirho, Vec<NameChirho>) = 29916,
    DuplicateFieldNameChirho(OccNameChirho) = 85524,
    IllegalDataConChirho(RdrNameChirho) = 78448,
    UnusedImportNoneChirho(ModuleNameChirho) = 66111,
    UnusedImportSomeChirho(ModuleNameChirho, Vec<OccNameChirho>) = 38856,
    ImplicitImportOfPreludeChirho = 20540,
    WarnClashingDefaultImportsChirho(NameChirho) = 77007,

    // Exports.
    ExportedModNotImportedChirho(ModuleNameChirho) = 90973,
    ExportHiddenDefaultChirho(NameChirho) = 74775,
    ExportHiddenComponentsChirho(RdrNameChirho) = 94558,
    DifferentExportWarningsChirho(NameChirho, Vec<SpanChirho>) = 92878,
    IncompleteExportWarningsChirho(NameChirho, Vec<SpanChirho>) = 94721,
    PatSynBundledWithNonDataConChirho = 66775,
    PatSynBundledWithWrongTypeChirho(NameChirho, NameChirho) = 66025,
    ExportedParentChildMismatchChirho(NameChirho, NameChirho, Vec<NameChirho>) = 88993,
    ConflictingExportsChirho(OccNameChirho, NameChirho, NameChirho) = 69158,
    DuplicateFieldExportChirho(OccNameChirho, Vec<NameChirho>) = 97219,
    DupeModuleExportChirho(ModuleNameChirho) = 51876,
    NullExportedModuleChirho(ModuleNameChirho) = 64649,
    MissingExportListChirho(ModuleNameChirho) = 85401,
    DuplicateExportChirho(NameChirho) = 47854,
    DuplicateNamedDefaultExportChirho(NameChirho) = 31584,
    DodgyExportsChirho(NameChirho) = 75356,

    // Types.
    UnexpectedKindVarChirho(RdrNameChirho) = 12875,
    UnexpectedAnnotationChirho = 18932,
    IllegalRecordSyntaxChirho = 89246,
    NegativeNumTypeLiteralChirho = 93632,
    /// The operator needs `TypeOperators`.
    IllegalTypeOperatorChirho(RdrNameChirho) = 62547,
    IllegalWildcardInTypeChirho(Option<NameChirho>, BadAnonWildcardContextChirho) = 65507,
    IllegalNamedWildcardInTypeArgumentChirho(RdrNameChirho) = 93411,
    IllegalImplicitTyVarInTypeArgumentChirho(RdrNameChirho) = 80557,
    IllegalPunnedVarOccInTypeArgumentChirho(RdrNameChirho) = 9591,
    /// Needs `DataKinds` or `PolyKinds`.
    IllegalKindChirho = 64861,
    KindSignaturesDisabledChirho = 49378,
    IllegalKindSignatureChirho = 91382,
    DataKindsErrorChirho = 68567,
    IllegalInvisTyVarBndrChirho = 58589,
    IllegalWildcardTyVarBndrChirho = 12211,
    PrecedenceParsingErrorChirho((OpNameChirho, FixityChirho), (OpNameChirho, FixityChirho)) = 88747,
    SectionPrecedenceErrorChirho((OpNameChirho, FixityChirho), (OpNameChirho, FixityChirho)) = 46878,
    UnexpectedPatSigTypeChirho = 74097,
    UnusedQuantifiedTypeVarChirho(NameChirho) = 54180,
    UntickedPromotedThingChirho(SymbolChirho) = 49957,
    ImplicitRhsQuantificationChirho(RdrNameChirho) = 16382,
    CapturedTermNameChirho(RdrNameChirho) = 54201,

    // Patterns.
    InvisPatWithoutFlagChirho = 78249,
    InvisPatMisplacedChirho = 11983,
    IllegalViewPatternChirho = 22406,
    OrPatBindsVariablesChirho(Vec<NameChirho>) = 81303,
    IllegalFieldPunningChirho(RdrNameChirho) = 44287,
    /// `..` without `RecordWildCards`.
    IllegalWildcardsInRecordChirho = 37132,
    /// `..` with a constructor that has no field names.
    IllegalWildcardsInConstructorChirho(NameChirho) = 47217,
    EmptyRecordUpdateChirho = 20825,
    CharLiteralOutOfRangeChirho(u32) = 17268,
    UnusedRecordWildcardChirho(Vec<NameChirho>) = 83475,
    RedundantRecordWildcardChirho = 15932,

    // Bindings.
    IllegalHsBootOrSigDeclChirho = 58195,
    IllegalPatSynDeclChirho(RdrNameChirho) = 82077,
    IllegalPatternSynonymDeclChirho = 41507,
    MultipleFixityDeclsChirho(RdrNameChirho, SpanChirho) = 50419,
    IllegalClassBindingChirho = 69248,
    UnexpectedDefaultSigChirho = 40700,
    OrphanCompletePragmaChirho = 93961,
    SpecSigShapeChirho = 93944,
    EmptyCaseChirho = 48010,
    NamespacedFixitySigWithoutFlagChirho = 78534,
    DuplicateSigDeclChirho(SigLikeChirho, Vec<LChirho<RdrNameChirho>>) = 31744,
    MisplacedSigDeclChirho(SigLikeChirho) = 87866,
    DuplicateMinimalSigChirho = 85346,
    UnusedPatternBindsChirho = 61367,
    NonStdGuardsChirho = 59119,

    // Expressions.
    NoRebindableSyntaxRecordDotChirho = 65945,
    NoFieldPunsRecordDotChirho = 57365,
    UnexpectedTypeSyntaxInTermsChirho = 31244,
    IllegalStaticExpressionChirho = 23800,
    ListComprehensionDuplicateBindingChirho(Vec<NameChirho>) = 81232,
    EmptyStmtsGroupInParallelCompChirho = 41242,
    EmptyStmtsGroupInTransformListCompChirho = 92693,
    EmptyStmtsGroupInDoNotationChirho(HsDoFlavourChirho) = 82311,
    EmptyStmtsGroupInArrowNotationChirho = 19442,
    LastStmtNotExprChirho = 55814,
    UnexpectedStatementInContextChirho = 42026,
    IllegalTupleSectionChirho = 59155,
    SectionWithoutParenthesesChirho = 95880,
    IllegalImplicitParameterBindingsChirho = 50730,

    // Declarations.
    DuplicateWarningDeclsChirho(SpanChirho, RdrNameChirho) = 711,
    NamespacedWarningPragmaWithoutFlagChirho = 14995,
    InvalidWarningCategoryChirho(SymbolChirho) = 53573,
    /// An instance of something that is no class.
    InstHeadNonClassHeadChirho = 53946,
    /// Variables of a family equation's right side that its left side has not.
    FamInstRhsOutOfScopeTyVarsChirho(Vec<NameChirho>) = 53634,
    UnexpectedStandaloneDerivingDeclChirho = 95159,
    IllegalRuleLhsUnboundVariableChirho(RdrNameChirho) = 63294,
    IllegalRuleLhsExpressionChirho = 63294,
    UnusedVariableInRuleDeclChirho(NameChirho) = 65669,
    UnexpectedStandaloneKindSigChirho = 45906,
    DuplicateRoleAnnotChirho(Vec<LChirho<NameChirho>>) = 97170,
    DuplicateKindSigChirho(Vec<LChirho<NameChirho>>) = 43371,
    StupidThetaInGadtChirho = 18403,
    IllegalMultipleDerivClausesChirho = 30281,
    NoDerivStratSpecifiedChirho = 55631,
    IllegalTypeDataChirho = 15013,
    TypeDataForbidsChirho(&'static str) = 67297,
    IllegalDerivStrategyChirho = 87139,
    ShadowedTyVarNameInFamResultChirho(RdrNameChirho) = 99412,
    IncorrectTyVarOnLhsOfInjCondChirho(NameChirho, RdrNameChirho) = 88333,
    UnknownTyVarsOnRhsOfInjCondChirho(Vec<NameChirho>) = 48254,
    NonCanonicalMonoidChirho = 50928,
    NonCanonicalMonadChirho = 22705,

    // Template Haskell.
    IllegalThQuotesChirho = 62558,
    NestedThBracketsChirho = 59185,
    MismatchedSpliceTypeChirho(SpliceMismatchChirho) = 45108,
    IllegalThSpliceChirho = 26759,
    IllegalQuasiQuotesChirho = 77343,
    BadImplicitSpliceChirho = 25277,
    IllegalStaticFormInSpliceChirho = 12219,
    IncorrectNameSpaceChirho(NameChirho) = 31891,
    /// The name, where it is bound, and where it is used.
    BadlyLevelledChirho(NameChirho, Vec<ThLevelIndexChirho>, ThLevelIndexChirho) = 28914,
    BadlyLevelledTypeChirho(NameChirho, Vec<ThLevelIndexChirho>, ThLevelIndexChirho) = 86357,
    ImplicitLiftChirho(NameChirho) = 846,
}
