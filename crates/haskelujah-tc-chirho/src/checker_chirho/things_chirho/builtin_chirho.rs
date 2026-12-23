// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The type constructors the checker itself has to know: GHC's keys
//! (`compiler/GHC/Builtin/Names.hs`, `compiler/GHC/Builtin/Types.hs` and
//! `compiler/GHC/Builtin/Types/Prim.hs`). They are declared in the library's interfaces
//! like any other; here is only which names they are.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::{Cell, OnceCell};
use std::collections::HashMap;

use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho,
    external_name_chirho,
};

use super::con_like_chirho::TyThingChirho;
use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::environment_chirho::lookup_global_chirho;
use crate::checker_chirho::types_chirho::{
    FunTyFlagChirho, KindChirho, MultChirho, TypeChirho, mk_ty_con_ty_chirho,
};

/// The levity of a boxed type: `Levity` as a value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LevityChirho {
    LiftedChirho,
    UnliftedChirho,
}

macro_rules! ty_con_keys_chirho {
    ($($module_chirho:literal { $($space_chirho:ident $text_chirho:literal => $key_chirho:ident,)* })*) => {
        /// `TyConKey`: a type constructor, or a data constructor used as a type.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum TyConKeyChirho {
            $($($key_chirho,)*)*
        }

        impl TyConKeyChirho {
            pub const ALL_CHIRHO: &[Self] = &[$($(Self::$key_chirho,)*)*];

            fn spelling_chirho(self) -> (&'static str, NameSpaceChirho, &'static str) {
                match self {
                    $($(Self::$key_chirho => (
                        $module_chirho,
                        NameSpaceChirho::$space_chirho,
                        $text_chirho,
                    ),)*)*
                }
            }
        }
    };
}

ty_con_keys_chirho! {
    "GHC.Internal.Prim" {
        TcClsNameChirho "FUN" => FunKeyChirho,
        TcClsNameChirho "-=>" => TcArrowKeyChirho,
        TcClsNameChirho "=>" => CtArrowKeyChirho,
        TcClsNameChirho "==>" => CcArrowKeyChirho,
        TcClsNameChirho "TYPE" => TypePrimKeyChirho,
        TcClsNameChirho "CONSTRAINT" => ConstraintPrimKeyChirho,
        TcClsNameChirho "~#" => EqPrimKeyChirho,
        TcClsNameChirho "~R#" => EqReprPrimKeyChirho,
        TcClsNameChirho "Char#" => CharPrimKeyChirho,
        TcClsNameChirho "Int#" => IntPrimKeyChirho,
        TcClsNameChirho "Int8#" => Int8PrimKeyChirho,
        TcClsNameChirho "Int16#" => Int16PrimKeyChirho,
        TcClsNameChirho "Int32#" => Int32PrimKeyChirho,
        TcClsNameChirho "Int64#" => Int64PrimKeyChirho,
        TcClsNameChirho "Word#" => WordPrimKeyChirho,
        TcClsNameChirho "Word8#" => Word8PrimKeyChirho,
        TcClsNameChirho "Word16#" => Word16PrimKeyChirho,
        TcClsNameChirho "Word32#" => Word32PrimKeyChirho,
        TcClsNameChirho "Word64#" => Word64PrimKeyChirho,
        TcClsNameChirho "Float#" => FloatPrimKeyChirho,
        TcClsNameChirho "Double#" => DoublePrimKeyChirho,
        TcClsNameChirho "Addr#" => AddrPrimKeyChirho,
        TcClsNameChirho "State#" => StatePrimKeyChirho,
        TcClsNameChirho "RealWorld" => RealWorldKeyChirho,
        TcClsNameChirho "Proxy#" => ProxyPrimKeyChirho,
    }
    "GHC.Internal.Types" {
        TcClsNameChirho "Type" => LiftedTypeKindKeyChirho,
        TcClsNameChirho "UnliftedType" => UnliftedTypeKindKeyChirho,
        TcClsNameChirho "ZeroBitType" => ZeroBitTypeKindKeyChirho,
        TcClsNameChirho "Constraint" => ConstraintKindKeyChirho,
        TcClsNameChirho "LiftedRep" => LiftedRepKeyChirho,
        TcClsNameChirho "UnliftedRep" => UnliftedRepKeyChirho,
        TcClsNameChirho "ZeroBitRep" => ZeroBitRepKeyChirho,
        TcClsNameChirho "Levity" => LevityKeyChirho,
        DataNameChirho "Lifted" => LiftedKeyChirho,
        DataNameChirho "Unlifted" => UnliftedKeyChirho,
        TcClsNameChirho "RuntimeRep" => RuntimeRepKeyChirho,
        DataNameChirho "BoxedRep" => BoxedRepKeyChirho,
        DataNameChirho "TupleRep" => TupleRepKeyChirho,
        DataNameChirho "SumRep" => SumRepKeyChirho,
        TcClsNameChirho "VecCount" => VecCountKeyChirho,
        TcClsNameChirho "VecElem" => VecElemKeyChirho,
        TcClsNameChirho "Multiplicity" => MultiplicityKeyChirho,
        TcClsNameChirho "MultMul" => MultMulKeyChirho,
        DataNameChirho "Many" => ManyKeyChirho,
        DataNameChirho "One" => OneKeyChirho,
        TcClsNameChirho "->" => UnrestrictedFunKeyChirho,
        TcClsNameChirho "~" => EqKeyChirho,
        TcClsNameChirho "~~" => HeqKeyChirho,
        TcClsNameChirho "Coercible" => CoercibleKeyChirho,
        TcClsNameChirho "Any" => AnyKeyChirho,
        TcClsNameChirho "ZonkAny" => ZonkAnyKeyChirho,
        TcClsNameChirho "Symbol" => SymbolKeyChirho,
        TcClsNameChirho "Char" => CharKeyChirho,
        TcClsNameChirho "Bool" => BoolKeyChirho,
        DataNameChirho "True" => TrueKeyChirho,
        DataNameChirho "False" => FalseKeyChirho,
        TcClsNameChirho "Ordering" => OrderingKeyChirho,
        DataNameChirho "LT" => OrdLtKeyChirho,
        DataNameChirho "EQ" => OrdEqKeyChirho,
        DataNameChirho "GT" => OrdGtKeyChirho,
        TcClsNameChirho "Int" => IntKeyChirho,
        TcClsNameChirho "Word" => WordKeyChirho,
        TcClsNameChirho "Float" => FloatKeyChirho,
        TcClsNameChirho "Double" => DoubleKeyChirho,
        TcClsNameChirho "List" => ListKeyChirho,
        DataNameChirho "[]" => NilKeyChirho,
        DataNameChirho ":" => ConsKeyChirho,
        TcClsNameChirho "IO" => IoKeyChirho,
    }
    "GHC.Internal.Tuple" {
        TcClsNameChirho "Unit" => UnitKeyChirho,
    }
    "GHC.Internal.Maybe" {
        TcClsNameChirho "Maybe" => MaybeKeyChirho,
        DataNameChirho "Nothing" => NothingKeyChirho,
        DataNameChirho "Just" => JustKeyChirho,
    }
    "GHC.Internal.Bignum.Integer" {
        TcClsNameChirho "Integer" => IntegerKeyChirho,
    }
    "GHC.Internal.Bignum.Natural" {
        TcClsNameChirho "Natural" => NaturalKeyChirho,
    }
    "GHC.Internal.Base" {
        TcClsNameChirho "String" => StringKeyChirho,
    }
    "GHC.Internal.Classes" {
        TcClsNameChirho "IP" => IpKeyChirho,
    }
    "GHC.Internal.Stack.Types" {
        TcClsNameChirho "CallStack" => CallStackKeyChirho,
    }
    "GHC.Internal.Exception.Context" {
        TcClsNameChirho "ExceptionContext" => ExceptionContextKeyChirho,
    }
    "GHC.Internal.TypeError" {
        TcClsNameChirho "TypeError" => TypeErrorKeyChirho,
        TcClsNameChirho "Unsatisfiable" => UnsatisfiableKeyChirho,
        DataNameChirho "Text" => ErrorTextKeyChirho,
        DataNameChirho "ShowType" => ErrorShowTypeKeyChirho,
        DataNameChirho ":<>:" => ErrorAppendKeyChirho,
        DataNameChirho ":$$:" => ErrorVertKeyChirho,
    }
    "GHC.Internal.Data.Typeable.Internal" {
        TcClsNameChirho "Typeable" => TypeableKeyChirho,
    }
    "GHC.Internal.TypeNats" {
        TcClsNameChirho "KnownNat" => KnownNatKeyChirho,
        TcClsNameChirho "+" => NatAddKeyChirho,
    }
    "GHC.Internal.TypeLits" {
        TcClsNameChirho "KnownSymbol" => KnownSymbolKeyChirho,
        TcClsNameChirho "KnownChar" => KnownCharKeyChirho,
    }
    "GHC.Internal.Records" {
        TcClsNameChirho "HasField" => HasFieldKeyChirho,
    }
    "GHC.Internal.Magic" {
        TcClsNameChirho "DataToTag" => DataToTagKeyChirho,
    }
    "GHC.Internal.Magic.Dict" {
        TcClsNameChirho "WithDict" => WithDictKeyChirho,
    }
}

impl TyConKeyChirho {
    pub fn name_chirho(self) -> NameChirho {
        let (module_chirho, space_chirho, text_chirho) = self.spelling_chirho();
        external_name_chirho(
            ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, module_chirho),
            OccNameChirho::new_chirho(space_chirho, text_chirho),
        )
    }

    /// `kindTyConKeys`, without the promoted constructors: those of these types count too.
    pub fn is_kind_key_chirho(self) -> bool {
        matches!(
            self,
            Self::LiftedTypeKindKeyChirho
                | Self::LiftedRepKeyChirho
                | Self::ConstraintKindKeyChirho
                | Self::TypePrimKeyChirho
                | Self::ConstraintPrimKeyChirho
                | Self::RuntimeRepKeyChirho
                | Self::LevityKeyChirho
                | Self::MultiplicityKeyChirho
                | Self::VecCountKeyChirho
                | Self::VecElemKeyChirho
        )
    }
}

thread_local! {
    static KEYS_CHIRHO: HashMap<NameChirho, TyConKeyChirho> = TyConKeyChirho::ALL_CHIRHO
        .iter()
        .map(|key_chirho| (key_chirho.name_chirho(), *key_chirho))
        .collect();

    static TY_CONS_CHIRHO: Vec<OnceCell<TyConChirho>> =
        vec![OnceCell::new(); TyConKeyChirho::ALL_CHIRHO.len()];

    static MANY_CHIRHO: Cell<Option<TypeChirho>> = const { Cell::new(None) };
}

/// The key of a name, if it has one.
pub(super) fn ty_con_key_chirho(name_chirho: NameChirho) -> Option<TyConKeyChirho> {
    KEYS_CHIRHO.with(|keys_chirho| keys_chirho.get(&name_chirho).copied())
}

/// The type constructor with a key; a data constructor's is the constructor as a type.
///
/// # Panics
///
/// If the library's interfaces do not declare it, which a test rules out.
pub fn ty_con_chirho(key_chirho: TyConKeyChirho) -> TyConChirho {
    let known_chirho =
        TY_CONS_CHIRHO.with(|cons_chirho| cons_chirho[key_chirho as usize].get().copied());
    known_chirho.unwrap_or_else(|| {
        let con_chirho = match lookup_global_chirho(key_chirho.name_chirho()) {
            Some(TyThingChirho::ATyConChirho(con_chirho)) => con_chirho,
            Some(TyThingChirho::AConLikeChirho(
                super::con_like_chirho::ConLikeChirho::RealDataConChirho(con_chirho),
            )) => con_chirho.promoted_chirho(),
            _ => panic!("the library does not declare {key_chirho:?}"),
        };
        TY_CONS_CHIRHO
            .with(|cons_chirho| *cons_chirho[key_chirho as usize].get_or_init(|| con_chirho))
    })
}

/// The type constructor with a key, at no arguments.
pub fn ty_con_ty_chirho(key_chirho: TyConKeyChirho) -> TypeChirho {
    mk_ty_con_ty_chirho(ty_con_chirho(key_chirho))
}

/// `ManyTy`.
pub fn many_ty_chirho() -> MultChirho {
    MANY_CHIRHO.get().unwrap_or_else(|| {
        let many_chirho = ty_con_ty_chirho(TyConKeyChirho::ManyKeyChirho);
        MANY_CHIRHO.set(Some(many_chirho));
        many_chirho
    })
}

/// `OneTy`.
pub fn one_ty_chirho() -> MultChirho {
    ty_con_ty_chirho(TyConKeyChirho::OneKeyChirho)
}

/// `liftedTypeKind`.
pub fn lifted_type_kind_chirho() -> KindChirho {
    ty_con_ty_chirho(TyConKeyChirho::LiftedTypeKindKeyChirho)
}

/// `constraintKind`.
pub fn constraint_kind_chirho() -> KindChirho {
    ty_con_ty_chirho(TyConKeyChirho::ConstraintKindKeyChirho)
}

/// `liftedRepTy`.
pub fn lifted_rep_ty_chirho() -> TypeChirho {
    ty_con_ty_chirho(TyConKeyChirho::LiftedRepKeyChirho)
}

/// `funTyFlagTyCon`: the arrow as a type constructor.
pub fn fun_ty_flag_ty_con_chirho(flag_chirho: FunTyFlagChirho) -> TyConChirho {
    ty_con_chirho(match flag_chirho {
        FunTyFlagChirho::FtfTTChirho => TyConKeyChirho::FunKeyChirho,
        FunTyFlagChirho::FtfTCChirho => TyConKeyChirho::TcArrowKeyChirho,
        FunTyFlagChirho::FtfCTChirho => TyConKeyChirho::CtArrowKeyChirho,
        FunTyFlagChirho::FtfCCChirho => TyConKeyChirho::CcArrowKeyChirho,
    })
}

const CLASSES_CHIRHO: &str = "GHC.Internal.Classes";

/// `cTupleTyConName`: the constraint tuple of so many constraints.
pub fn c_tuple_name_chirho(arity_chirho: usize) -> NameChirho {
    let text_chirho = match arity_chirho {
        0 => "CUnit".to_owned(),
        1 => "CSolo".to_owned(),
        _ => format!("CTuple{arity_chirho}"),
    };
    external_name_chirho(
        ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, CLASSES_CHIRHO),
        OccNameChirho::tc_chirho(&*text_chirho),
    )
}

/// `isCTupleTyConName`.
pub fn is_c_tuple_name_chirho(name_chirho: NameChirho) -> bool {
    let text_chirho = name_chirho.text_chirho();
    let arity_chirho = match text_chirho {
        "CUnit" => Some(0),
        "CSolo" => Some(1),
        _ => text_chirho
            .strip_prefix("CTuple")
            .and_then(|digits_chirho| digits_chirho.parse().ok()),
    };
    arity_chirho.is_some_and(|arity_chirho| c_tuple_name_chirho(arity_chirho) == name_chirho)
}
