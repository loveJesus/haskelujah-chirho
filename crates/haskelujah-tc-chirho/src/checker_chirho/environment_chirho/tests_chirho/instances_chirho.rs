// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which of several instances is chosen: the examples of GHC's Notes [Instance overlap and
//! guards] and [Rules for instance lookup], for the class `Bits`, which has no instance for
//! lists.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashSet;

use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, OccNameChirho, OverlapModeChirho, external_name_chirho,
};

use super::families_chirho::ty_var_chirho;
use crate::checker_chirho::environment_chirho::*;
use crate::checker_chirho::things_chirho::builtin_chirho::{
    lifted_type_kind_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::things_chirho::*;
use crate::checker_chirho::types_chirho::*;

fn class_chirho() -> ClassChirho {
    let module_chirho = ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Bits");
    lookup_class_chirho(external_name_chirho(
        module_chirho,
        OccNameChirho::tc_chirho("Bits"),
    ))
    .expect("the library has the class")
}

fn lists_chirho(depth_chirho: usize, element_chirho: TypeChirho) -> TypeChirho {
    (0..depth_chirho).fold(element_chirho, |type_chirho, _| {
        mk_ty_con_app_chirho(ty_con_chirho(TyConKeyChirho::ListKeyChirho), &[type_chirho])
    })
}

fn int_chirho() -> TypeChirho {
    ty_con_ty_chirho(TyConKeyChirho::IntKeyChirho)
}

fn instance_chirho(
    text_chirho: &str,
    mode_chirho: OverlapModeChirho,
    make_chirho: impl Fn(TypeChirho) -> TypeChirho,
) -> ClsInstChirho {
    let variable_chirho = ty_var_chirho("a", lifted_type_kind_chirho());
    let type_chirho = make_chirho(variable_chirho);
    let var_chirho = get_ty_var_maybe_chirho(variable_chirho).unwrap();
    let vars_chirho = if ty_co_vars_of_type_chirho(type_chirho).contains_chirho(var_chirho) {
        vec![var_chirho]
    } else {
        Vec::new()
    };
    let name_chirho = external_name_chirho(
        ModuleChirho::new_chirho("main", "Main"),
        OccNameChirho::var_chirho(text_chirho),
    );
    let class_chirho = class_chirho();
    let dfun_type_chirho = mk_spec_for_all_tys_chirho(
        &vars_chirho,
        mk_class_pred_chirho(class_chirho, &[type_chirho]),
    );
    ClsInstChirho::local_chirho(
        IdChirho::new_vanilla_global_chirho(name_chirho, dfun_type_chirho),
        OverlapFlagChirho {
            overlap_mode_chirho: mode_chirho,
            is_safe_overlap_chirho: false,
        },
        InstanceHeadChirho {
            vars_chirho,
            class_chirho,
            types_chirho: vec![type_chirho],
        },
        None,
    )
}

/// The names of the instances that match and of those that may, whatever the order in which
/// the instances were declared.
#[track_caller]
fn check_chirho(
    instances_chirho: &[ClsInstChirho],
    wanted_chirho: TypeChirho,
    matches_chirho: &[&str],
    unifiers_chirho: &[&str],
) {
    for first_chirho in 0..instances_chirho.len() {
        for backwards_chirho in [false, true] {
            let mut order_chirho = instances_chirho.to_vec();
            order_chirho.rotate_left(first_chirho);
            if backwards_chirho {
                order_chirho.reverse();
            }
            let mut local_chirho = InstEnvChirho::default();
            for instance_chirho in &order_chirho {
                local_chirho.insert_chirho(*instance_chirho);
            }
            let result_chirho = lookup_inst_env_chirho(
                false,
                InstEnvsChirho {
                    local_chirho: &local_chirho,
                    visible_chirho: &HashSet::from([ModuleChirho::new_chirho("main", "Main")]),
                },
                class_chirho(),
                &[wanted_chirho],
            );
            let sorted_chirho = |found_chirho: Vec<ClsInstChirho>| {
                let mut names_chirho: Vec<_> = found_chirho
                    .iter()
                    .map(|found_chirho| {
                        found_chirho
                            .name_chirho()
                            .occ_chirho()
                            .text_chirho
                            .text_chirho()
                    })
                    .collect();
                names_chirho.sort();
                names_chirho
            };
            assert_eq!(
                sorted_chirho(
                    result_chirho
                        .matches_chirho
                        .iter()
                        .map(|(found_chirho, _)| *found_chirho)
                        .collect()
                ),
                matches_chirho,
                "matches, declared as {order_chirho:?}"
            );
            assert_eq!(
                sorted_chirho(result_chirho.unifiers_chirho.coherent_chirho().to_vec()),
                unifiers_chirho,
                "unifiers, declared as {order_chirho:?}"
            );
        }
    }
}

#[test]
fn the_more_specific_instance_wins_if_one_says_so_chirho() {
    use OverlapModeChirho::{NoOverlapChirho, OverlappableChirho, OverlappingChirho};
    let one_chirho =
        |mode_chirho| instance_chirho("one", mode_chirho, |a_chirho| lists_chirho(1, a_chirho));
    let two_chirho =
        |mode_chirho| instance_chirho("two", mode_chirho, |a_chirho| lists_chirho(2, a_chirho));
    let wanted_chirho = lists_chirho(2, int_chirho());
    let plain_chirho = [one_chirho(NoOverlapChirho), two_chirho(NoOverlapChirho)];
    check_chirho(&plain_chirho, wanted_chirho, &["one", "two"], &[]);
    let overlapping_chirho = [one_chirho(NoOverlapChirho), two_chirho(OverlappingChirho)];
    check_chirho(&overlapping_chirho, wanted_chirho, &["two"], &[]);
    let overlappable_chirho = [one_chirho(OverlappableChirho), two_chirho(NoOverlapChirho)];
    check_chirho(&overlappable_chirho, wanted_chirho, &["two"], &[]);
    // Only one matches, but the other may once more is known of `b`.
    let unknown_chirho = lists_chirho(1, ty_var_chirho("b", lifted_type_kind_chirho()));
    check_chirho(&overlapping_chirho, unknown_chirho, &["one"], &["two"]);
    check_chirho(
        &overlapping_chirho,
        lists_chirho(1, int_chirho()),
        &["one"],
        &[],
    );
}

/// `J1`, `J2` and `J3` of the Note: the second is out, and still rules out the third.
#[test]
fn an_overridden_instance_still_overrides_chirho() {
    let instances_chirho = [
        instance_chirho("exact", OverlapModeChirho::NoOverlapChirho, |_| {
            lists_chirho(2, int_chirho())
        }),
        instance_chirho("guard", OverlapModeChirho::OverlapsChirho, |a_chirho| {
            lists_chirho(2, a_chirho)
        }),
        instance_chirho("general", OverlapModeChirho::NoOverlapChirho, |a_chirho| {
            lists_chirho(1, a_chirho)
        }),
    ];
    let wanted_chirho = lists_chirho(2, int_chirho());
    check_chirho(&instances_chirho, wanted_chirho, &["exact"], &[]);
    let [exact_chirho, _, general_chirho] = instances_chirho;
    check_chirho(
        &[exact_chirho, general_chirho],
        wanted_chirho,
        &["exact", "general"],
        &[],
    );
}

#[test]
fn an_incoherent_instance_stands_in_nobody_s_way_chirho() {
    let special_chirho =
        |mode_chirho| instance_chirho("special", mode_chirho, |_| lists_chirho(1, int_chirho()));
    let general_chirho =
        |mode_chirho| instance_chirho("general", mode_chirho, |a_chirho| lists_chirho(1, a_chirho));
    let unknown_chirho = lists_chirho(1, ty_var_chirho("b", lifted_type_kind_chirho()));
    // As a unifier it does not count.
    check_chirho(
        &[
            general_chirho(OverlapModeChirho::NoOverlapChirho),
            special_chirho(OverlapModeChirho::IncoherentChirho),
        ],
        unknown_chirho,
        &["general"],
        &[],
    );
    // As the match it does not wait for the others.
    check_chirho(
        &[
            general_chirho(OverlapModeChirho::IncoherentChirho),
            special_chirho(OverlapModeChirho::NoOverlapChirho),
        ],
        unknown_chirho,
        &["general"],
        &[],
    );
}
