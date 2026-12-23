// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC's warning flags: which there are, the words each is written with after `-W`, and
//! which are on by themselves, with `-W`, with `-Wall` and with `-Wcompat`. The table is GHC
//! 9.14.1's (`compiler/GHC/Driver/Flags.hs`), printed by
//! `reference-chirho/WarningTableChirho.hs`; a test compares them.

/// The least of GHC's sets that has a warning; a larger set has it too, except that
/// `-Wcompat` is a set of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningSetChirho {
    /// `standardWarnings`.
    DefaultChirho,
    /// `-W`.
    ExtraChirho,
    /// `-Wall`.
    AllChirho,
    /// `-Wcompat`.
    CompatChirho,
    /// `-Weverything`, or the flag itself.
    EverythingChirho,
}

macro_rules! warnings_chirho {
    ($($variant_chirho:ident $set_chirho:ident [$($name_chirho:literal),+],)+) => {
        /// GHC's `WarningFlag`, in GHC's order.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum WarningFlagChirho {
            $($variant_chirho,)+
        }

        impl WarningFlagChirho {
            /// Every warning flag, in GHC's order.
            pub const ALL_CHIRHO: &'static [Self] = &[$(Self::$variant_chirho,)+];

            /// The words GHC takes for this flag; the first is the one it prints.
            pub const fn names_chirho(self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant_chirho => &[$($name_chirho),+],)+
                }
            }

            /// Where the flag comes from when nobody names it.
            pub const fn set_chirho(self) -> WarningSetChirho {
                match self {
                    $(Self::$variant_chirho => WarningSetChirho::$set_chirho,)+
                }
            }
        }
    };
}

warnings_chirho! {
    DuplicateExportsChirho DefaultChirho ["duplicate-exports"],
    DuplicateConstraintsChirho EverythingChirho ["duplicate-constraints"],
    RedundantConstraintsChirho EverythingChirho ["redundant-constraints"],
    HiShadowsChirho AllChirho ["hi-shadowing"],
    ImplicitPreludeChirho EverythingChirho ["implicit-prelude"],
    IncompletePatternsChirho ExtraChirho ["incomplete-patterns"],
    IncompleteUniPatternsChirho AllChirho ["incomplete-uni-patterns"],
    IncompletePatternsRecUpdChirho AllChirho ["incomplete-record-updates"],
    OverflowedLiteralsChirho DefaultChirho ["overflowed-literals"],
    EmptyEnumerationsChirho DefaultChirho ["empty-enumerations"],
    MissingFieldsChirho DefaultChirho ["missing-fields"],
    MissingImportListChirho EverythingChirho ["missing-import-lists"],
    MissingMethodsChirho DefaultChirho ["missing-methods"],
    MissingSignaturesChirho AllChirho ["missing-signatures"],
    MissingLocalSignaturesChirho EverythingChirho ["missing-local-signatures"],
    NameShadowingChirho AllChirho ["name-shadowing"],
    OverlappingPatternsChirho DefaultChirho ["overlapping-patterns"],
    TypeDefaultsChirho AllChirho ["type-defaults"],
    MonomorphismChirho EverythingChirho ["monomorphism-restriction"],
    UnusedTopBindsChirho ExtraChirho ["unused-top-binds"],
    UnusedLocalBindsChirho ExtraChirho ["unused-local-binds"],
    UnusedPatternBindsChirho ExtraChirho ["unused-pattern-binds"],
    UnusedImportsChirho ExtraChirho ["unused-imports"],
    UnusedMatchesChirho ExtraChirho ["unused-matches"],
    UnusedTypePatternsChirho EverythingChirho ["unused-type-patterns"],
    UnusedForallsChirho ExtraChirho ["unused-foralls"],
    UnusedRecordWildcardsChirho AllChirho ["unused-record-wildcards"],
    RedundantBangPatternsChirho EverythingChirho ["redundant-bang-patterns"],
    RedundantRecordWildcardsChirho AllChirho ["redundant-record-wildcards"],
    DeprecatedFlagsChirho DefaultChirho ["deprecated-flags"],
    MissingMonadFailInstancesChirho EverythingChirho ["missing-monadfail-instances"],
    SemigroupChirho EverythingChirho ["semigroup"],
    DodgyExportsChirho ExtraChirho ["dodgy-exports"],
    DodgyImportsChirho ExtraChirho ["dodgy-imports"],
    OrphansChirho AllChirho ["orphans"],
    AutoOrphansChirho EverythingChirho ["auto-orphans"],
    IdentitiesChirho EverythingChirho ["identities"],
    TabsChirho DefaultChirho ["tabs"],
    UnrecognisedPragmasChirho DefaultChirho ["unrecognised-pragmas"],
    MisplacedPragmasChirho DefaultChirho ["misplaced-pragmas"],
    DodgyForeignImportsChirho DefaultChirho ["dodgy-foreign-imports"],
    UnusedDoBindChirho AllChirho ["unused-do-bind"],
    WrongDoBindChirho DefaultChirho ["wrong-do-bind"],
    AlternativeLayoutRuleTransitionalChirho DefaultChirho ["alternative-layout-rule-transitional"],
    UnsafeChirho EverythingChirho ["unsafe"],
    SafeChirho EverythingChirho ["safe"],
    TrustworthySafeChirho AllChirho ["trustworthy-safe"],
    MissedSpecsChirho EverythingChirho ["missed-specialisations", "missed-specializations"],
    AllMissedSpecsChirho EverythingChirho ["all-missed-specialisations", "all-missed-specializations"],
    UnsupportedCallingConventionsChirho DefaultChirho ["unsupported-calling-conventions"],
    UnsupportedLlvmVersionChirho DefaultChirho ["unsupported-llvm-version"],
    MissedExtraSharedLibChirho DefaultChirho ["missed-extra-shared-lib"],
    InlineRuleShadowingChirho DefaultChirho ["inline-rule-shadowing"],
    TypedHolesChirho DefaultChirho ["typed-holes"],
    PartialTypeSignaturesChirho DefaultChirho ["partial-type-signatures"],
    MissingExportedSignaturesChirho EverythingChirho ["missing-exported-signatures"],
    UntickedPromotedConstructorsChirho EverythingChirho ["unticked-promoted-constructors"],
    DerivingTypeableChirho AllChirho ["deriving-typeable"],
    DeferredTypeErrorsChirho DefaultChirho ["deferred-type-errors"],
    DeferredOutOfScopeVariablesChirho DefaultChirho ["deferred-out-of-scope-variables"],
    NonCanonicalMonadInstancesChirho DefaultChirho ["noncanonical-monad-instances"],
    NonCanonicalMonadFailInstancesChirho EverythingChirho ["noncanonical-monadfail-instances"],
    NonCanonicalMonoidInstancesChirho DefaultChirho ["noncanonical-monoid-instances"],
    MissingPatternSynonymSignaturesChirho AllChirho ["missing-pattern-synonym-signatures"],
    UnrecognisedWarningFlagsChirho DefaultChirho ["unrecognised-warning-flags"],
    SimplifiableClassConstraintsChirho DefaultChirho ["simplifiable-class-constraints"],
    CPPUndefChirho EverythingChirho ["cpp-undef"],
    UnbangedStrictPatternsChirho ExtraChirho ["unbanged-strict-patterns"],
    MissingHomeModulesChirho EverythingChirho ["missing-home-modules"],
    PartialFieldsChirho EverythingChirho ["partial-fields"],
    MissingExportListChirho EverythingChirho ["missing-export-lists"],
    InaccessibleCodeChirho DefaultChirho ["inaccessible-code"],
    StarIsTypeChirho DefaultChirho ["star-is-type"],
    StarBinderChirho DefaultChirho ["star-binder"],
    ImplicitKindVarsChirho EverythingChirho ["implicit-kind-vars"],
    SpaceAfterBangChirho DefaultChirho ["missing-space-after-bang"],
    MissingDerivingStrategiesChirho EverythingChirho ["missing-deriving-strategies"],
    PrepositiveQualifiedModuleChirho EverythingChirho ["prepositive-qualified-module"],
    UnusedPackagesChirho EverythingChirho ["unused-packages"],
    InferredSafeImportsChirho EverythingChirho ["inferred-safe-imports"],
    MissingSafeHaskellModeChirho EverythingChirho ["missing-safe-haskell-mode"],
    CompatUnqualifiedImportsChirho EverythingChirho ["compat-unqualified-imports"],
    DerivingDefaultsChirho DefaultChirho ["deriving-defaults"],
    InvalidHaddockChirho EverythingChirho ["invalid-haddock"],
    OperatorWhitespaceExtConflictChirho DefaultChirho ["operator-whitespace-ext-conflict"],
    OperatorWhitespaceChirho EverythingChirho ["operator-whitespace"],
    AmbiguousFieldsChirho DefaultChirho ["ambiguous-fields"],
    ImplicitLiftChirho EverythingChirho ["implicit-lift"],
    MissingKindSignaturesChirho EverythingChirho ["missing-kind-signatures"],
    MissingPolyKindSignaturesChirho EverythingChirho ["missing-poly-kind-signatures"],
    MissingExportedPatternSynonymSignaturesChirho EverythingChirho ["missing-exported-pattern-synonym-signatures"],
    RedundantStrictnessFlagsChirho EverythingChirho ["redundant-strictness-flags"],
    ForallIdentifierChirho EverythingChirho ["forall-identifier"],
    UnicodeBidirectionalFormatCharactersChirho DefaultChirho ["unicode-bidirectional-format-characters"],
    GADTMonoLocalBindsChirho DefaultChirho ["gadt-mono-local-binds"],
    TypeEqualityOutOfScopeChirho DefaultChirho ["type-equality-out-of-scope"],
    TypeEqualityRequiresOperatorsChirho DefaultChirho ["type-equality-requires-operators"],
    LoopySuperclassSolveChirho EverythingChirho ["loopy-superclass-solve"],
    TermVariableCaptureChirho EverythingChirho ["term-variable-capture"],
    MissingRoleAnnotationsChirho EverythingChirho ["missing-role-annotations"],
    ImplicitRhsQuantificationChirho DefaultChirho ["implicit-rhs-quantification"],
    IncompleteExportWarningsChirho AllChirho ["incomplete-export-warnings"],
    IncompleteRecordSelectorsChirho AllChirho ["incomplete-record-selectors"],
    BadlyLevelledTypesChirho DefaultChirho ["badly-levelled-types"],
    InconsistentFlagsChirho DefaultChirho ["inconsistent-flags"],
    DataKindsTCChirho EverythingChirho ["data-kinds-tc"],
    DefaultedExceptionContextChirho EverythingChirho ["defaulted-exception-context"],
    ViewPatternSignaturesChirho DefaultChirho ["view-pattern-signatures"],
    UselessSpecialisationsChirho DefaultChirho ["useless-specialisations", "useless-specializations"],
    DeprecatedPragmasChirho DefaultChirho ["deprecated-pragmas"],
    RuleLhsEqualitiesChirho DefaultChirho ["rule-lhs-equalities"],
    UnusableUnpackPragmasChirho DefaultChirho ["unusable-unpack-pragmas"],
    PatternNamespaceSpecifierChirho CompatChirho ["pattern-namespace-specifier"],
}

/// Which warnings are on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarningFlagsChirho {
    flags_chirho: [u64; 2],
    /// Categories of `WARNING` pragmas are on or off together, except those named.
    categories_chirho: bool,
    other_categories_chirho: Vec<String>,
}

/// The category of a `DEPRECATED` pragma, and of a `WARNING` that names none.
pub const DEPRECATIONS_CHIRHO: &str = "deprecations";

impl Default for WarningFlagsChirho {
    /// What GHC warns about when it is told nothing.
    fn default() -> Self {
        let mut flags_chirho = Self::none_chirho();
        flags_chirho.switch_sets_chirho(&[WarningSetChirho::DefaultChirho], true);
        flags_chirho.categories_chirho = true;
        flags_chirho
    }
}

impl WarningFlagsChirho {
    /// `-w`.
    pub const fn none_chirho() -> Self {
        Self {
            flags_chirho: [0; 2],
            categories_chirho: false,
            other_categories_chirho: Vec::new(),
        }
    }

    fn place_chirho(flag_chirho: WarningFlagChirho) -> (usize, u64) {
        let index_chirho = flag_chirho as usize;
        (index_chirho / 64, 1 << (index_chirho % 64))
    }

    /// `wopt`.
    pub fn contains_chirho(&self, flag_chirho: WarningFlagChirho) -> bool {
        let (word_chirho, bit_chirho) = Self::place_chirho(flag_chirho);
        self.flags_chirho[word_chirho] & bit_chirho != 0
    }

    /// `wopt_any_custom`, of one category.
    pub fn category_chirho(&self, name_chirho: &str) -> bool {
        self.categories_chirho
            != self
                .other_categories_chirho
                .iter()
                .any(|other_chirho| other_chirho == name_chirho)
    }

    /// `wopt_set` and `wopt_unset`.
    pub fn switch_chirho(&mut self, flag_chirho: WarningFlagChirho, is_on_chirho: bool) {
        let (word_chirho, bit_chirho) = Self::place_chirho(flag_chirho);
        if is_on_chirho {
            self.flags_chirho[word_chirho] |= bit_chirho;
        } else {
            self.flags_chirho[word_chirho] &= !bit_chirho;
        }
    }

    fn switch_category_chirho(&mut self, name_chirho: &str, is_on_chirho: bool) {
        self.other_categories_chirho
            .retain(|other_chirho| other_chirho != name_chirho);
        if self.categories_chirho != is_on_chirho {
            self.other_categories_chirho.push(name_chirho.to_owned());
        }
    }

    fn switch_all_categories_chirho(&mut self, is_on_chirho: bool) {
        self.categories_chirho = is_on_chirho;
        self.other_categories_chirho.clear();
    }

    fn switch_sets_chirho(&mut self, sets_chirho: &[WarningSetChirho], is_on_chirho: bool) {
        for flag_chirho in WarningFlagChirho::ALL_CHIRHO {
            if sets_chirho.contains(&flag_chirho.set_chirho()) {
                self.switch_chirho(*flag_chirho, is_on_chirho);
            }
        }
    }

    /// Reads one word of a command line or an options pragma: `-Wall`, `-Wname`,
    /// `-Wno-name`, the older `-fwarn-name` and `-fno-warn-name`, and `-w`. No answer is a
    /// word that is no warning flag.
    pub fn apply_word_chirho(&mut self, word_chirho: &str) -> Option<()> {
        match word_chirho {
            "-w" | "-Wnot" => {
                *self = Self::none_chirho();
                return Some(());
            }
            "-W" => return self.switch_name_chirho("extra", true),
            _ => {}
        }
        if let Some(name_chirho) = word_chirho
            .strip_prefix("-Wno-")
            .or_else(|| word_chirho.strip_prefix("-fno-warn-"))
        {
            return self.switch_name_chirho(name_chirho, false);
        }
        self.switch_name_chirho(
            word_chirho
                .strip_prefix("-W")
                .or_else(|| word_chirho.strip_prefix("-fwarn-"))?,
            true,
        )
    }

    fn switch_name_chirho(&mut self, name_chirho: &str, is_on_chirho: bool) -> Option<()> {
        use WarningSetChirho::{
            AllChirho, CompatChirho, DefaultChirho, EverythingChirho, ExtraChirho,
        };
        let sets_chirho: &[WarningSetChirho] = match name_chirho {
            "default" => &[DefaultChirho],
            "extra" => &[DefaultChirho, ExtraChirho],
            "all" => &[DefaultChirho, ExtraChirho, AllChirho],
            "everything" => &[
                DefaultChirho,
                ExtraChirho,
                AllChirho,
                CompatChirho,
                EverythingChirho,
            ],
            "compat" => {
                self.switch_sets_chirho(&[CompatChirho], is_on_chirho);
                return Some(());
            }
            "extended-warnings" => {
                self.switch_all_categories_chirho(is_on_chirho);
                return Some(());
            }
            "unused-binds" => {
                for flag_chirho in [
                    WarningFlagChirho::UnusedTopBindsChirho,
                    WarningFlagChirho::UnusedLocalBindsChirho,
                    WarningFlagChirho::UnusedPatternBindsChirho,
                ] {
                    self.switch_chirho(flag_chirho, is_on_chirho);
                }
                return Some(());
            }
            DEPRECATIONS_CHIRHO | "warnings-deprecations" => {
                self.switch_category_chirho(DEPRECATIONS_CHIRHO, is_on_chirho);
                return Some(());
            }
            _ if name_chirho.starts_with("x-") => {
                self.switch_category_chirho(name_chirho, is_on_chirho);
                return Some(());
            }
            _ => {
                let flag_chirho = WarningFlagChirho::ALL_CHIRHO
                    .iter()
                    .find(|flag_chirho| flag_chirho.names_chirho().contains(&name_chirho))?;
                self.switch_chirho(*flag_chirho, is_on_chirho);
                return Some(());
            }
        };
        self.switch_sets_chirho(sets_chirho, is_on_chirho);
        self.switch_all_categories_chirho(is_on_chirho);
        Some(())
    }
}
