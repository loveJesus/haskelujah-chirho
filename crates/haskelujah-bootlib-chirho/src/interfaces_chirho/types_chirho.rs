// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! `GHC.Iface.Type`: types, binders and coercions as an interface holds them, under GHC's
//! own names. Nothing here is checked; `GHC.IfaceToCore` is the consumer's part.
//!
//! GHC's `IfaceFreeTyVar`, `IfaceFreeCoVar` and `IfaceHoleCo` never reach an interface
//! file, so they have no constructor here.
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

use super::codec_chirho::{interface_enum_chirho, interface_struct_chirho};
use super::tables_chirho::{NameIdChirho, StringIdChirho};

/// `IfExtName`: a name that means the same in every module.
pub type IfExtNameChirho = NameIdChirho;
/// `IfLclName`: a variable bound inside the declaration.
pub type IfLclNameChirho = StringIdChirho;
/// `IfaceMult`: how often a function uses its argument, a type of kind `Multiplicity`.
pub type IfaceMultChirho = IfaceTypeChirho;
pub type IfaceKindChirho = IfaceTypeChirho;
pub type IfacePredTypeChirho = IfaceTypeChirho;
pub type IfaceContextChirho = Vec<IfacePredTypeChirho>;
/// `IfaceAppArgs`: GHC's list of arguments, each with how the function takes it.
pub type IfaceAppArgsChirho = Vec<(IfaceTypeChirho, ForAllTyFlagChirho)>;

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum RoleChirho {
        0 => NominalChirho,
        1 => RepresentationalChirho,
        2 => PhantomChirho,
    }
}

interface_enum_chirho! {
    /// Whether a type variable can be given with `@`.
    #[derive(Copy)]
    pub enum SpecificityChirho {
        0 => InferredSpecChirho,
        1 => SpecifiedSpecChirho,
    }
}

interface_enum_chirho! {
    /// GHC's `Invisible InferredSpec`, `Invisible SpecifiedSpec` and `Required`.
    #[derive(Copy)]
    pub enum ForAllTyFlagChirho {
        /// `forall {a}.`
        0 => InferredChirho,
        /// `forall a.`
        1 => SpecifiedChirho,
        /// `forall a ->`
        2 => RequiredChirho,
    }
}

interface_enum_chirho! {
    /// Which arrow: argument, then result, each a type (`T`) or a constraint (`C`).
    #[derive(Copy)]
    pub enum FunTyFlagChirho {
        /// `->`
        0 => FtfTTChirho,
        /// `-=>`
        1 => FtfTCChirho,
        /// `=>`
        2 => FtfCTChirho,
        /// `==>`
        3 => FtfCCChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum TyConBndrVisChirho {
        0 => NamedTcbChirho(flag_chirho: ForAllTyFlagChirho),
        1 => AnonTcbChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum PromotionFlagChirho {
        0 => NotPromotedChirho,
        1 => IsPromotedChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum TupleSortChirho {
        0 => BoxedTupleChirho,
        1 => UnboxedTupleChirho,
        2 => ConstraintTupleChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum LeftOrRightChirho {
        0 => CLeftChirho,
        1 => CRightChirho,
    }
}

interface_struct_chirho! {
    /// `IfaceTvBndr`: a type variable and its kind.
    pub struct IfaceTvBndrChirho {
        pub name_chirho: IfLclNameChirho,
        pub kind_chirho: IfaceKindChirho,
    }
}

interface_struct_chirho! {
    /// `IfaceIdBndr`: a coercion variable, its multiplicity and its type.
    pub struct IfaceIdBndrChirho {
        pub mult_chirho: IfaceMultChirho,
        pub name_chirho: IfLclNameChirho,
        pub type_chirho: IfaceTypeChirho,
    }
}

interface_enum_chirho! {
    pub enum IfaceBndrChirho {
        0 => IfaceIdBndrChirho(binder_chirho: IfaceIdBndrChirho),
        1 => IfaceTvBndrChirho(binder_chirho: IfaceTvBndrChirho),
    }
}

interface_struct_chirho! {
    /// `IfaceTyConBinder`, a `VarBndr IfaceBndr TyConBndrVis`: a type constructor's parameter.
    pub struct IfaceTyConBinderChirho {
        pub binder_chirho: IfaceBndrChirho,
        pub visibility_chirho: TyConBndrVisChirho,
    }
}

interface_struct_chirho! {
    /// `IfaceForAllBndr`, a `VarBndr IfaceBndr ForAllTyFlag`.
    pub struct IfaceForAllBndrChirho {
        pub binder_chirho: IfaceBndrChirho,
        pub flag_chirho: ForAllTyFlagChirho,
    }
}

interface_struct_chirho! {
    /// `IfaceForAllSpecBndr`, a `VarBndr IfaceBndr Specificity`.
    pub struct IfaceForAllSpecBndrChirho {
        pub binder_chirho: IfaceBndrChirho,
        pub specificity_chirho: SpecificityChirho,
    }
}

interface_enum_chirho! {
    pub enum IfaceTyLitChirho {
        /// A natural number of any size, in decimal digits.
        0 => IfaceNumTyLitChirho(digits_chirho: StringIdChirho),
        1 => IfaceStrTyLitChirho(text_chirho: StringIdChirho),
        2 => IfaceCharTyLitChirho(character_chirho: char),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum IfaceTyConSortChirho {
        0 => IfaceNormalTyConChirho,
        1 => IfaceTupleTyConChirho(arity_chirho: u32, sort_chirho: TupleSortChirho),
        2 => IfaceSumTyConChirho(arity_chirho: u32),
        /// `~`, `~~` and `Coercible`.
        3 => IfaceEqualityTyConChirho,
    }
}

interface_struct_chirho! {
    /// `IfaceTyCon` with its `IfaceTyConInfo`.
    #[derive(Copy)]
    pub struct IfaceTyConChirho {
        pub name_chirho: IfExtNameChirho,
        pub promoted_chirho: PromotionFlagChirho,
        pub sort_chirho: IfaceTyConSortChirho,
    }
}

interface_enum_chirho! {
    pub enum IfaceTypeChirho {
        0 => IfaceTyVarChirho(name_chirho: IfLclNameChirho),
        1 => IfaceLitTyChirho(literal_chirho: IfaceTyLitChirho),
        2 => IfaceAppTyChirho(function_chirho: Box<IfaceTypeChirho>, arguments_chirho: IfaceAppArgsChirho),
        3 => IfaceFunTyChirho {
            flag_chirho: FunTyFlagChirho,
            mult_chirho: Box<IfaceMultChirho>,
            argument_chirho: Box<IfaceTypeChirho>,
            result_chirho: Box<IfaceTypeChirho>,
        },
        4 => IfaceForAllTyChirho(binder_chirho: Box<IfaceForAllBndrChirho>, body_chirho: Box<IfaceTypeChirho>),
        5 => IfaceTyConAppChirho(con_chirho: IfaceTyConChirho, arguments_chirho: IfaceAppArgsChirho),
        6 => IfaceCastTyChirho(body_chirho: Box<IfaceTypeChirho>, coercion_chirho: Box<IfaceCoercionChirho>),
        7 => IfaceCoercionTyChirho(coercion_chirho: Box<IfaceCoercionChirho>),
        /// A saturated tuple type.
        8 => IfaceTupleTyChirho {
            sort_chirho: TupleSortChirho,
            promoted_chirho: PromotionFlagChirho,
            arguments_chirho: IfaceAppArgsChirho,
        },
    }
}

interface_enum_chirho! {
    pub enum IfaceMCoercionChirho {
        0 => IfaceMReflChirho,
        1 => IfaceMCoChirho(coercion_chirho: Box<IfaceCoercionChirho>),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum IfaceAxiomRuleChirho {
        /// One of GHC's rules for its built-in families.
        0 => IfaceArXChirho(name_chirho: IfLclNameChirho),
        /// A branch of a closed family's axiom.
        1 => IfaceArBChirho(axiom_chirho: IfExtNameChirho, branch_chirho: u32),
        /// An axiom with one branch.
        2 => IfaceArUChirho(axiom_chirho: IfExtNameChirho),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum UnivCoProvenanceChirho {
        0 => PhantomProvChirho,
        1 => ProofIrrelProvChirho,
        2 => PluginProvChirho(plugin_chirho: StringIdChirho),
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum FunSelChirho {
        0 => SelMultChirho,
        1 => SelArgChirho,
        2 => SelResChirho,
    }
}

interface_enum_chirho! {
    #[derive(Copy)]
    pub enum CoSelChirho {
        0 => SelTyConChirho(index_chirho: u32, role_chirho: RoleChirho),
        1 => SelFunChirho(selector_chirho: FunSelChirho),
        2 => SelForAllChirho,
    }
}

interface_enum_chirho! {
    pub enum IfaceCoercionChirho {
        0 => IfaceReflCoChirho(type_chirho: Box<IfaceTypeChirho>),
        1 => IfaceGReflCoChirho(
            role_chirho: RoleChirho,
            type_chirho: Box<IfaceTypeChirho>,
            coercion_chirho: IfaceMCoercionChirho,
        ),
        2 => IfaceFunCoChirho {
            role_chirho: RoleChirho,
            mult_chirho: Box<IfaceCoercionChirho>,
            argument_chirho: Box<IfaceCoercionChirho>,
            result_chirho: Box<IfaceCoercionChirho>,
        },
        3 => IfaceTyConAppCoChirho(
            role_chirho: RoleChirho,
            con_chirho: IfaceTyConChirho,
            arguments_chirho: Vec<IfaceCoercionChirho>,
        ),
        4 => IfaceAppCoChirho(function_chirho: Box<IfaceCoercionChirho>, argument_chirho: Box<IfaceCoercionChirho>),
        5 => IfaceForAllCoChirho {
            binder_chirho: Box<IfaceBndrChirho>,
            left_flag_chirho: ForAllTyFlagChirho,
            right_flag_chirho: ForAllTyFlagChirho,
            kind_chirho: Box<IfaceCoercionChirho>,
            body_chirho: Box<IfaceCoercionChirho>,
        },
        6 => IfaceCoVarCoChirho(name_chirho: IfLclNameChirho),
        7 => IfaceAxiomCoChirho(rule_chirho: IfaceAxiomRuleChirho, arguments_chirho: Vec<IfaceCoercionChirho>),
        8 => IfaceUnivCoChirho {
            provenance_chirho: UnivCoProvenanceChirho,
            role_chirho: RoleChirho,
            left_chirho: Box<IfaceTypeChirho>,
            right_chirho: Box<IfaceTypeChirho>,
            dependencies_chirho: Vec<IfaceCoercionChirho>,
        },
        9 => IfaceSymCoChirho(coercion_chirho: Box<IfaceCoercionChirho>),
        10 => IfaceTransCoChirho(first_chirho: Box<IfaceCoercionChirho>, second_chirho: Box<IfaceCoercionChirho>),
        11 => IfaceSelCoChirho(selector_chirho: CoSelChirho, coercion_chirho: Box<IfaceCoercionChirho>),
        12 => IfaceLRCoChirho(side_chirho: LeftOrRightChirho, coercion_chirho: Box<IfaceCoercionChirho>),
        13 => IfaceInstCoChirho(coercion_chirho: Box<IfaceCoercionChirho>, argument_chirho: Box<IfaceCoercionChirho>),
        14 => IfaceKindCoChirho(coercion_chirho: Box<IfaceCoercionChirho>),
        15 => IfaceSubCoChirho(coercion_chirho: Box<IfaceCoercionChirho>),
    }
}
