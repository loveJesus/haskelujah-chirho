// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC's language extensions: which there are, the names each is written with, what
//! turning one on brings along, and what each language edition starts from. The tables are
//! GHC 9.14.1's (`GHC.Driver.Flags`, `GHC.Driver.DynFlags.languageExtensions`), printed by
//! `reference-chirho/ExtensionTableChirho.hs`; a test compares them with that output.
//! workflow: next-pipeline-chirho/sources-chirho/file-header-chirho

/// What one extension does to another when it is turned on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnOffChirho {
    OnChirho(ExtensionChirho),
    OffChirho(ExtensionChirho),
}

macro_rules! extensions_chirho {
    ($($variant_chirho:ident [$($name_chirho:literal),+],)+) => {
        /// GHC's `Extension`, in GHC's order.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum ExtensionChirho {
            $($variant_chirho,)+
        }

        impl ExtensionChirho {
            /// Every extension, in GHC's order.
            pub const ALL_CHIRHO: &'static [Self] = &[$(Self::$variant_chirho,)+];

            /// The names GHC takes for this extension; the first is the one it prints.
            pub const fn names_chirho(self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant_chirho => &[$($name_chirho),+],)+
                }
            }
        }
    };
}

extensions_chirho! {
    CppChirho ["CPP"],
    OverlappingInstancesChirho ["OverlappingInstances"],
    UndecidableInstancesChirho ["UndecidableInstances"],
    IncoherentInstancesChirho ["IncoherentInstances"],
    UndecidableSuperClassesChirho ["UndecidableSuperClasses"],
    MonomorphismRestrictionChirho ["MonomorphismRestriction"],
    MonoLocalBindsChirho ["MonoLocalBinds"],
    DeepSubsumptionChirho ["DeepSubsumption"],
    RelaxedPolyRecChirho ["RelaxedPolyRec"],
    ExtendedDefaultRulesChirho ["ExtendedDefaultRules"],
    NamedDefaultsChirho ["NamedDefaults"],
    ForeignFunctionInterfaceChirho ["ForeignFunctionInterface"],
    UnliftedFFITypesChirho ["UnliftedFFITypes"],
    InterruptibleFFIChirho ["InterruptibleFFI"],
    CApiFFIChirho ["CApiFFI"],
    GHCForeignImportPrimChirho ["GHCForeignImportPrim"],
    JavaScriptFFIChirho ["JavaScriptFFI"],
    ParallelArraysChirho ["ParallelArrays"],
    ArrowsChirho ["Arrows"],
    TemplateHaskellChirho ["TemplateHaskell"],
    TemplateHaskellQuotesChirho ["TemplateHaskellQuotes"],
    QualifiedDoChirho ["QualifiedDo"],
    QuasiQuotesChirho ["QuasiQuotes"],
    ImplicitParamsChirho ["ImplicitParams"],
    ImplicitPreludeChirho ["ImplicitPrelude"],
    ScopedTypeVariablesChirho ["ScopedTypeVariables", "PatternSignatures"],
    AllowAmbiguousTypesChirho ["AllowAmbiguousTypes"],
    UnboxedTuplesChirho ["UnboxedTuples"],
    UnboxedSumsChirho ["UnboxedSums"],
    UnliftedNewtypesChirho ["UnliftedNewtypes"],
    UnliftedDatatypesChirho ["UnliftedDatatypes"],
    BangPatternsChirho ["BangPatterns"],
    TypeFamiliesChirho ["TypeFamilies"],
    TypeFamilyDependenciesChirho ["TypeFamilyDependencies"],
    TypeInTypeChirho ["TypeInType"],
    OverloadedStringsChirho ["OverloadedStrings"],
    OverloadedListsChirho ["OverloadedLists"],
    NumDecimalsChirho ["NumDecimals"],
    DisambiguateRecordFieldsChirho ["DisambiguateRecordFields"],
    RecordWildCardsChirho ["RecordWildCards"],
    NamedFieldPunsChirho ["NamedFieldPuns", "RecordPuns"],
    ViewPatternsChirho ["ViewPatterns"],
    OrPatternsChirho ["OrPatterns"],
    GADTsChirho ["GADTs"],
    GADTSyntaxChirho ["GADTSyntax"],
    NPlusKPatternsChirho ["NPlusKPatterns"],
    DoAndIfThenElseChirho ["DoAndIfThenElse"],
    BlockArgumentsChirho ["BlockArguments"],
    RebindableSyntaxChirho ["RebindableSyntax"],
    ConstraintKindsChirho ["ConstraintKinds"],
    PolyKindsChirho ["PolyKinds"],
    DataKindsChirho ["DataKinds"],
    TypeDataChirho ["TypeData"],
    InstanceSigsChirho ["InstanceSigs"],
    ApplicativeDoChirho ["ApplicativeDo"],
    LinearTypesChirho ["LinearTypes"],
    RequiredTypeArgumentsChirho ["RequiredTypeArguments"],
    StandaloneDerivingChirho ["StandaloneDeriving"],
    DeriveDataTypeableChirho ["DeriveDataTypeable"],
    AutoDeriveTypeableChirho ["AutoDeriveTypeable"],
    DeriveFunctorChirho ["DeriveFunctor"],
    DeriveTraversableChirho ["DeriveTraversable"],
    DeriveFoldableChirho ["DeriveFoldable"],
    DeriveGenericChirho ["DeriveGeneric"],
    DefaultSignaturesChirho ["DefaultSignatures"],
    DeriveAnyClassChirho ["DeriveAnyClass"],
    DeriveLiftChirho ["DeriveLift"],
    DerivingStrategiesChirho ["DerivingStrategies"],
    DerivingViaChirho ["DerivingVia"],
    TypeSynonymInstancesChirho ["TypeSynonymInstances"],
    FlexibleContextsChirho ["FlexibleContexts"],
    FlexibleInstancesChirho ["FlexibleInstances"],
    ConstrainedClassMethodsChirho ["ConstrainedClassMethods"],
    MultiParamTypeClassesChirho ["MultiParamTypeClasses"],
    NullaryTypeClassesChirho ["NullaryTypeClasses"],
    FunctionalDependenciesChirho ["FunctionalDependencies"],
    UnicodeSyntaxChirho ["UnicodeSyntax"],
    ExistentialQuantificationChirho ["ExistentialQuantification"],
    MagicHashChirho ["MagicHash"],
    EmptyDataDeclsChirho ["EmptyDataDecls"],
    KindSignaturesChirho ["KindSignatures"],
    RoleAnnotationsChirho ["RoleAnnotations"],
    ParallelListCompChirho ["ParallelListComp"],
    TransformListCompChirho ["TransformListComp"],
    MonadComprehensionsChirho ["MonadComprehensions"],
    GeneralizedNewtypeDerivingChirho ["GeneralizedNewtypeDeriving", "GeneralisedNewtypeDeriving"],
    RecursiveDoChirho ["RecursiveDo", "DoRec"],
    PostfixOperatorsChirho ["PostfixOperators"],
    TupleSectionsChirho ["TupleSections"],
    PatternGuardsChirho ["PatternGuards"],
    LiberalTypeSynonymsChirho ["LiberalTypeSynonyms"],
    RankNTypesChirho ["RankNTypes", "Rank2Types", "PolymorphicComponents"],
    ImpredicativeTypesChirho ["ImpredicativeTypes"],
    TypeOperatorsChirho ["TypeOperators"],
    ExplicitNamespacesChirho ["ExplicitNamespaces"],
    PackageImportsChirho ["PackageImports"],
    ExplicitForAllChirho ["ExplicitForAll"],
    AlternativeLayoutRuleChirho ["AlternativeLayoutRule"],
    AlternativeLayoutRuleTransitionalChirho ["AlternativeLayoutRuleTransitional"],
    DatatypeContextsChirho ["DatatypeContexts"],
    NondecreasingIndentationChirho ["NondecreasingIndentation"],
    RelaxedLayoutChirho ["RelaxedLayout"],
    TraditionalRecordSyntaxChirho ["TraditionalRecordSyntax"],
    LambdaCaseChirho ["LambdaCase"],
    MultiWayIfChirho ["MultiWayIf"],
    BinaryLiteralsChirho ["BinaryLiterals"],
    NegativeLiteralsChirho ["NegativeLiterals"],
    HexFloatLiteralsChirho ["HexFloatLiterals"],
    DuplicateRecordFieldsChirho ["DuplicateRecordFields"],
    OverloadedLabelsChirho ["OverloadedLabels"],
    EmptyCaseChirho ["EmptyCase"],
    PatternSynonymsChirho ["PatternSynonyms"],
    PartialTypeSignaturesChirho ["PartialTypeSignatures"],
    NamedWildCardsChirho ["NamedWildCards"],
    StaticPointersChirho ["StaticPointers"],
    TypeApplicationsChirho ["TypeApplications"],
    StrictChirho ["Strict"],
    StrictDataChirho ["StrictData"],
    EmptyDataDerivingChirho ["EmptyDataDeriving"],
    NumericUnderscoresChirho ["NumericUnderscores"],
    QuantifiedConstraintsChirho ["QuantifiedConstraints"],
    StarIsTypeChirho ["StarIsType"],
    ImportQualifiedPostChirho ["ImportQualifiedPost"],
    CUSKsChirho ["CUSKs"],
    StandaloneKindSignaturesChirho ["StandaloneKindSignatures"],
    LexicalNegationChirho ["LexicalNegation"],
    FieldSelectorsChirho ["FieldSelectors"],
    OverloadedRecordDotChirho ["OverloadedRecordDot"],
    OverloadedRecordUpdateChirho ["OverloadedRecordUpdate"],
    TypeAbstractionsChirho ["TypeAbstractions"],
    ExtendedLiteralsChirho ["ExtendedLiterals"],
    ListTuplePunsChirho ["ListTuplePuns"],
    MultilineStringsChirho ["MultilineStrings"],
    ExplicitLevelImportsChirho ["ExplicitLevelImports"],
    ImplicitStagePersistenceChirho ["ImplicitStagePersistence"],
}

/// GHC's language editions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LanguageChirho {
    Haskell98Chirho,
    Haskell2010Chirho,
    GHC2021Chirho,
    GHC2024Chirho,
}

impl LanguageChirho {
    pub const ALL_CHIRHO: &'static [Self] = &[
        Self::Haskell98Chirho,
        Self::Haskell2010Chirho,
        Self::GHC2021Chirho,
        Self::GHC2024Chirho,
    ];

    /// What GHC 9.14.1 uses when no edition is named.
    pub const DEFAULT_CHIRHO: Self = Self::GHC2021Chirho;

    pub const fn name_chirho(self) -> &'static str {
        match self {
            Self::Haskell98Chirho => "Haskell98",
            Self::Haskell2010Chirho => "Haskell2010",
            Self::GHC2021Chirho => "GHC2021",
            Self::GHC2024Chirho => "GHC2024",
        }
    }

    pub fn from_name_chirho(name_chirho: &str) -> Option<Self> {
        Self::ALL_CHIRHO
            .iter()
            .copied()
            .find(|language_chirho| language_chirho.name_chirho() == name_chirho)
    }

    /// `languageExtensions`: what the edition has on.
    pub const fn extensions_chirho(self) -> &'static [ExtensionChirho] {
        use ExtensionChirho::*;
        match self {
            Self::Haskell98Chirho => &[
                CUSKsChirho,
                DatatypeContextsChirho,
                DeepSubsumptionChirho,
                FieldSelectorsChirho,
                ImplicitPreludeChirho,
                ImplicitStagePersistenceChirho,
                ListTuplePunsChirho,
                MonomorphismRestrictionChirho,
                NPlusKPatternsChirho,
                NondecreasingIndentationChirho,
                StarIsTypeChirho,
                TraditionalRecordSyntaxChirho,
            ],
            Self::Haskell2010Chirho => &[
                CUSKsChirho,
                DatatypeContextsChirho,
                DeepSubsumptionChirho,
                DoAndIfThenElseChirho,
                EmptyDataDeclsChirho,
                FieldSelectorsChirho,
                ForeignFunctionInterfaceChirho,
                ImplicitPreludeChirho,
                ImplicitStagePersistenceChirho,
                ListTuplePunsChirho,
                MonomorphismRestrictionChirho,
                PatternGuardsChirho,
                RelaxedPolyRecChirho,
                StarIsTypeChirho,
                TraditionalRecordSyntaxChirho,
            ],
            Self::GHC2021Chirho => &[
                BangPatternsChirho,
                BinaryLiteralsChirho,
                ConstrainedClassMethodsChirho,
                ConstraintKindsChirho,
                DeriveDataTypeableChirho,
                DeriveFoldableChirho,
                DeriveFunctorChirho,
                DeriveGenericChirho,
                DeriveLiftChirho,
                DeriveTraversableChirho,
                DoAndIfThenElseChirho,
                EmptyCaseChirho,
                EmptyDataDeclsChirho,
                EmptyDataDerivingChirho,
                ExistentialQuantificationChirho,
                ExplicitForAllChirho,
                FieldSelectorsChirho,
                FlexibleContextsChirho,
                FlexibleInstancesChirho,
                ForeignFunctionInterfaceChirho,
                GADTSyntaxChirho,
                GeneralizedNewtypeDerivingChirho,
                HexFloatLiteralsChirho,
                ImplicitPreludeChirho,
                ImplicitStagePersistenceChirho,
                ImportQualifiedPostChirho,
                InstanceSigsChirho,
                KindSignaturesChirho,
                ListTuplePunsChirho,
                MonomorphismRestrictionChirho,
                MultiParamTypeClassesChirho,
                NamedFieldPunsChirho,
                NamedWildCardsChirho,
                NumericUnderscoresChirho,
                PatternGuardsChirho,
                PolyKindsChirho,
                PostfixOperatorsChirho,
                RankNTypesChirho,
                RelaxedPolyRecChirho,
                ScopedTypeVariablesChirho,
                StandaloneDerivingChirho,
                StandaloneKindSignaturesChirho,
                StarIsTypeChirho,
                TraditionalRecordSyntaxChirho,
                TupleSectionsChirho,
                TypeApplicationsChirho,
                TypeOperatorsChirho,
                TypeSynonymInstancesChirho,
            ],
            Self::GHC2024Chirho => &[
                BangPatternsChirho,
                BinaryLiteralsChirho,
                ConstrainedClassMethodsChirho,
                ConstraintKindsChirho,
                DataKindsChirho,
                DeriveDataTypeableChirho,
                DeriveFoldableChirho,
                DeriveFunctorChirho,
                DeriveGenericChirho,
                DeriveLiftChirho,
                DeriveTraversableChirho,
                DerivingStrategiesChirho,
                DisambiguateRecordFieldsChirho,
                DoAndIfThenElseChirho,
                EmptyCaseChirho,
                EmptyDataDeclsChirho,
                EmptyDataDerivingChirho,
                ExistentialQuantificationChirho,
                ExplicitForAllChirho,
                ExplicitNamespacesChirho,
                FieldSelectorsChirho,
                FlexibleContextsChirho,
                FlexibleInstancesChirho,
                ForeignFunctionInterfaceChirho,
                GADTSyntaxChirho,
                GADTsChirho,
                GeneralizedNewtypeDerivingChirho,
                HexFloatLiteralsChirho,
                ImplicitPreludeChirho,
                ImplicitStagePersistenceChirho,
                ImportQualifiedPostChirho,
                InstanceSigsChirho,
                KindSignaturesChirho,
                LambdaCaseChirho,
                ListTuplePunsChirho,
                MonoLocalBindsChirho,
                MonomorphismRestrictionChirho,
                MultiParamTypeClassesChirho,
                NamedFieldPunsChirho,
                NamedWildCardsChirho,
                NumericUnderscoresChirho,
                PatternGuardsChirho,
                PolyKindsChirho,
                PostfixOperatorsChirho,
                RankNTypesChirho,
                RelaxedPolyRecChirho,
                RoleAnnotationsChirho,
                ScopedTypeVariablesChirho,
                StandaloneDerivingChirho,
                StandaloneKindSignaturesChirho,
                StarIsTypeChirho,
                TraditionalRecordSyntaxChirho,
                TupleSectionsChirho,
                TypeApplicationsChirho,
                TypeOperatorsChirho,
                TypeSynonymInstancesChirho,
            ],
        }
    }
}

impl ExtensionChirho {
    /// The extension a `LANGUAGE` word names, and whether the word turns it on: `NoX` turns
    /// `X` off.
    pub fn from_word_chirho(word_chirho: &str) -> Option<(Self, bool)> {
        let named_chirho = |name_chirho: &str| {
            Self::ALL_CHIRHO
                .iter()
                .copied()
                .find(|extension_chirho| extension_chirho.names_chirho().contains(&name_chirho))
        };
        named_chirho(word_chirho)
            .map(|extension_chirho| (extension_chirho, true))
            .or_else(|| {
                named_chirho(word_chirho.strip_prefix("No")?)
                    .map(|extension_chirho| (extension_chirho, false))
            })
    }

    /// `impliedXFlags`: what turning this extension on does to others. Turning it off does
    /// nothing to them.
    pub const fn implies_chirho(self) -> &'static [OnOffChirho] {
        use ExtensionChirho::*;
        use OnOffChirho::{OffChirho as Off, OnChirho as On};
        match self {
            JavaScriptFFIChirho => &[On(InterruptibleFFIChirho)],
            ParallelArraysChirho => &[On(ParallelListCompChirho)],
            TemplateHaskellChirho => &[On(TemplateHaskellQuotesChirho)],
            ScopedTypeVariablesChirho => &[On(ExplicitForAllChirho)],
            UnboxedTuplesChirho => &[On(UnboxedSumsChirho)],
            UnliftedDatatypesChirho => &[On(DataKindsChirho), On(StandaloneKindSignaturesChirho)],
            TypeFamiliesChirho => &[
                On(MonoLocalBindsChirho),
                On(KindSignaturesChirho),
                On(ExplicitNamespacesChirho),
            ],
            TypeFamilyDependenciesChirho => &[On(TypeFamiliesChirho)],
            TypeInTypeChirho => &[
                On(DataKindsChirho),
                On(PolyKindsChirho),
                On(KindSignaturesChirho),
            ],
            RecordWildCardsChirho => &[On(DisambiguateRecordFieldsChirho)],
            GADTsChirho => &[On(GADTSyntaxChirho), On(MonoLocalBindsChirho)],
            RebindableSyntaxChirho => &[Off(ImplicitPreludeChirho)],
            PolyKindsChirho => &[On(KindSignaturesChirho)],
            LinearTypesChirho => &[On(MonoLocalBindsChirho)],
            AutoDeriveTypeableChirho => &[On(DeriveDataTypeableChirho)],
            DeriveTraversableChirho => &[On(DeriveFunctorChirho), On(DeriveFoldableChirho)],
            DerivingViaChirho => &[On(DerivingStrategiesChirho)],
            FlexibleInstancesChirho => &[On(TypeSynonymInstancesChirho)],
            MultiParamTypeClassesChirho => &[On(ConstrainedClassMethodsChirho)],
            FunctionalDependenciesChirho => &[On(MultiParamTypeClassesChirho)],
            ExistentialQuantificationChirho => &[On(ExplicitForAllChirho)],
            MonadComprehensionsChirho => &[On(ParallelListCompChirho)],
            LiberalTypeSynonymsChirho => &[On(ExplicitForAllChirho)],
            RankNTypesChirho => &[On(ExplicitForAllChirho)],
            ImpredicativeTypesChirho => &[On(RankNTypesChirho)],
            TypeOperatorsChirho => &[On(ExplicitNamespacesChirho)],
            DuplicateRecordFieldsChirho => &[On(DisambiguateRecordFieldsChirho)],
            StrictChirho => &[On(StrictDataChirho)],
            QuantifiedConstraintsChirho => &[On(ExplicitForAllChirho)],
            StandaloneKindSignaturesChirho => &[Off(CUSKsChirho)],
            ExplicitLevelImportsChirho => &[Off(ImplicitStagePersistenceChirho)],
            _ => &[],
        }
    }
}

/// A set of extensions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtensionSetChirho([u64; 3]);

impl ExtensionSetChirho {
    fn place_chirho(extension_chirho: ExtensionChirho) -> (usize, u64) {
        let index_chirho = extension_chirho as usize;
        (index_chirho / 64, 1 << (index_chirho % 64))
    }

    pub fn contains_chirho(&self, extension_chirho: ExtensionChirho) -> bool {
        let (word_chirho, bit_chirho) = Self::place_chirho(extension_chirho);
        self.0[word_chirho] & bit_chirho != 0
    }

    pub fn insert_chirho(&mut self, extension_chirho: ExtensionChirho) {
        let (word_chirho, bit_chirho) = Self::place_chirho(extension_chirho);
        self.0[word_chirho] |= bit_chirho;
    }

    pub fn remove_chirho(&mut self, extension_chirho: ExtensionChirho) {
        let (word_chirho, bit_chirho) = Self::place_chirho(extension_chirho);
        self.0[word_chirho] &= !bit_chirho;
    }

    /// What a language edition starts from.
    pub fn of_language_chirho(language_chirho: LanguageChirho) -> Self {
        let mut set_chirho = Self::default();
        for extension_chirho in language_chirho.extensions_chirho() {
            set_chirho.insert_chirho(*extension_chirho);
        }
        set_chirho
    }

    /// The extensions that are on after the words of a command line and of `LANGUAGE`
    /// pragmas, in order. The last edition named decides what the words are applied to,
    /// wherever it stands among them. A word that is neither an edition nor an extension
    /// (`Safe`, `Trustworthy`, `Unsafe`) changes nothing here.
    pub fn from_words_chirho<'a>(words_chirho: impl IntoIterator<Item = &'a str>) -> Self {
        let mut language_chirho = LanguageChirho::DEFAULT_CHIRHO;
        let mut switches_chirho = Vec::new();
        for word_chirho in words_chirho {
            if let Some(named_chirho) = LanguageChirho::from_name_chirho(word_chirho) {
                language_chirho = named_chirho;
            } else if let Some((extension_chirho, on_chirho)) =
                ExtensionChirho::from_word_chirho(word_chirho)
            {
                switches_chirho.push(if on_chirho {
                    OnOffChirho::OnChirho(extension_chirho)
                } else {
                    OnOffChirho::OffChirho(extension_chirho)
                });
            }
        }
        let mut set_chirho = Self::of_language_chirho(language_chirho);
        for switch_chirho in switches_chirho {
            set_chirho.apply_chirho(switch_chirho);
        }
        set_chirho
    }

    /// `setExtensionFlag'`: an extension is turned on together with what it implies.
    fn apply_chirho(&mut self, switch_chirho: OnOffChirho) {
        match switch_chirho {
            OnOffChirho::OffChirho(extension_chirho) => self.remove_chirho(extension_chirho),
            OnOffChirho::OnChirho(extension_chirho) => {
                self.insert_chirho(extension_chirho);
                // GHC folds its list from the right, so the last implication acts first.
                for implied_chirho in extension_chirho.implies_chirho().iter().rev() {
                    self.apply_chirho(*implied_chirho);
                }
            }
        }
    }
}
