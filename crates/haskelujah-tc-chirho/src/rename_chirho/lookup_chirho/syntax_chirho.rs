// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The functions that notation stands for: the standard ones, or with `RebindableSyntax`
//! and `QualifiedDo` the ones the source chooses. The end of `compiler/GHC/Rename/Env.hs`,
//! and the names from `compiler/GHC/Builtin/Names.hs` that the renamer writes.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    HsDoFlavourChirho, HsExprChirho, HsStmtContextChirho, INTERNAL_UNIT_CHIRHO, ModuleChirho,
    ModuleNameChirho, NameChirho, NameSpaceChirho, OccNameChirho, PassChirho, RdrNameChirho,
    WithUserRdrChirho, external_name_chirho,
};

use super::unbound_chirho::WhatLookingChirho;
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::pass_chirho::{RnChirho, SyntaxExprRnChirho};
use crate::rename_chirho::reader_chirho::{
    ConLikeInfoChirho, FreeVarsChirho, GreInfoChirho, NameSetChirho,
};
use crate::rename_chirho::scope_chirho::gen_hs_var_chirho;

macro_rules! known_names_chirho {
    ($($module_chirho:literal { $($space_chirho:ident $text_chirho:literal => $key_chirho:ident,)* })*) => {
        /// A name that the compiler writes itself.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum KnownNameChirho {
            $($($key_chirho,)*)*
        }

        impl KnownNameChirho {
            pub const ALL_CHIRHO: &[Self] = &[$($(Self::$key_chirho,)*)*];

            pub fn name_chirho(self) -> NameChirho {
                let (module_chirho, occ_chirho) = match self {
                    $($(Self::$key_chirho => (
                        $module_chirho,
                        OccNameChirho::$space_chirho($text_chirho),
                    ),)*)*
                };
                external_name_chirho(
                    ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, module_chirho),
                    occ_chirho,
                )
            }
        }
    };
}

known_names_chirho! {
    "GHC.Internal.Base" {
        var_chirho ">>=" => BindMChirho,
        var_chirho ">>" => ThenMChirho,
        var_chirho "return" => ReturnMChirho,
        var_chirho "fmap" => FmapChirho,
        var_chirho "pure" => PureAChirho,
        var_chirho "<*>" => ApAChirho,
        var_chirho "*>" => ThenAChirho,
        var_chirho "join" => JoinMChirho,
        var_chirho "mappend" => MappendChirho,
        var_chirho "mempty" => MemptyChirho,
        var_chirho "<>" => SappendChirho,
        var_chirho "mconcat" => MconcatChirho,
        var_chirho "otherwise" => OtherwiseIdChirho,
        var_chirho "assert" => AssertChirho,
        var_chirho "." => ComposeChirho,
        tc_chirho "Monad" => MonadClassChirho,
        tc_chirho "Applicative" => ApplicativeClassChirho,
        tc_chirho "Functor" => FunctorClassChirho,
        tc_chirho "Monoid" => MonoidClassChirho,
        tc_chirho "Semigroup" => SemigroupClassChirho,
    }
    "GHC.Internal.Control.Monad.Fail" {
        var_chirho "fail" => FailMChirho,
        tc_chirho "MonadFail" => MonadFailClassChirho,
    }
    "GHC.Internal.Control.Monad.Fix" {
        var_chirho "mfix" => MfixChirho,
    }
    "GHC.Internal.Control.Monad.Zip" {
        var_chirho "mzip" => MzipChirho,
    }
    "GHC.Internal.Control.Monad" {
        var_chirho "guard" => GuardMChirho,
    }
    "GHC.Internal.Num" {
        var_chirho "fromInteger" => FromIntegerChirho,
        var_chirho "negate" => NegateChirho,
        var_chirho "-" => MinusChirho,
    }
    "GHC.Internal.Real" {
        var_chirho "fromRational" => FromRationalChirho,
    }
    "GHC.Internal.Data.String" {
        var_chirho "fromString" => FromStringChirho,
    }
    "GHC.Internal.IsList" {
        var_chirho "fromList" => FromListChirho,
        var_chirho "fromListN" => FromListNChirho,
        var_chirho "toList" => ToListChirho,
    }
    "GHC.Internal.Classes" {
        var_chirho "==" => EqChirho,
        var_chirho ">=" => GeChirho,
    }
    "GHC.Internal.Enum" {
        var_chirho "enumFrom" => EnumFromChirho,
        var_chirho "enumFromThen" => EnumFromThenChirho,
        var_chirho "enumFromTo" => EnumFromToChirho,
        var_chirho "enumFromThenTo" => EnumFromThenToChirho,
    }
    "GHC.Internal.OverloadedLabels" {
        var_chirho "fromLabel" => FromLabelChirho,
    }
    "GHC.Internal.Records" {
        var_chirho "getField" => GetFieldChirho,
        var_chirho "setField" => SetFieldChirho,
    }
    "GHC.Internal.Control.Arrow" {
        var_chirho "arr" => ArrAChirho,
        var_chirho "first" => FirstAChirho,
        var_chirho "app" => AppAChirho,
        var_chirho "|||" => ChoiceAChirho,
        var_chirho "loop" => LoopAChirho,
    }
    "GHC.Internal.Desugar" {
        var_chirho ">>>" => ComposeAChirho,
        var_chirho "toAnnotationWrapper" => ToAnnotationWrapperChirho,
    }
    "GHC.Internal.IO.Exception" {
        var_chirho "assertError" => AssertErrorChirho,
    }
    "GHC.Internal.Prim" {
        var_chirho "leftSection" => LeftSectionChirho,
        var_chirho "rightSection" => RightSectionChirho,
    }
    "GHC.Internal.TopHandler" {
        var_chirho "runMainIO" => RunMainIOChirho,
    }
    "GHC.Internal.TH.Lift" {
        var_chirho "lift" => LiftChirho,
        var_chirho "liftString" => LiftStringChirho,
    }
    "GHC.Internal.TH.Syntax" {
        var_chirho "unsafeCodeCoerce" => UnsafeCodeCoerceChirho,
    }
    "GHC.Internal.TH.Quote" {
        quasi_quoter_field_chirho "quoteExp" => QuoteExpChirho,
        quasi_quoter_field_chirho "quotePat" => QuotePatChirho,
        quasi_quoter_field_chirho "quoteType" => QuoteTypeChirho,
        quasi_quoter_field_chirho "quoteDec" => QuoteDecChirho,
    }
}

/// `mkSyntaxExpr` of a name.
pub fn syntax_expr_chirho(name_chirho: NameChirho) -> SyntaxExprRnChirho {
    Some(Box::new(gen_hs_var_chirho(name_chirho)))
}

/// `qualifiedDoModuleName_maybe`.
pub fn qualified_do_module_chirho<P: PassChirho>(
    ctxt_chirho: &HsStmtContextChirho<P>,
) -> Option<ModuleNameChirho> {
    match ctxt_chirho {
        HsStmtContextChirho::HsDoStmtChirho(
            HsDoFlavourChirho::DoExprChirho(module_chirho)
            | HsDoFlavourChirho::MDoExprChirho(module_chirho),
        ) => *module_chirho,
        _ => None,
    }
}

impl TcMChirho<'_> {
    /// `lookupIfThenElse`.
    pub fn lookup_if_then_else_chirho(self) -> Option<NameChirho> {
        self.xopt_chirho(ExtensionChirho::RebindableSyntaxChirho)
            .then(|| {
                self.lookup_occ_chirho(
                    WhatLookingChirho::NoneChirho,
                    RdrNameChirho::unqual_chirho(NameSpaceChirho::VarNameChirho, "ifThenElse"),
                )
            })
    }

    /// `lookupSyntaxName`.
    pub fn lookup_syntax_name_chirho(
        self,
        standard_chirho: KnownNameChirho,
    ) -> (NameChirho, FreeVarsChirho) {
        let name_chirho = standard_chirho.name_chirho();
        if !self.xopt_chirho(ExtensionChirho::RebindableSyntaxChirho) {
            return (name_chirho, NameSetChirho::new_chirho());
        }
        let own_chirho = self.lookup_occ_chirho(
            WhatLookingChirho::NoneChirho,
            RdrNameChirho::UnqualChirho(name_chirho.occ_chirho()),
        );
        (own_chirho, NameSetChirho::unit_chirho(own_chirho))
    }

    /// `lookupSyntaxExpr`.
    pub fn lookup_syntax_expr_chirho(
        self,
        standard_chirho: KnownNameChirho,
    ) -> (HsExprChirho<RnChirho>, FreeVarsChirho) {
        let (name_chirho, fvs_chirho) = self.lookup_syntax_name_chirho(standard_chirho);
        (gen_hs_var_chirho(name_chirho), fvs_chirho)
    }

    /// `lookupSyntax`.
    pub fn lookup_syntax_chirho(
        self,
        standard_chirho: KnownNameChirho,
    ) -> (SyntaxExprRnChirho, FreeVarsChirho) {
        let (name_chirho, fvs_chirho) = self.lookup_syntax_name_chirho(standard_chirho);
        (syntax_expr_chirho(name_chirho), fvs_chirho)
    }

    /// `lookupNameWithQualifier`.
    pub fn lookup_with_qualifier_chirho(
        self,
        standard_chirho: KnownNameChirho,
        module_chirho: ModuleNameChirho,
    ) -> (NameChirho, FreeVarsChirho) {
        let name_chirho = self.lookup_occ_chirho(
            WhatLookingChirho::NoneChirho,
            RdrNameChirho::QualChirho(module_chirho, standard_chirho.name_chirho().occ_chirho()),
        );
        (name_chirho, NameSetChirho::unit_chirho(name_chirho))
    }

    /// `lookupQualifiedDoName`.
    pub fn lookup_qualified_do_name_chirho<P: PassChirho>(
        self,
        ctxt_chirho: &HsStmtContextChirho<P>,
        standard_chirho: KnownNameChirho,
    ) -> (NameChirho, FreeVarsChirho) {
        match qualified_do_module_chirho(ctxt_chirho) {
            Some(module_chirho) => {
                self.lookup_with_qualifier_chirho(standard_chirho, module_chirho)
            }
            None => self.lookup_syntax_name_chirho(standard_chirho),
        }
    }

    /// `lookupQualifiedDo`.
    pub fn lookup_qualified_do_chirho<P: PassChirho>(
        self,
        ctxt_chirho: &HsStmtContextChirho<P>,
        standard_chirho: KnownNameChirho,
    ) -> (SyntaxExprRnChirho, FreeVarsChirho) {
        let (name_chirho, fvs_chirho) =
            self.lookup_qualified_do_name_chirho(ctxt_chirho, standard_chirho);
        (syntax_expr_chirho(name_chirho), fvs_chirho)
    }

    /// `irrefutableConLikeRn`: whether a pattern of this constructor always matches: it is
    /// the only one of its type, or a pattern synonym that is `COMPLETE` by itself.
    pub fn irrefutable_con_like_chirho(self, con_chirho: WithUserRdrChirho) -> bool {
        let name_chirho = con_chirho.name_chirho;
        match self.lookup_info_chirho(name_chirho) {
            GreInfoChirho::IAmConLikeChirho(info_chirho) => {
                match &info_chirho.con_like_info_chirho {
                    ConLikeInfoChirho::ConIsDataChirho(cons_chirho) => cons_chirho.len() == 1,
                    ConLikeInfoChirho::ConIsPatSynChirho => {
                        self.rn_gbl_chirho().tcg_complete_matches_chirho.iter().any(
                            |match_chirho| {
                                match_chirho.cm_result_ty_con_chirho.is_none()
                                    && match_chirho.cm_con_likes_chirho.as_slice() == [name_chirho]
                            },
                        )
                    }
                }
            }
            _ => false,
        }
    }
}

/// The occurrence of a field of `QuasiQuoter`.
trait QuasiQuoterFieldChirho {
    fn quasi_quoter_field_chirho(text_chirho: &str) -> Self;
}

impl QuasiQuoterFieldChirho for OccNameChirho {
    fn quasi_quoter_field_chirho(text_chirho: &str) -> Self {
        Self::field_chirho("QuasiQuoter".into(), text_chirho.into())
    }
}
