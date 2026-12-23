// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the checker works out about the libraries' things is what GHC wrote about them.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashSet;

use haskelujah_bootlib_chirho::interfaces_chirho::{LibraryInterfacesChirho, ModIfaceChirho};
use haskelujah_syntax_chirho::hs_chirho::{ModuleChirho, RoleChirho};

use crate::checker_chirho::environment_chirho::*;
use crate::checker_chirho::things_chirho::*;
use crate::checker_chirho::types_chirho::*;

fn load_all_chirho() -> Vec<&'static ModIfaceChirho> {
    LibraryInterfacesChirho::embedded_chirho()
        .interface_modules_chirho()
        .map(load_interface_id_chirho)
        .collect()
}

fn all_modules_chirho() -> HashSet<ModuleChirho> {
    LibraryInterfacesChirho::embedded_chirho()
        .interface_modules_chirho()
        .map(library_module_chirho)
        .collect()
}

fn all_things_chirho() -> Vec<TyThingChirho> {
    load_all_chirho()
        .into_iter()
        .flat_map(|iface_chirho| {
            iface_chirho
                .mi_decls_chirho
                .iter()
                .chain(&iface_chirho.wired_in_chirho)
        })
        .map(|index_chirho| {
            let name_chirho = library_name_chirho(index_chirho.binders_chirho[0]);
            lookup_global_chirho(name_chirho).expect("the name is declared")
        })
        .collect()
}

fn none_chirho(wrong_chirho: &[String]) {
    assert!(
        wrong_chirho.is_empty(),
        "{} wrong:\n{}",
        wrong_chirho.len(),
        wrong_chirho[..wrong_chirho.len().min(20)].join("\n")
    );
}

#[test]
fn every_built_in_name_is_declared_chirho() {
    for key_chirho in TyConKeyChirho::ALL_CHIRHO {
        let con_chirho = builtin_chirho::ty_con_chirho(*key_chirho);
        assert_eq!(con_chirho.key_chirho(), Some(*key_chirho));
    }
}

/// Asking for one the checker does not know would panic.
#[test]
fn every_built_in_family_is_known_chirho() {
    let mut count_chirho = 0;
    for thing_chirho in all_things_chirho() {
        if let TyThingChirho::ATyConChirho(con_chirho) = thing_chirho
            && con_chirho.is_built_in_syn_fam_ty_con_chirho()
        {
            assert!(try_match_fam_chirho(con_chirho, &[]).is_none());
            count_chirho += 1;
        }
    }
    assert_eq!(count_chirho, 15);
}

/// Every term has a type of kind `TYPE r`. What gives a dictionary (an instance's function,
/// a class's constructor, the way to a superclass) has a constraint for its type, and so
/// have three functions of GHC's own.
#[test]
fn every_term_has_a_type_chirho() {
    let mut wrong_chirho = Vec::new();
    let mut count_chirho = 0;
    for thing_chirho in all_things_chirho() {
        let declared_chirho = std::iter::once((true, thing_chirho));
        let implicit_chirho = thing_chirho
            .implicit_chirho()
            .into_iter()
            .map(|part_chirho| (false, part_chirho));
        for (is_declared_chirho, part_chirho) in declared_chirho.chain(implicit_chirho) {
            let TyThingChirho::AnIdChirho(id_chirho) = part_chirho else {
                continue;
            };
            count_chirho += 1;
            let kind_chirho = type_kind_chirho(id_chirho.type_chirho());
            let is_right_chirho = if is_declared_chirho && !id_chirho.is_dfun_id_chirho() {
                is_type_like_kind_chirho(kind_chirho)
            } else {
                is_type_or_constraint_chirho(kind_chirho)
            };
            if !is_right_chirho {
                wrong_chirho.push(format!("{id_chirho:?}"));
            }
        }
    }
    wrong_chirho.sort();
    assert_eq!(
        wrong_chirho,
        [
            "absentConstraintError",
            "impossibleConstraintError",
            "noinlineConstraint"
        ]
    );
    assert!(count_chirho > 20_000, "{count_chirho}");
}

#[test]
fn constructors_have_the_wrappers_ghc_gave_them_chirho() {
    let mut wrong_chirho = Vec::new();
    for thing_chirho in all_things_chirho() {
        let TyThingChirho::ATyConChirho(con_chirho) = thing_chirho else {
            continue;
        };
        for con_chirho in con_chirho.ty_con_data_cons_chirho() {
            let ours_chirho = con_chirho.wrapper_required_chirho();
            if ours_chirho != con_chirho.has_wrapper_chirho() {
                wrong_chirho.push(format!("{con_chirho:?}: we say {ours_chirho}"));
            }
        }
    }
    none_chirho(&wrong_chirho);
}

#[test]
fn every_instance_is_found_by_its_head_chirho() {
    let mut wrong_chirho = Vec::new();
    load_all_chirho();
    let visible_chirho = all_modules_chirho();
    let local_chirho = InstEnvChirho::default();
    let envs_chirho = InstEnvsChirho {
        local_chirho: &local_chirho,
        visible_chirho: &visible_chirho,
    };
    let instances_chirho = with_library_instances_chirho(InstEnvChirho::elems_chirho);
    for instance_chirho in &instances_chirho {
        let head_chirho = instance_chirho.head_chirho();
        let again_chirho = ClsInstChirho::local_chirho(
            instance_chirho.dfun_chirho(),
            instance_chirho.flag_chirho(),
            head_chirho.clone(),
            None,
        );
        if !again_chirho.same_facts_chirho(*instance_chirho) {
            wrong_chirho.push(format!(
                "{instance_chirho:?}: another orphan or rough match"
            ));
        }
        let (subst_chirho, _) = freshen_ty_var_bndrs_chirho(&head_chirho.vars_chirho);
        let found_chirho = lookup_inst_env_chirho(
            false,
            envs_chirho,
            head_chirho.class_chirho,
            &subst_chirho.subst_tys_chirho(&head_chirho.types_chirho),
        );
        let names_chirho: Vec<_> = found_chirho
            .matches_chirho
            .iter()
            .map(|(match_chirho, _)| match_chirho.name_chirho())
            .collect();
        if names_chirho != [instance_chirho.name_chirho()] {
            wrong_chirho.push(format!("{instance_chirho:?}: found {names_chirho:?}"));
        }
    }
    none_chirho(&wrong_chirho);
    assert!(instances_chirho.len() > 4_000, "{}", instances_chirho.len());
}

#[test]
fn every_family_instance_is_found_by_its_head_chirho() {
    let mut wrong_chirho = Vec::new();
    load_all_chirho();
    let local_chirho = FamInstEnvChirho::default();
    let instances_chirho = with_library_family_instances_chirho(FamInstEnvChirho::elems_chirho);
    for instance_chirho in &instances_chirho {
        let head_chirho = instance_chirho.head_chirho();
        let again_chirho = FamInstChirho::local_chirho(
            instance_chirho.flavor_chirho(),
            instance_chirho.axiom_chirho(),
        );
        if !again_chirho.same_facts_chirho(*instance_chirho) {
            wrong_chirho.push(format!(
                "{instance_chirho:?}: another orphan or rough match"
            ));
        }
        let (subst_chirho, _) = freshen_ty_var_bndrs_chirho(&head_chirho.vars_chirho);
        let family_chirho = instance_chirho.ty_con_chirho();
        let args_chirho = subst_chirho.subst_tys_chirho(&head_chirho.types_chirho);
        let found_chirho = lookup_fam_inst_env_chirho(&local_chirho, family_chirho, &args_chirho);
        let names_chirho: Vec<_> = found_chirho
            .iter()
            .map(|match_chirho| match_chirho.instance_chirho.name_chirho())
            .collect();
        if names_chirho != [instance_chirho.name_chirho()] {
            wrong_chirho.push(format!("{instance_chirho:?}: found {names_chirho:?}"));
        }
        let reduced_chirho = reduce_ty_fam_app_maybe_chirho(
            &local_chirho,
            RoleChirho::RepresentationalChirho,
            family_chirho,
            &args_chirho,
        );
        let rhs_chirho = subst_chirho.subst_ty_chirho(head_chirho.rhs_chirho);
        if !reduced_chirho.is_some_and(|type_chirho| eq_type_chirho(type_chirho, rhs_chirho)) {
            wrong_chirho.push(format!(
                "{instance_chirho:?}: reduces to {reduced_chirho:?}"
            ));
        }
        let conflicts_chirho =
            lookup_fam_inst_env_conflicts_chirho(&local_chirho, *instance_chirho);
        if !conflicts_chirho.is_empty() {
            wrong_chirho.push(format!(
                "{instance_chirho:?}: conflicts with {conflicts_chirho:?}"
            ));
        }
    }
    none_chirho(&wrong_chirho);
    assert!(instances_chirho.len() > 300, "{}", instances_chirho.len());
}

/// `computeAxiomIncomps`, and each equation of a closed family applies to its own left
/// side unless one before it does.
#[test]
fn equations_of_closed_families_are_as_incompatible_as_ghc_says_chirho() {
    let mut wrong_chirho = Vec::new();
    let mut incompatible_chirho = 0;
    for thing_chirho in all_things_chirho() {
        let TyThingChirho::ACoAxiomChirho(axiom_chirho) = thing_chirho else {
            continue;
        };
        let again_chirho = mk_branched_co_axiom_chirho(
            axiom_chirho.name_chirho(),
            axiom_chirho.ty_con_chirho(),
            axiom_chirho.branches_chirho().to_vec(),
        );
        for (index_chirho, (ours_chirho, theirs_chirho)) in again_chirho
            .branches_chirho()
            .iter()
            .zip(axiom_chirho.branches_chirho())
            .enumerate()
        {
            incompatible_chirho += theirs_chirho.cab_incomps_chirho.len();
            if ours_chirho.cab_incomps_chirho != theirs_chirho.cab_incomps_chirho {
                wrong_chirho.push(format!(
                    "{axiom_chirho:?}[{index_chirho}]: {:?}, GHC {:?}",
                    ours_chirho.cab_incomps_chirho, theirs_chirho.cab_incomps_chirho
                ));
            }
        }
    }
    none_chirho(&wrong_chirho);
    assert!(incompatible_chirho > 0);
}
