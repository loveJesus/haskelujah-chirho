// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types: `compiler/GHC/Core/TyCo/Rep.hs`, and the functions that build them from
//! `compiler/GHC/Core/Type.hs`.
//!
//! A [`TypeChirho`] is one pointer to a node. Building the same node twice gives the same
//! pointer, so [`TypeChirho::same_chirho`] answers "yes, equal" at once. It never answers
//! "no": a type synonym is equal to what it stands for, and so are foralls that differ in
//! their variables' names. [`eq_type_chirho`](super::eq_type_chirho) is the question to ask,
//! and `==` is left out of types on purpose.
//!
//! There are no casts and no coercions in types (`DV-1` of the architecture). Kinds are
//! types, and `Type` is `TYPE LiftedRep`.
//!
//! Nodes live as long as the process and belong to the thread that made them.
//! [`interned_types_chirho`] counts them, for whoever bounds a run.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasherDefault, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, SymbolChirho};
use num_bigint::BigInt;

use super::var_chirho::{
    ForAllTyBinderChirho, ForAllTyFlagChirho, FunTyFlagChirho, InvisTvBinderChirho,
    TcTyVarDetailsChirho, TyVarChirho, TyVarDataChirho, VarBndrChirho,
};
use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho, builtin_chirho};

pub type KindChirho = TypeChirho;
/// A type of kind `Constraint`.
pub type PredTypeChirho = TypeChirho;
/// `Mult`: a type of kind `Multiplicity`.
pub type MultChirho = TypeChirho;

/// `Type`.
#[derive(Clone, Copy)]
pub struct TypeChirho(&'static TypeDataChirho);

struct TypeDataChirho {
    node_chirho: TypeNodeChirho,
    flags_chirho: TypeFlagsChirho,
    id_chirho: u32,
    kind_chirho: OnceCell<KindChirho>,
    /// The next node with the same hash.
    next_chirho: Cell<Option<TypeChirho>>,
}

/// The constructors of GHC's `Type`.
#[derive(Clone, Copy)]
pub enum TypeNodeChirho {
    TyVarTyChirho(TyVarChirho),
    /// The function is not a type constructor's application.
    AppTyChirho(TypeChirho, TypeChirho),
    /// Also an unsaturated type synonym or type family, and an arrow short of arguments.
    TyConAppChirho(TyConChirho, &'static [TypeChirho]),
    ForAllTyChirho(ForAllTyBinderChirho, TypeChirho),
    FunTyChirho {
        ft_af_chirho: FunTyFlagChirho,
        ft_mult_chirho: MultChirho,
        ft_arg_chirho: TypeChirho,
        ft_res_chirho: TypeChirho,
    },
    LitTyChirho(TyLitChirho),
}

/// `TyLit`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum TyLitChirho {
    NumTyLitChirho(&'static BigInt),
    /// Code points, surrogates included.
    StrTyLitChirho(&'static [u32]),
    CharTyLitChirho(u32),
}

/// `Scaled Type`: an argument and how often the function uses it.
#[derive(Clone, Copy)]
pub struct ScaledChirho {
    pub scaled_mult_chirho: MultChirho,
    pub scaled_thing_chirho: TypeChirho,
}

impl ScaledChirho {
    pub fn new_chirho(mult_chirho: MultChirho, thing_chirho: TypeChirho) -> Self {
        Self {
            scaled_mult_chirho: mult_chirho,
            scaled_thing_chirho: thing_chirho,
        }
    }

    /// `unrestricted`, `tymult`.
    pub fn unrestricted_chirho(thing_chirho: TypeChirho) -> Self {
        Self::new_chirho(builtin_chirho::many_ty_chirho(), thing_chirho)
    }

    /// `linear`.
    pub fn linear_chirho(thing_chirho: TypeChirho) -> Self {
        Self::new_chirho(builtin_chirho::one_ty_chirho(), thing_chirho)
    }

    /// `mapScaledType`.
    pub fn map_chirho(self, mut change_chirho: impl FnMut(TypeChirho) -> TypeChirho) -> Self {
        Self::new_chirho(
            change_chirho(self.scaled_mult_chirho),
            change_chirho(self.scaled_thing_chirho),
        )
    }
}

impl fmt::Debug for ScaledChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f_chirho,
            "{:?} @{:?}",
            self.scaled_thing_chirho, self.scaled_mult_chirho
        )
    }
}

/// What a node or anything inside it is, so that walks can pass by whole subtrees.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TypeFlagsChirho(u8);

impl TypeFlagsChirho {
    pub const NONE_CHIRHO: Self = Self(0);
    /// A type variable, bound or free. Without one the type is closed.
    pub const TY_VAR_CHIRHO: Self = Self(1);
    /// A meta variable, in a kind too, solved or not when the node was made.
    pub const META_CHIRHO: Self = Self(2);
    pub const FOR_ALL_CHIRHO: Self = Self(4);
    /// An application of a type synonym. What it stands for can have what the other flags
    /// tell of.
    pub const SYNONYM_CHIRHO: Self = Self(8);
    /// An application of a type family, not of a data family.
    pub const FAMILY_CHIRHO: Self = Self(16);

    #[must_use]
    pub const fn with_chirho(self, other_chirho: Self) -> Self {
        Self(self.0 | other_chirho.0)
    }

    pub fn has_any_chirho(self, wanted_chirho: Self) -> bool {
        self.0 & wanted_chirho.0 != 0
    }
}

impl TypeChirho {
    pub fn node_chirho(self) -> TypeNodeChirho {
        self.0.node_chirho
    }

    /// Whether they are one node, which makes them equal. Different nodes may be equal too.
    pub fn same_chirho(self, other_chirho: Self) -> bool {
        std::ptr::eq(self.0, other_chirho.0)
    }

    pub fn flags_chirho(self) -> TypeFlagsChirho {
        self.0.flags_chirho
    }

    pub fn has_any_chirho(self, wanted_chirho: TypeFlagsChirho) -> bool {
        self.0.flags_chirho.has_any_chirho(wanted_chirho)
    }

    /// The node's number, for tables of types.
    pub fn id_chirho(self) -> u32 {
        self.0.id_chirho
    }

    pub(super) fn kind_cell_chirho(self) -> &'static OnceCell<KindChirho> {
        &self.0.kind_chirho
    }
}

/// Mixes numbers that are already distinct; nothing here is chosen by an adversary.
#[derive(Clone, Copy)]
struct MixChirho(u64);

impl MixChirho {
    fn new_chirho(seed_chirho: u64) -> Self {
        Self(seed_chirho)
    }

    fn add_chirho(self, value_chirho: u64) -> Self {
        let mixed_chirho =
            (self.0.rotate_left(26) ^ value_chirho).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        Self(mixed_chirho ^ (mixed_chirho >> 29))
    }

    fn type_chirho(self, type_chirho: TypeChirho) -> Self {
        self.add_chirho(u64::from(type_chirho.id_chirho()))
    }
}

/// Keys that are hashes already.
#[derive(Default)]
struct SameHasherChirho(u64);

impl Hasher for SameHasherChirho {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes_chirho: &[u8]) {
        for byte_chirho in bytes_chirho {
            self.0 = MixChirho(self.0).add_chirho(u64::from(*byte_chirho)).0;
        }
    }

    fn write_u64(&mut self, value_chirho: u64) {
        self.0 = value_chirho;
    }
}

type HashedChirho<K, V> = HashMap<K, V, BuildHasherDefault<SameHasherChirho>>;

/// What tells a variable's data from another's: unique, spelling, kind, details.
type TyVarKeyChirho = (u32, SymbolChirho, u32, usize);

#[derive(Default)]
struct TypeTableChirho {
    nodes_chirho: HashedChirho<u64, TypeChirho>,
    count_chirho: u32,
    vars_chirho: HashMap<TyVarKeyChirho, TyVarChirho>,
}

thread_local! {
    static TABLE_CHIRHO: RefCell<TypeTableChirho> = RefCell::default();
}

/// How many types this thread has made.
pub fn interned_types_chirho() -> u32 {
    TABLE_CHIRHO.with_borrow(|table_chirho| table_chirho.count_chirho)
}

pub(super) fn intern_ty_var_chirho(
    name_chirho: NameChirho,
    kind_chirho: KindChirho,
    details_chirho: Option<&'static TcTyVarDetailsChirho>,
) -> TyVarChirho {
    let key_chirho = (
        name_chirho.unique_chirho(),
        name_chirho.occ_chirho().text_chirho,
        kind_chirho.id_chirho(),
        details_chirho.map_or(0, |details_chirho| {
            std::ptr::from_ref(details_chirho).addr()
        }),
    );
    TABLE_CHIRHO.with_borrow_mut(|table_chirho| {
        *table_chirho
            .vars_chirho
            .entry(key_chirho)
            .or_insert_with(|| {
                TyVarChirho(Box::leak(Box::new(TyVarDataChirho {
                    var_name_chirho: name_chirho,
                    ty_var_kind_chirho: kind_chirho,
                    tc_ty_var_details_chirho: details_chirho,
                })))
            })
    })
}

/// Finds the node with this hash that `is_it` knows, or makes one.
fn intern_chirho(
    hash_chirho: MixChirho,
    is_it_chirho: impl Fn(&TypeNodeChirho) -> bool,
    make_chirho: impl FnOnce() -> (TypeNodeChirho, TypeFlagsChirho),
) -> TypeChirho {
    TABLE_CHIRHO.with_borrow_mut(|table_chirho| {
        let head_chirho = table_chirho.nodes_chirho.get(&hash_chirho.0).copied();
        let mut candidate_chirho = head_chirho;
        while let Some(type_chirho) = candidate_chirho {
            if is_it_chirho(&type_chirho.0.node_chirho) {
                return type_chirho;
            }
            candidate_chirho = type_chirho.0.next_chirho.get();
        }
        let (node_chirho, flags_chirho) = make_chirho();
        let type_chirho = TypeChirho(Box::leak(Box::new(TypeDataChirho {
            node_chirho,
            flags_chirho,
            id_chirho: table_chirho.count_chirho,
            kind_chirho: OnceCell::new(),
            next_chirho: Cell::new(head_chirho),
        })));
        table_chirho.count_chirho = table_chirho
            .count_chirho
            .checked_add(1)
            .expect("fewer than 2^32 types");
        table_chirho.nodes_chirho.insert(hash_chirho.0, type_chirho);
        type_chirho
    })
}

/// `mkTyVarTy`.
pub fn mk_ty_var_ty_chirho(var_chirho: TyVarChirho) -> TypeChirho {
    let address_chirho = std::ptr::from_ref(var_chirho.0).addr();
    intern_chirho(
        MixChirho::new_chirho(1).add_chirho(address_chirho as u64),
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::TyVarTyChirho(other_chirho)
                if std::ptr::eq(other_chirho.0, var_chirho.0))
        },
        || {
            let mut flags_chirho = TypeFlagsChirho::TY_VAR_CHIRHO;
            if var_chirho.is_meta_ty_var_chirho()
                || var_chirho
                    .kind_chirho()
                    .has_any_chirho(TypeFlagsChirho::META_CHIRHO)
            {
                flags_chirho = flags_chirho.with_chirho(TypeFlagsChirho::META_CHIRHO);
            }
            (TypeNodeChirho::TyVarTyChirho(var_chirho), flags_chirho)
        },
    )
}

/// `mkTyVarTys`.
pub fn mk_ty_var_tys_chirho(vars_chirho: &[TyVarChirho]) -> Vec<TypeChirho> {
    vars_chirho
        .iter()
        .copied()
        .map(mk_ty_var_ty_chirho)
        .collect()
}

/// The constructor `AppTy` alone; [`mk_app_ty_chirho`](super::mk_app_ty_chirho) is `mkAppTy`.
pub(super) fn app_ty_chirho(
    function_chirho: TypeChirho,
    argument_chirho: TypeChirho,
) -> TypeChirho {
    intern_chirho(
        MixChirho::new_chirho(2)
            .type_chirho(function_chirho)
            .type_chirho(argument_chirho),
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::AppTyChirho(f_chirho, a_chirho)
                if f_chirho.same_chirho(function_chirho) && a_chirho.same_chirho(argument_chirho))
        },
        || {
            (
                TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho),
                function_chirho
                    .flags_chirho()
                    .with_chirho(argument_chirho.flags_chirho()),
            )
        },
    )
}

/// The constructor `TyConApp` alone; [`mk_ty_con_app_chirho`](super::mk_ty_con_app_chirho) is `mkTyConApp`.
pub(in crate::checker_chirho) fn ty_con_app_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> TypeChirho {
    let mut hash_chirho =
        MixChirho::new_chirho(3).add_chirho(u64::from(con_chirho.unique_chirho()));
    for argument_chirho in arguments_chirho {
        hash_chirho = hash_chirho.type_chirho(*argument_chirho);
    }
    intern_chirho(
        hash_chirho,
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::TyConAppChirho(c_chirho, a_chirho)
                if c_chirho.same_chirho(con_chirho) && same_types_chirho(a_chirho, arguments_chirho))
        },
        || {
            let mut flags_chirho = if con_chirho.is_type_synonym_ty_con_chirho() {
                TypeFlagsChirho::SYNONYM_CHIRHO
            } else if con_chirho.is_type_family_ty_con_chirho() {
                TypeFlagsChirho::FAMILY_CHIRHO
            } else if con_chirho.is_mono_tc_ty_con_chirho() {
                // Its kind may have variables to solve.
                TypeFlagsChirho::META_CHIRHO
            } else {
                TypeFlagsChirho::NONE_CHIRHO
            };
            for argument_chirho in arguments_chirho {
                flags_chirho = flags_chirho.with_chirho(argument_chirho.flags_chirho());
            }
            (
                TypeNodeChirho::TyConAppChirho(con_chirho, leak_types_chirho(arguments_chirho)),
                flags_chirho,
            )
        },
    )
}

pub(super) fn leak_types_chirho(types_chirho: &[TypeChirho]) -> &'static [TypeChirho] {
    if types_chirho.is_empty() {
        return &[];
    }
    Box::leak(types_chirho.into())
}

/// Whether two lists are the same nodes.
pub fn same_types_chirho(left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) -> bool {
    left_chirho.len() == right_chirho.len()
        && left_chirho
            .iter()
            .zip(right_chirho)
            .all(|(l_chirho, r_chirho)| l_chirho.same_chirho(*r_chirho))
}

/// The key of the constructor a type is an application of, without looking through it.
pub(super) fn head_key_chirho(type_chirho: TypeChirho) -> Option<TyConKeyChirho> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, _) => con_chirho.key_chirho(),
        _ => None,
    }
}

/// `mkForAllTy`.
pub fn mk_for_all_ty_chirho(
    binder_chirho: ForAllTyBinderChirho,
    body_chirho: TypeChirho,
) -> TypeChirho {
    let VarBndrChirho {
        var_chirho,
        flag_chirho,
    } = binder_chirho;
    let address_chirho = std::ptr::from_ref(var_chirho.0).addr();
    let flag_number_chirho = match flag_chirho {
        ForAllTyFlagChirho::RequiredChirho => 0,
        ForAllTyFlagChirho::InvisibleChirho(specificity_chirho) => {
            1 + u64::from(specificity_chirho as u8)
        }
    };
    intern_chirho(
        MixChirho::new_chirho(4 + flag_number_chirho)
            .add_chirho(address_chirho as u64)
            .type_chirho(body_chirho),
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::ForAllTyChirho(b_chirho, t_chirho)
                if std::ptr::eq(b_chirho.var_chirho.0, var_chirho.0)
                    && b_chirho.flag_chirho == flag_chirho
                    && t_chirho.same_chirho(body_chirho))
        },
        || {
            (
                TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho),
                TypeFlagsChirho::FOR_ALL_CHIRHO
                    .with_chirho(var_chirho.kind_chirho().flags_chirho())
                    .with_chirho(body_chirho.flags_chirho()),
            )
        },
    )
}

/// `mkForAllTys`.
pub fn mk_for_all_tys_chirho(
    binders_chirho: &[ForAllTyBinderChirho],
    body_chirho: TypeChirho,
) -> TypeChirho {
    binders_chirho
        .iter()
        .rfold(body_chirho, |body_chirho, binder_chirho| {
            mk_for_all_ty_chirho(*binder_chirho, body_chirho)
        })
}

/// `mkInvisForAllTys`.
pub fn mk_invis_for_all_tys_chirho(
    binders_chirho: &[InvisTvBinderChirho],
    body_chirho: TypeChirho,
) -> TypeChirho {
    binders_chirho
        .iter()
        .rfold(body_chirho, |body_chirho, binder_chirho| {
            mk_for_all_ty_chirho(binder_chirho.to_for_all_chirho(), body_chirho)
        })
}

/// `mkFunTy`.
pub fn mk_fun_ty_chirho(
    flag_chirho: FunTyFlagChirho,
    mult_chirho: MultChirho,
    argument_chirho: TypeChirho,
    result_chirho: TypeChirho,
) -> TypeChirho {
    intern_chirho(
        MixChirho::new_chirho(8 + u64::from(flag_chirho as u8))
            .type_chirho(mult_chirho)
            .type_chirho(argument_chirho)
            .type_chirho(result_chirho),
        |node_chirho| {
            matches!(*node_chirho, TypeNodeChirho::FunTyChirho {
                ft_af_chirho, ft_mult_chirho, ft_arg_chirho, ft_res_chirho,
            } if ft_af_chirho == flag_chirho
                && ft_mult_chirho.same_chirho(mult_chirho)
                && ft_arg_chirho.same_chirho(argument_chirho)
                && ft_res_chirho.same_chirho(result_chirho))
        },
        || {
            (
                TypeNodeChirho::FunTyChirho {
                    ft_af_chirho: flag_chirho,
                    ft_mult_chirho: mult_chirho,
                    ft_arg_chirho: argument_chirho,
                    ft_res_chirho: result_chirho,
                },
                mult_chirho
                    .flags_chirho()
                    .with_chirho(argument_chirho.flags_chirho())
                    .with_chirho(result_chirho.flags_chirho()),
            )
        },
    )
}

/// `LitTy`.
pub fn mk_lit_ty_chirho(literal_chirho: TyLitChirho) -> TypeChirho {
    match literal_chirho {
        TyLitChirho::NumTyLitChirho(number_chirho) => mk_num_lit_ty_chirho(number_chirho),
        TyLitChirho::StrTyLitChirho(text_chirho) => mk_str_lit_ty_chirho(text_chirho),
        TyLitChirho::CharTyLitChirho(code_chirho) => mk_char_lit_ty_chirho(code_chirho),
    }
}

/// `mkNumLitTy`.
pub fn mk_num_lit_ty_chirho(number_chirho: &BigInt) -> TypeChirho {
    let hash_chirho = number_chirho
        .iter_u64_digits()
        .fold(MixChirho::new_chirho(12), MixChirho::add_chirho);
    intern_chirho(
        hash_chirho,
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::LitTyChirho(TyLitChirho::NumTyLitChirho(other_chirho))
                if *other_chirho == number_chirho)
        },
        || {
            let kept_chirho = Box::leak(Box::new(number_chirho.clone()));
            (
                TypeNodeChirho::LitTyChirho(TyLitChirho::NumTyLitChirho(kept_chirho)),
                TypeFlagsChirho::NONE_CHIRHO,
            )
        },
    )
}

/// `mkStrLitTy`.
pub fn mk_str_lit_ty_chirho(text_chirho: &[u32]) -> TypeChirho {
    let hash_chirho = text_chirho
        .iter()
        .fold(MixChirho::new_chirho(13), |hash_chirho, code_chirho| {
            hash_chirho.add_chirho(u64::from(*code_chirho))
        });
    intern_chirho(
        hash_chirho,
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::LitTyChirho(TyLitChirho::StrTyLitChirho(other_chirho))
                if *other_chirho == text_chirho)
        },
        || {
            let kept_chirho = Box::leak(text_chirho.into());
            (
                TypeNodeChirho::LitTyChirho(TyLitChirho::StrTyLitChirho(kept_chirho)),
                TypeFlagsChirho::NONE_CHIRHO,
            )
        },
    )
}

/// `mkCharLitTy`, from a code point.
pub fn mk_char_lit_ty_chirho(code_chirho: u32) -> TypeChirho {
    let literal_chirho = TyLitChirho::CharTyLitChirho(code_chirho);
    intern_chirho(
        MixChirho::new_chirho(14).add_chirho(u64::from(code_chirho)),
        |node_chirho| {
            matches!(node_chirho, TypeNodeChirho::LitTyChirho(other_chirho)
                if *other_chirho == literal_chirho)
        },
        || {
            (
                TypeNodeChirho::LitTyChirho(literal_chirho),
                TypeFlagsChirho::NONE_CHIRHO,
            )
        },
    )
}

impl fmt::Debug for TyLitChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        let character_chirho =
            |code_chirho: &u32| char::from_u32(*code_chirho).unwrap_or(char::REPLACEMENT_CHARACTER);
        match self {
            Self::NumTyLitChirho(number_chirho) => write!(f_chirho, "{number_chirho}"),
            Self::StrTyLitChirho(text_chirho) => {
                let text_chirho: String = text_chirho.iter().map(character_chirho).collect();
                write!(f_chirho, "{text_chirho:?}")
            }
            Self::CharTyLitChirho(code_chirho) => {
                write!(f_chirho, "{:?}", character_chirho(code_chirho))
            }
        }
    }
}

/// Every node as it is, for whoever debugs the checker. Not how a message shows a type.
impl fmt::Debug for TypeChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => var_chirho.fmt(f_chirho),
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                write!(f_chirho, "({function_chirho:?} {argument_chirho:?})")
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, []) => con_chirho.fmt(f_chirho),
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                write!(f_chirho, "({con_chirho:?}")?;
                for argument_chirho in arguments_chirho {
                    write!(f_chirho, " {argument_chirho:?}")?;
                }
                f_chirho.write_str(")")
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let (open_chirho, close_chirho, dot_chirho) = match binder_chirho.flag_chirho {
                    ForAllTyFlagChirho::RequiredChirho => ("(", ")", " ->"),
                    ForAllTyFlagChirho::SPECIFIED_CHIRHO => ("(", ")", "."),
                    ForAllTyFlagChirho::InvisibleChirho(_) => ("{", "}", "."),
                };
                write!(
                    f_chirho,
                    "(forall {open_chirho}{:?} :: {:?}{close_chirho}{dot_chirho} {body_chirho:?})",
                    binder_chirho.var_chirho,
                    binder_chirho.kind_chirho()
                )
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => {
                let arrow_chirho = match ft_af_chirho {
                    FunTyFlagChirho::FtfTTChirho => {
                        if head_key_chirho(ft_mult_chirho) == Some(TyConKeyChirho::ManyKeyChirho) {
                            "->"
                        } else {
                            return write!(
                                f_chirho,
                                "({ft_arg_chirho:?} %{ft_mult_chirho:?} -> {ft_res_chirho:?})"
                            );
                        }
                    }
                    FunTyFlagChirho::FtfTCChirho => "-=>",
                    FunTyFlagChirho::FtfCTChirho => "=>",
                    FunTyFlagChirho::FtfCCChirho => "==>",
                };
                write!(
                    f_chirho,
                    "({ft_arg_chirho:?} {arrow_chirho} {ft_res_chirho:?})"
                )
            }
            TypeNodeChirho::LitTyChirho(literal_chirho) => literal_chirho.fmt(f_chirho),
        }
    }
}
