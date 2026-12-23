// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Families reduce as the documentation of the modules that have them says.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, OccNameChirho, RoleChirho, external_name_chirho,
};

use crate::checker_chirho::environment_chirho::*;
use crate::checker_chirho::things_chirho::builtin_chirho::{
    lifted_type_kind_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::things_chirho::*;
use crate::checker_chirho::types_chirho::*;

pub fn library_ty_con_chirho(module_chirho: &str, text_chirho: &str) -> TyConChirho {
    let name_chirho = external_name_chirho(
        ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, module_chirho),
        OccNameChirho::tc_chirho(text_chirho),
    );
    lookup_ty_con_chirho(name_chirho).unwrap_or_else(|| panic!("{name_chirho:?} is not declared"))
}

pub fn ty_var_chirho(text_chirho: &str, kind_chirho: KindChirho) -> TypeChirho {
    mk_ty_var_ty_chirho(TyVarChirho::new_chirho(
        haskelujah_syntax_chirho::hs_chirho::NameChirho::internal_chirho(
            OccNameChirho::tv_chirho(text_chirho),
            haskelujah_span_chirho::SpanChirho::DUMMY_CHIRHO,
        ),
        kind_chirho,
    ))
}

fn number_chirho(number_chirho: u32) -> TypeChirho {
    mk_num_lit_ty_chirho(&number_chirho.into())
}

fn text_chirho(text_chirho: &str) -> TypeChirho {
    let codes_chirho: Vec<_> = text_chirho.chars().map(u32::from).collect();
    mk_str_lit_ty_chirho(&codes_chirho)
}

fn normal_chirho(type_chirho: TypeChirho) -> String {
    let local_chirho = FamInstEnvChirho::default();
    let normal_chirho =
        normalise_type_chirho(&local_chirho, RoleChirho::NominalChirho, type_chirho);
    format!("{normal_chirho:?}")
}

#[track_caller]
fn check_chirho(
    (module_chirho, family_chirho): (&str, &str),
    args_chirho: &[TypeChirho],
    result_chirho: Option<TypeChirho>,
) {
    let con_chirho = library_ty_con_chirho(module_chirho, family_chirho);
    let whole_chirho = mk_ty_con_app_chirho(con_chirho, args_chirho);
    assert_eq!(
        normal_chirho(whole_chirho),
        format!("{:?}", result_chirho.unwrap_or(whole_chirho))
    );
}

#[test]
fn numbers_in_types_are_computed_chirho() {
    let nats_chirho = "GHC.Internal.TypeNats";
    let variable_chirho = ty_var_chirho("n", ty_con_ty_chirho(TyConKeyChirho::NaturalKeyChirho));
    for (family_chirho, left_chirho, right_chirho, result_chirho) in [
        ("+", 2, 3, Some(5)),
        ("-", 7, 3, Some(4)),
        ("-", 3, 7, None),
        ("*", 6, 7, Some(42)),
        ("^", 2, 10, Some(1024)),
        ("^", 0, 0, Some(1)),
        ("Div", 17, 5, Some(3)),
        ("Mod", 17, 5, Some(2)),
        ("Div", 17, 0, None),
        ("Mod", 17, 0, None),
    ] {
        check_chirho(
            (nats_chirho, family_chirho),
            &[number_chirho(left_chirho), number_chirho(right_chirho)],
            result_chirho.map(number_chirho),
        );
    }
    for (family_chirho, args_chirho, result_chirho) in [
        (
            "+",
            [number_chirho(0), variable_chirho],
            Some(variable_chirho),
        ),
        (
            "+",
            [variable_chirho, number_chirho(0)],
            Some(variable_chirho),
        ),
        ("+", [variable_chirho, number_chirho(1)], None),
        (
            "-",
            [variable_chirho, number_chirho(0)],
            Some(variable_chirho),
        ),
        ("-", [variable_chirho, variable_chirho], None),
        (
            "*",
            [number_chirho(0), variable_chirho],
            Some(number_chirho(0)),
        ),
        (
            "*",
            [variable_chirho, number_chirho(1)],
            Some(variable_chirho),
        ),
        (
            "^",
            [variable_chirho, number_chirho(0)],
            Some(number_chirho(1)),
        ),
        (
            "^",
            [number_chirho(1), variable_chirho],
            Some(number_chirho(1)),
        ),
        (
            "Mod",
            [variable_chirho, number_chirho(1)],
            Some(number_chirho(0)),
        ),
    ] {
        check_chirho((nats_chirho, family_chirho), &args_chirho, result_chirho);
    }
    for (number_of_chirho, log_chirho) in
        [(1, Some(0)), (1023, Some(9)), (1024, Some(10)), (0, None)]
    {
        check_chirho(
            (nats_chirho, "Log2"),
            &[number_chirho(number_of_chirho)],
            log_chirho.map(number_chirho),
        );
    }
}

/// `2 ^ (2 ^ 40)` has more digits than there is memory for.
#[test]
fn a_power_too_long_to_compute_stays_chirho() {
    let power_chirho = library_ty_con_chirho("GHC.Internal.TypeNats", "^");
    let forty_chirho = mk_ty_con_app_chirho(power_chirho, &[number_chirho(2), number_chirho(40)]);
    let whole_chirho = mk_ty_con_app_chirho(power_chirho, &[number_chirho(2), forty_chirho]);
    let exponent_chirho = mk_num_lit_ty_chirho(&(1_u64 << 40).into());
    let stuck_chirho = mk_ty_con_app_chirho(power_chirho, &[number_chirho(2), exponent_chirho]);
    assert_eq!(normal_chirho(whole_chirho), format!("{stuck_chirho:?}"));
}

#[test]
fn texts_in_types_are_computed_chirho() {
    let lits_chirho = "GHC.Internal.TypeLits";
    let character_chirho = |character_chirho: char| mk_char_lit_ty_chirho(character_chirho.into());
    let variable_chirho = ty_var_chirho("s", ty_con_ty_chirho(TyConKeyChirho::SymbolKeyChirho));
    check_chirho(
        (lits_chirho, "AppendSymbol"),
        &[text_chirho("Hallelu"), text_chirho("jah")],
        Some(text_chirho("Hallelujah")),
    );
    check_chirho(
        (lits_chirho, "AppendSymbol"),
        &[variable_chirho, text_chirho("")],
        Some(variable_chirho),
    );
    check_chirho(
        (lits_chirho, "ConsSymbol"),
        &[character_chirho('a'), text_chirho("men")],
        Some(text_chirho("amen")),
    );
    check_chirho(
        (lits_chirho, "CharToNat"),
        &[character_chirho('A')],
        Some(number_chirho(65)),
    );
    check_chirho(
        (lits_chirho, "NatToChar"),
        &[number_chirho(97)],
        Some(character_chirho('a')),
    );
    check_chirho(
        (lits_chirho, "NatToChar"),
        &[number_chirho(0x11_0000)],
        None,
    );
    let uncons_chirho = library_ty_con_chirho(lits_chirho, "UnconsSymbol");
    for (whole_chirho, result_chirho) in [
        ("", "(Nothing (Tuple2 Char Symbol))"),
        (
            "ab",
            "(Just (Tuple2 Char Symbol) ((,) Char Symbol 'a' \"b\"))",
        ),
    ] {
        assert_eq!(
            normal_chirho(mk_ty_con_app_chirho(
                uncons_chirho,
                &[text_chirho(whole_chirho)]
            )),
            result_chirho
        );
    }
}

#[test]
fn literals_in_types_are_compared_chirho() {
    let ordering_chirho = ty_con_ty_chirho;
    for (module_chirho, family_chirho, args_chirho, result_chirho) in [
        (
            "GHC.Internal.TypeNats.Internal",
            "CmpNat",
            [number_chirho(1), number_chirho(2)],
            TyConKeyChirho::OrdLtKeyChirho,
        ),
        (
            "GHC.Internal.TypeLits.Internal",
            "CmpSymbol",
            [text_chirho("b"), text_chirho("abc")],
            TyConKeyChirho::OrdGtKeyChirho,
        ),
        (
            "GHC.Internal.TypeLits.Internal",
            "CmpChar",
            [mk_char_lit_ty_chirho(65), mk_char_lit_ty_chirho(65)],
            TyConKeyChirho::OrdEqKeyChirho,
        ),
    ] {
        check_chirho(
            (module_chirho, family_chirho),
            &args_chirho,
            Some(ordering_chirho(result_chirho)),
        );
    }
}

/// `GHC.Internal.Data.Type.Equality`:
///
/// ```haskell
/// type family a == b where
///   f a == g b = f == g && a == b
///   a == a = 'True
///   _ == _ = 'False
/// ```
#[test]
fn an_equation_waits_for_those_before_it_chirho() {
    let equality_chirho = ("GHC.Internal.Data.Type.Equality", "==");
    let type_chirho = lifted_type_kind_chirho();
    let int_chirho = ty_con_ty_chirho(TyConKeyChirho::IntKeyChirho);
    let bool_chirho = ty_con_ty_chirho(TyConKeyChirho::BoolKeyChirho);
    let true_chirho = ty_con_ty_chirho(TyConKeyChirho::TrueKeyChirho);
    let false_chirho = ty_con_ty_chirho(TyConKeyChirho::FalseKeyChirho);
    let list_chirho = |element_chirho| {
        mk_ty_con_app_chirho(
            builtin_chirho::ty_con_chirho(TyConKeyChirho::ListKeyChirho),
            &[element_chirho],
        )
    };
    let a_chirho = ty_var_chirho("a", type_chirho);
    let b_chirho = ty_var_chirho("b", type_chirho);
    for (left_chirho, right_chirho, result_chirho) in [
        (int_chirho, int_chirho, Some(true_chirho)),
        (int_chirho, bool_chirho, Some(false_chirho)),
        (
            list_chirho(int_chirho),
            list_chirho(int_chirho),
            Some(true_chirho),
        ),
        (
            list_chirho(int_chirho),
            list_chirho(bool_chirho),
            Some(false_chirho),
        ),
        (list_chirho(int_chirho), int_chirho, Some(false_chirho)),
        // `a` may turn out to be an application, for which the first equation is.
        (a_chirho, a_chirho, None),
        (a_chirho, b_chirho, None),
    ] {
        check_chirho(
            equality_chirho,
            &[type_chirho, left_chirho, right_chirho],
            result_chirho,
        );
    }
}

/// The equations that follow from knowing a sum or a text.
#[test]
fn what_follows_from_a_result_chirho() {
    let add_chirho = library_ty_con_chirho("GHC.Internal.TypeNats", "+");
    let variable_chirho = ty_var_chirho("n", ty_con_ty_chirho(TyConKeyChirho::NaturalKeyChirho));
    let other_chirho = ty_var_chirho("m", ty_con_ty_chirho(TyConKeyChirho::NaturalKeyChirho));
    let follows_chirho = |args_chirho: &[TypeChirho], result_chirho| {
        format!(
            "{:?}",
            try_interact_top_fam_chirho(add_chirho, args_chirho, result_chirho)
        )
    };
    let equation_chirho = |left_chirho: TypeChirho, right_chirho: TypeChirho| {
        format!("{:?}", [(left_chirho, right_chirho)])
    };
    assert_eq!(
        follows_chirho(&[number_chirho(3), variable_chirho], number_chirho(10)),
        equation_chirho(variable_chirho, number_chirho(7))
    );
    assert_eq!(
        follows_chirho(&[number_chirho(3), variable_chirho], number_chirho(2)),
        "[]"
    );
    assert_eq!(
        format!(
            "{:?}",
            try_interact_inert_fam_chirho(
                add_chirho,
                &[number_chirho(3), variable_chirho],
                &[other_chirho, number_chirho(3)],
            )
        ),
        equation_chirho(variable_chirho, other_chirho)
    );
}

/// `newtype Sum a = Sum { getSum :: a }`, and a newtype of a newtype.
#[test]
fn newtypes_open_down_to_what_they_hold_chirho() {
    let local_chirho = FamInstEnvChirho::default();
    let int_chirho = ty_con_ty_chirho(TyConKeyChirho::IntKeyChirho);
    let internal_chirho = "GHC.Internal.Data.Semigroup.Internal";
    let sum_chirho = library_ty_con_chirho(internal_chirho, "Sum");
    let dual_chirho = library_ty_con_chirho(internal_chirho, "Dual");
    let both_chirho = mk_ty_con_app_chirho(
        dual_chirho,
        &[mk_ty_con_app_chirho(sum_chirho, &[int_chirho])],
    );
    let opened_chirho = top_normalise_type_maybe_chirho(&local_chirho, both_chirho)
        .expect("a newtype can be opened");
    assert!(opened_chirho.same_chirho(int_chirho));
    assert!(top_normalise_type_maybe_chirho(&local_chirho, int_chirho).is_none());
}
