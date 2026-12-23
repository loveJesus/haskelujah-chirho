// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The type families the compiler computes itself, on numbers, texts and characters in
//! types: `compiler/GHC/Builtin/Types/Literals.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cmp::Ordering;

use haskelujah_syntax_chirho::hs_chirho::{BoxityChirho, WiredThingChirho};
use num_bigint::BigInt;

use super::global_chirho::lookup_ty_con_chirho;
use crate::checker_chirho::things_chirho::builtin_chirho::{ty_con_chirho, ty_con_ty_chirho};
use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho};
use crate::checker_chirho::types_chirho::{
    TypeChirho, eq_type_chirho, is_char_lit_ty_chirho, is_num_lit_ty_chirho, is_str_lit_ty_chirho,
    mk_char_lit_ty_chirho, mk_num_lit_ty_chirho, mk_str_lit_ty_chirho, mk_ty_con_app_chirho,
    split_ty_con_app_maybe_chirho,
};

/// An equation that follows from another: `TypeEqn`.
pub type TypeEqnChirho = (TypeChirho, TypeChirho);

/// The longest power that is computed, in bits: a program could otherwise ask for more
/// memory than there is with a dozen characters. A longer one stays as it is.
const POWER_BITS_LIMIT_CHIRHO: u64 = 1 << 27;

/// Which family it is. GHC has a record of rewriting functions for each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LiteralFamilyChirho {
    AddChirho,
    SubChirho,
    MulChirho,
    ExpChirho,
    DivChirho,
    ModChirho,
    Log2Chirho,
    /// `CmpNat`, `CmpSymbol` and `CmpChar`.
    CmpChirho,
    AppendSymbolChirho,
    ConsSymbolChirho,
    UnconsSymbolChirho,
    CharToNatChirho,
    NatToCharChirho,
}

/// `isBuiltInSynFamTyCon_maybe`.
fn family_chirho(con_chirho: TyConChirho) -> Option<LiteralFamilyChirho> {
    if !con_chirho.is_built_in_syn_fam_ty_con_chirho() {
        return None;
    }
    Some(match con_chirho.name_chirho().text_chirho() {
        "+" => LiteralFamilyChirho::AddChirho,
        "-" => LiteralFamilyChirho::SubChirho,
        "*" => LiteralFamilyChirho::MulChirho,
        "^" => LiteralFamilyChirho::ExpChirho,
        "Div" => LiteralFamilyChirho::DivChirho,
        "Mod" => LiteralFamilyChirho::ModChirho,
        "Log2" => LiteralFamilyChirho::Log2Chirho,
        "CmpNat" | "CmpSymbol" | "CmpChar" => LiteralFamilyChirho::CmpChirho,
        "AppendSymbol" => LiteralFamilyChirho::AppendSymbolChirho,
        "ConsSymbol" => LiteralFamilyChirho::ConsSymbolChirho,
        "UnconsSymbol" => LiteralFamilyChirho::UnconsSymbolChirho,
        "CharToNat" => LiteralFamilyChirho::CharToNatChirho,
        "NatToChar" => LiteralFamilyChirho::NatToCharChirho,
        other_chirho => panic!("the compiler does not know the built-in family {other_chirho}"),
    })
}

/// `tryMatchFam`: what the family gives at these arguments, if they say enough.
///
/// # Panics
///
/// For a family the library declares as built in that is not one of those here, which a
/// test rules out.
pub fn try_match_fam_chirho(
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    let family_chirho = family_chirho(con_chirho)?;
    match args_chirho {
        [arg_chirho] => rewrite_unary_chirho(family_chirho, *arg_chirho),
        [left_chirho, right_chirho] => {
            rewrite_binary_chirho(family_chirho, *left_chirho, *right_chirho)
        }
        _ => None,
    }
}

fn rewrite_unary_chirho(
    family_chirho: LiteralFamilyChirho,
    arg_chirho: TypeChirho,
) -> Option<TypeChirho> {
    match family_chirho {
        LiteralFamilyChirho::Log2Chirho => {
            let number_chirho = is_num_lit_ty_chirho(arg_chirho)?;
            number_chirho
                .bits()
                .checked_sub(1)
                .map(|log_chirho| mk_num_lit_ty_chirho(&log_chirho.into()))
        }
        LiteralFamilyChirho::UnconsSymbolChirho => {
            Some(compute_uncons_chirho(is_str_lit_ty_chirho(arg_chirho)?))
        }
        LiteralFamilyChirho::CharToNatChirho => Some(mk_num_lit_ty_chirho(
            &is_char_lit_ty_chirho(arg_chirho)?.into(),
        )),
        LiteralFamilyChirho::NatToCharChirho => {
            integer_to_char_chirho(is_num_lit_ty_chirho(arg_chirho)?).map(mk_char_lit_ty_chirho)
        }
        _ => None,
    }
}

fn rewrite_binary_chirho(
    family_chirho: LiteralFamilyChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
) -> Option<TypeChirho> {
    let l_num_chirho = is_num_lit_ty_chirho(left_chirho);
    let r_num_chirho = is_num_lit_ty_chirho(right_chirho);
    let is_chirho = |number_chirho: Option<&BigInt>, wanted_chirho: u32| {
        number_chirho.is_some_and(|number_chirho| *number_chirho == wanted_chirho.into())
    };
    let (l_zero_chirho, l_one_chirho) = (is_chirho(l_num_chirho, 0), is_chirho(l_num_chirho, 1));
    let (r_zero_chirho, r_one_chirho) = (is_chirho(r_num_chirho, 0), is_chirho(r_num_chirho, 1));
    let small_chirho = |number_chirho: u32| mk_num_lit_ty_chirho(&number_chirho.into());
    let both_chirho = || Some((l_num_chirho?, r_num_chirho?));
    match family_chirho {
        LiteralFamilyChirho::AddChirho if l_zero_chirho => Some(right_chirho),
        LiteralFamilyChirho::AddChirho | LiteralFamilyChirho::SubChirho if r_zero_chirho => {
            Some(left_chirho)
        }
        LiteralFamilyChirho::AddChirho => {
            let (l_chirho, r_chirho) = both_chirho()?;
            Some(mk_num_lit_ty_chirho(&(l_chirho + r_chirho)))
        }
        LiteralFamilyChirho::SubChirho => {
            let (l_chirho, r_chirho) = both_chirho()?;
            (l_chirho >= r_chirho).then(|| mk_num_lit_ty_chirho(&(l_chirho - r_chirho)))
        }
        LiteralFamilyChirho::MulChirho if l_zero_chirho || r_zero_chirho => Some(small_chirho(0)),
        LiteralFamilyChirho::MulChirho if l_one_chirho => Some(right_chirho),
        LiteralFamilyChirho::MulChirho
        | LiteralFamilyChirho::ExpChirho
        | LiteralFamilyChirho::DivChirho
            if r_one_chirho =>
        {
            Some(left_chirho)
        }
        LiteralFamilyChirho::MulChirho => {
            let (l_chirho, r_chirho) = both_chirho()?;
            Some(mk_num_lit_ty_chirho(&(l_chirho * r_chirho)))
        }
        LiteralFamilyChirho::ExpChirho if r_zero_chirho || l_one_chirho => Some(small_chirho(1)),
        LiteralFamilyChirho::ExpChirho => {
            let (l_chirho, r_chirho) = both_chirho()?;
            power_chirho(l_chirho, r_chirho).map(|power_chirho| mk_num_lit_ty_chirho(&power_chirho))
        }
        LiteralFamilyChirho::ModChirho if r_one_chirho => Some(small_chirho(0)),
        LiteralFamilyChirho::DivChirho | LiteralFamilyChirho::ModChirho => {
            let (l_chirho, r_chirho) = both_chirho()?;
            if r_zero_chirho {
                return None;
            }
            Some(mk_num_lit_ty_chirho(
                &if family_chirho == LiteralFamilyChirho::DivChirho {
                    l_chirho / r_chirho
                } else {
                    l_chirho % r_chirho
                },
            ))
        }
        LiteralFamilyChirho::CmpChirho if eq_type_chirho(left_chirho, right_chirho) => {
            Some(ordering_chirho(Ordering::Equal))
        }
        LiteralFamilyChirho::CmpChirho => {
            let order_chirho = match both_chirho() {
                Some((l_chirho, r_chirho)) => Some(l_chirho.cmp(r_chirho)),
                None => compare_with_chirho(left_chirho, right_chirho, is_str_lit_ty_chirho)
                    .or_else(|| {
                        compare_with_chirho(left_chirho, right_chirho, is_char_lit_ty_chirho)
                    }),
            };
            order_chirho.map(ordering_chirho)
        }
        LiteralFamilyChirho::AppendSymbolChirho => {
            match (
                is_str_lit_ty_chirho(left_chirho),
                is_str_lit_ty_chirho(right_chirho),
            ) {
                (Some([]), _) => Some(right_chirho),
                (_, Some([])) => Some(left_chirho),
                (Some(l_chirho), Some(r_chirho)) => {
                    Some(mk_str_lit_ty_chirho(&[l_chirho, r_chirho].concat()))
                }
                _ => None,
            }
        }
        LiteralFamilyChirho::ConsSymbolChirho => Some(cons_symbol_chirho(
            is_char_lit_ty_chirho(left_chirho)?,
            is_str_lit_ty_chirho(right_chirho)?,
        )),
        _ => None,
    }
}

fn compare_with_chirho<T: Ord>(
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
    literal_chirho: fn(TypeChirho) -> Option<T>,
) -> Option<Ordering> {
    Some(literal_chirho(left_chirho)?.cmp(&literal_chirho(right_chirho)?))
}

/// `tryInteractTopFam`: what follows from the family at these arguments being `rhs_chirho`.
///
/// # Panics
///
/// As [`try_match_fam_chirho`].
pub fn try_interact_top_fam_chirho(
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
    rhs_chirho: TypeChirho,
) -> Vec<TypeEqnChirho> {
    let mut found_chirho: Vec<_> = family_chirho(con_chirho)
        .map(|family_chirho| match args_chirho {
            [arg_chirho] => deduce_unary_chirho(family_chirho, *arg_chirho, rhs_chirho)
                .into_iter()
                .collect(),
            [left_chirho, right_chirho] => {
                deduce_binary_chirho(family_chirho, *left_chirho, *right_chirho, rhs_chirho)
            }
            _ => Vec::new(),
        })
        .unwrap_or_default();
    // The right side may be the family itself.
    if let Some((other_chirho, other_args_chirho)) = split_ty_con_app_maybe_chirho(rhs_chirho)
        && other_chirho == con_chirho
    {
        found_chirho.extend(try_interact_inert_fam_chirho(
            con_chirho,
            args_chirho,
            other_args_chirho,
        ));
    }
    found_chirho
}

fn deduce_unary_chirho(
    family_chirho: LiteralFamilyChirho,
    arg_chirho: TypeChirho,
    rhs_chirho: TypeChirho,
) -> Option<TypeEqnChirho> {
    let is_chirho = match family_chirho {
        LiteralFamilyChirho::UnconsSymbolChirho => match is_promoted_maybe_ty_chirho(rhs_chirho)? {
            None => mk_str_lit_ty_chirho(&[]),
            Some(pair_chirho) => {
                let (head_chirho, rest_chirho) = is_promoted_pair_type_chirho(pair_chirho)?;
                cons_symbol_chirho(
                    is_char_lit_ty_chirho(head_chirho)?,
                    is_str_lit_ty_chirho(rest_chirho)?,
                )
            }
        },
        LiteralFamilyChirho::CharToNatChirho => {
            mk_char_lit_ty_chirho(integer_to_char_chirho(is_num_lit_ty_chirho(rhs_chirho)?)?)
        }
        LiteralFamilyChirho::NatToCharChirho => {
            mk_num_lit_ty_chirho(&is_char_lit_ty_chirho(rhs_chirho)?.into())
        }
        _ => return None,
    };
    Some((arg_chirho, is_chirho))
}

fn deduce_binary_chirho(
    family_chirho: LiteralFamilyChirho,
    left_chirho: TypeChirho,
    right_chirho: TypeChirho,
    rhs_chirho: TypeChirho,
) -> Vec<TypeEqnChirho> {
    let number_chirho = |number_chirho: &BigInt| mk_num_lit_ty_chirho(number_chirho);
    let l_num_chirho = is_num_lit_ty_chirho(left_chirho);
    let r_num_chirho = is_num_lit_ty_chirho(right_chirho);
    let mut found_chirho = Vec::new();
    match family_chirho {
        LiteralFamilyChirho::AddChirho => {
            let Some(sum_chirho) = is_num_lit_ty_chirho(rhs_chirho) else {
                return found_chirho;
            };
            if *sum_chirho == BigInt::ZERO {
                found_chirho.push((left_chirho, rhs_chirho));
                found_chirho.push((right_chirho, rhs_chirho));
            }
            for (known_chirho, other_chirho) in
                [(l_num_chirho, right_chirho), (r_num_chirho, left_chirho)]
            {
                if let Some(known_chirho) = known_chirho
                    && sum_chirho >= known_chirho
                {
                    found_chirho.push((other_chirho, number_chirho(&(sum_chirho - known_chirho))));
                }
            }
        }
        LiteralFamilyChirho::SubChirho => {
            if is_num_lit_ty_chirho(rhs_chirho).is_some() {
                let add_chirho = ty_con_chirho(TyConKeyChirho::NatAddKeyChirho);
                found_chirho.push((
                    mk_ty_con_app_chirho(add_chirho, &[rhs_chirho, right_chirho]),
                    left_chirho,
                ));
            }
        }
        LiteralFamilyChirho::MulChirho => {
            let Some(product_chirho) = is_num_lit_ty_chirho(rhs_chirho) else {
                return found_chirho;
            };
            if *product_chirho == 1.into() {
                found_chirho.push((left_chirho, rhs_chirho));
                found_chirho.push((right_chirho, rhs_chirho));
            }
            for (known_chirho, other_chirho) in
                [(l_num_chirho, right_chirho), (r_num_chirho, left_chirho)]
            {
                if let Some(known_chirho) = known_chirho
                    && *known_chirho != BigInt::ZERO
                    && product_chirho % known_chirho == BigInt::ZERO
                {
                    found_chirho.push((
                        other_chirho,
                        number_chirho(&(product_chirho / known_chirho)),
                    ));
                }
            }
        }
        LiteralFamilyChirho::ExpChirho => {
            let Some(power_chirho) = is_num_lit_ty_chirho(rhs_chirho) else {
                return found_chirho;
            };
            if *power_chirho == BigInt::ZERO {
                found_chirho.push((left_chirho, rhs_chirho));
            }
            if let Some(log_chirho) =
                l_num_chirho.and_then(|base_chirho| log_exact_chirho(power_chirho, base_chirho))
            {
                found_chirho.push((right_chirho, number_chirho(&log_chirho.into())));
            }
            if let Some(root_chirho) = r_num_chirho
                .and_then(|degree_chirho| root_exact_chirho(power_chirho, degree_chirho))
            {
                found_chirho.push((left_chirho, number_chirho(&root_chirho)));
            }
        }
        LiteralFamilyChirho::CmpChirho => {
            if let Some((con_chirho, [])) = split_ty_con_app_maybe_chirho(rhs_chirho)
                .as_ref()
                .map(|(con_chirho, args_chirho)| (con_chirho, &args_chirho[..]))
                && con_chirho.has_key_chirho(TyConKeyChirho::OrdEqKeyChirho)
            {
                found_chirho.push((left_chirho, right_chirho));
            }
        }
        LiteralFamilyChirho::AppendSymbolChirho => {
            let Some(whole_chirho) = is_str_lit_ty_chirho(rhs_chirho) else {
                return found_chirho;
            };
            if whole_chirho.is_empty() {
                found_chirho.push((left_chirho, rhs_chirho));
                found_chirho.push((right_chirho, rhs_chirho));
            }
            if let Some(rest_chirho) = is_str_lit_ty_chirho(left_chirho)
                .and_then(|start_chirho| whole_chirho.strip_prefix(start_chirho))
            {
                found_chirho.push((right_chirho, mk_str_lit_ty_chirho(rest_chirho)));
            }
            if let Some(rest_chirho) = is_str_lit_ty_chirho(right_chirho)
                .and_then(|end_chirho| whole_chirho.strip_suffix(end_chirho))
            {
                found_chirho.push((left_chirho, mk_str_lit_ty_chirho(rest_chirho)));
            }
        }
        LiteralFamilyChirho::ConsSymbolChirho => {
            if let Some([head_chirho, rest_chirho @ ..]) = is_str_lit_ty_chirho(rhs_chirho) {
                found_chirho.push((left_chirho, mk_char_lit_ty_chirho(*head_chirho)));
                found_chirho.push((right_chirho, mk_str_lit_ty_chirho(rest_chirho)));
            }
        }
        _ => {}
    }
    found_chirho
}

/// `tryInteractInertFam`: what follows from the family being the same at both lists of
/// arguments.
///
/// # Panics
///
/// As [`try_match_fam_chirho`].
pub fn try_interact_inert_fam_chirho(
    con_chirho: TyConChirho,
    left_chirho: &[TypeChirho],
    right_chirho: &[TypeChirho],
) -> Vec<TypeEqnChirho> {
    let Some(family_chirho) = family_chirho(con_chirho) else {
        return Vec::new();
    };
    let (&[l_x_chirho, l_y_chirho], &[r_x_chirho, r_y_chirho]) = (left_chirho, right_chirho) else {
        return match (family_chirho, left_chirho, right_chirho) {
            (LiteralFamilyChirho::UnconsSymbolChirho, [l_chirho], [r_chirho]) => {
                vec![(*l_chirho, *r_chirho)]
            }
            _ => Vec::new(),
        };
    };
    let x_chirho = (l_x_chirho, l_y_chirho);
    let y_chirho = (l_y_chirho, l_x_chirho);
    let other_x_chirho = (r_x_chirho, r_y_chirho);
    let other_y_chirho = (r_y_chirho, r_x_chirho);
    let above_chirho = |limit_chirho: u32| {
        move |type_chirho: TypeChirho| {
            is_num_lit_ty_chirho(type_chirho)
                .is_some_and(|number_chirho| *number_chirho > limit_chirho.into())
        }
    };
    let any_chirho = |_: TypeChirho| true;
    let nonzero_chirho = above_chirho(0);
    let more_than_one_chirho = above_chirho(1);
    // `mkBinBIF`: if the first of each pair is the same, so is the second.
    type RuleChirho<'a> = (TypeEqnChirho, TypeEqnChirho, &'a dyn Fn(TypeChirho) -> bool);
    let rules_chirho: &[RuleChirho<'_>] = match family_chirho {
        LiteralFamilyChirho::AddChirho => &[
            (x_chirho, other_x_chirho, &any_chirho),
            (x_chirho, other_y_chirho, &any_chirho),
            (y_chirho, other_x_chirho, &any_chirho),
            (y_chirho, other_y_chirho, &any_chirho),
        ],
        LiteralFamilyChirho::SubChirho
        | LiteralFamilyChirho::AppendSymbolChirho
        | LiteralFamilyChirho::ConsSymbolChirho => &[
            (x_chirho, other_x_chirho, &any_chirho),
            (y_chirho, other_y_chirho, &any_chirho),
        ],
        LiteralFamilyChirho::MulChirho => &[
            (x_chirho, other_x_chirho, &nonzero_chirho),
            (y_chirho, other_y_chirho, &nonzero_chirho),
        ],
        LiteralFamilyChirho::ExpChirho => &[
            (x_chirho, other_x_chirho, &more_than_one_chirho),
            (y_chirho, other_y_chirho, &nonzero_chirho),
        ],
        _ => &[],
    };
    rules_chirho
        .iter()
        .filter(|((l_chirho, _), (r_chirho, _), guard_chirho)| {
            eq_type_chirho(*l_chirho, *r_chirho) && guard_chirho(*l_chirho)
        })
        .map(|((_, l_chirho), (_, r_chirho), _)| (*l_chirho, *r_chirho))
        .collect()
}

fn cons_symbol_chirho(head_chirho: u32, rest_chirho: &[u32]) -> TypeChirho {
    let mut codes_chirho = vec![head_chirho];
    codes_chirho.extend(rest_chirho);
    mk_str_lit_ty_chirho(&codes_chirho)
}

/// `computeUncons`.
fn compute_uncons_chirho(text_chirho: &[u32]) -> TypeChirho {
    let char_chirho = ty_con_ty_chirho(TyConKeyChirho::CharKeyChirho);
    let symbol_chirho = ty_con_ty_chirho(TyConKeyChirho::SymbolKeyChirho);
    let pair_con_chirho = WiredThingChirho::TupleTyConChirho(BoxityChirho::BoxedChirho, 2);
    let pair_kind_chirho = mk_ty_con_app_chirho(
        lookup_ty_con_chirho(pair_con_chirho.name_chirho()).expect("the library has pairs"),
        &[char_chirho, symbol_chirho],
    );
    match text_chirho {
        [] => mk_ty_con_app_chirho(
            ty_con_chirho(TyConKeyChirho::NothingKeyChirho),
            &[pair_kind_chirho],
        ),
        [head_chirho, rest_chirho @ ..] => {
            let pair_chirho = mk_ty_con_app_chirho(
                promoted_pair_chirho(),
                &[
                    char_chirho,
                    symbol_chirho,
                    mk_char_lit_ty_chirho(*head_chirho),
                    mk_str_lit_ty_chirho(rest_chirho),
                ],
            );
            mk_ty_con_app_chirho(
                ty_con_chirho(TyConKeyChirho::JustKeyChirho),
                &[pair_kind_chirho, pair_chirho],
            )
        }
    }
}

fn promoted_pair_chirho() -> TyConChirho {
    let con_chirho = WiredThingChirho::TupleDataConChirho(BoxityChirho::BoxedChirho, 2);
    lookup_ty_con_chirho(con_chirho.name_chirho()).expect("the library has pairs")
}

/// `isPromotedMaybeTy`.
fn is_promoted_maybe_ty_chirho(type_chirho: TypeChirho) -> Option<Option<TypeChirho>> {
    let (con_chirho, args_chirho) = split_ty_con_app_maybe_chirho(type_chirho)?;
    match (con_chirho.key_chirho(), args_chirho) {
        (Some(TyConKeyChirho::NothingKeyChirho), [_]) => Some(None),
        (Some(TyConKeyChirho::JustKeyChirho), [_, just_chirho]) => Some(Some(*just_chirho)),
        _ => None,
    }
}

/// `isPromotedPairType`.
fn is_promoted_pair_type_chirho(type_chirho: TypeChirho) -> Option<(TypeChirho, TypeChirho)> {
    let (con_chirho, args_chirho) = split_ty_con_app_maybe_chirho(type_chirho)?;
    match args_chirho[..] {
        [_, _, first_chirho, second_chirho] if con_chirho == promoted_pair_chirho() => {
            Some((first_chirho, second_chirho))
        }
        _ => None,
    }
}

fn ordering_chirho(order_chirho: Ordering) -> TypeChirho {
    ty_con_ty_chirho(match order_chirho {
        Ordering::Less => TyConKeyChirho::OrdLtKeyChirho,
        Ordering::Equal => TyConKeyChirho::OrdEqKeyChirho,
        Ordering::Greater => TyConKeyChirho::OrdGtKeyChirho,
    })
}

/// `integerToChar`: Haskell's characters are all code points, surrogates too.
fn integer_to_char_chirho(number_chirho: &BigInt) -> Option<u32> {
    u32::try_from(number_chirho)
        .ok()
        .filter(|code_chirho| *code_chirho <= u32::from(char::MAX))
}

fn power_chirho(base_chirho: &BigInt, exponent_chirho: &BigInt) -> Option<BigInt> {
    if *base_chirho == BigInt::ZERO {
        return Some(BigInt::ZERO);
    }
    let exponent_chirho = u32::try_from(exponent_chirho).ok()?;
    let bits_chirho = base_chirho.bits().checked_mul(exponent_chirho.into())?;
    (bits_chirho <= POWER_BITS_LIMIT_CHIRHO).then(|| base_chirho.pow(exponent_chirho))
}

/// `logExact`: the exponent, if the number is a power of the base.
fn log_exact_chirho(power_chirho: &BigInt, base_chirho: &BigInt) -> Option<u64> {
    let one_chirho = BigInt::from(1);
    if *base_chirho == one_chirho || *power_chirho == BigInt::ZERO {
        return None;
    }
    if *power_chirho == one_chirho {
        return Some(0);
    }
    if *base_chirho == BigInt::ZERO {
        return None;
    }
    if *base_chirho == BigInt::from(2) {
        let zeros_chirho = power_chirho.trailing_zeros()?;
        return (zeros_chirho + 1 == power_chirho.bits()).then_some(zeros_chirho);
    }
    let mut rest_chirho = power_chirho.clone();
    let mut log_chirho = 0;
    while rest_chirho != one_chirho {
        if &rest_chirho % base_chirho != BigInt::ZERO {
            return None;
        }
        rest_chirho /= base_chirho;
        log_chirho += 1;
    }
    Some(log_chirho)
}

/// `rootExact`: the number whose power of that degree this is.
fn root_exact_chirho(power_chirho: &BigInt, degree_chirho: &BigInt) -> Option<BigInt> {
    if *degree_chirho == BigInt::ZERO {
        return None;
    }
    // Nothing but 0 and 1 is a power of a degree above the number's length in bits.
    if *power_chirho <= BigInt::from(1) {
        return Some(power_chirho.clone());
    }
    let degree_chirho = u32::try_from(degree_chirho).ok()?;
    if u64::from(degree_chirho) > power_chirho.bits() {
        return None;
    }
    let root_chirho = power_chirho.nth_root(degree_chirho);
    (root_chirho.pow(degree_chirho) == *power_chirho).then_some(root_chirho)
}
