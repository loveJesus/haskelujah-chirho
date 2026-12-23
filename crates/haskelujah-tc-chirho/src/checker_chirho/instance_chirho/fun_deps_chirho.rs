// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Functional dependencies: what follows from two constraints of a class or from a
//! constraint and an instance. `compiler/GHC/Tc/Instance/FunDeps.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use crate::checker_chirho::constraint_chirho::is_unsatisfiable_ct_maybe_chirho;
use crate::checker_chirho::environment_chirho::{
    ClsInstChirho, InstEnvsChirho, RoughMatchTcChirho, TypeEqnChirho, class_instances_chirho,
    instance_cant_match_chirho, rough_match_tcs_chirho, tc_match_ty_kis_x_chirho,
    tc_unify_fun_deps_chirho,
};
use crate::checker_chirho::things_chirho::{
    ClassChirho, EqRelChirho, FunDepChirho, PredChirho, classify_pred_type_chirho,
    is_ip_class_chirho, trans_super_classes_chirho,
};
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, SubstChirho, TyVarChirho, TyVarSetChirho, TypeChirho, close_over_kinds_chirho,
    eq_type_chirho, eq_types_chirho, injective_vars_of_types_chirho, ty_co_vars_of_types_chirho,
};

/// `FunDepEqn`: equalities that a functional dependency gives. They hold for some choice of
/// the variables, which only occur on the left sides.
#[derive(Clone, Debug)]
pub struct FunDepEqnChirho<L> {
    pub fd_qtvs_chirho: Vec<TyVarChirho>,
    pub fd_eqs_chirho: Vec<TypeEqnChirho>,
    pub fd_loc_chirho: L,
}

/// `instFD`: the types on the two sides of a dependency.
fn inst_fd_chirho(
    dep_chirho: &FunDepChirho,
    vars_chirho: &[TyVarChirho],
    types_chirho: &[TypeChirho],
) -> (Vec<TypeChirho>, Vec<TypeChirho>) {
    let side_chirho = |wanted_chirho: &[TyVarChirho]| {
        wanted_chirho
            .iter()
            .map(|wanted_chirho| {
                let place_chirho = vars_chirho
                    .iter()
                    .position(|var_chirho| var_chirho == wanted_chirho);
                types_chirho[place_chirho.expect("a dependency is on the class's own variables")]
            })
            .collect()
    };
    (side_chirho(&dep_chirho.0), side_chirho(&dep_chirho.1))
}

/// `improveFromAnother`: what follows from two constraints.
pub fn improve_from_another_chirho<L: Clone>(
    fd_loc_chirho: &L,
    left_chirho: PredTypeChirho,
    right_chirho: PredTypeChirho,
) -> Vec<FunDepEqnChirho<L>> {
    let (
        PredChirho::ClassPredChirho(class_chirho, left_chirho),
        PredChirho::ClassPredChirho(other_chirho, right_chirho),
    ) = (
        classify_pred_type_chirho(left_chirho),
        classify_pred_type_chirho(right_chirho),
    )
    else {
        return Vec::new();
    };
    if class_chirho != other_chirho {
        return Vec::new();
    }
    let vars_chirho = class_chirho.class_ty_vars_chirho();
    class_chirho
        .class_fun_deps_chirho()
        .iter()
        .filter_map(|dep_chirho| {
            let (left_args_chirho, left_results_chirho) =
                inst_fd_chirho(dep_chirho, vars_chirho, left_chirho);
            let (right_args_chirho, right_results_chirho) =
                inst_fd_chirho(dep_chirho, vars_chirho, right_chirho);
            if !eq_types_chirho(&left_args_chirho, &right_args_chirho) {
                return None;
            }
            let fd_eqs_chirho: Vec<_> = left_results_chirho
                .into_iter()
                .zip(right_results_chirho)
                .filter(|(left_chirho, right_chirho)| !eq_type_chirho(*left_chirho, *right_chirho))
                .collect();
            (!fd_eqs_chirho.is_empty()).then(|| FunDepEqnChirho {
                fd_qtvs_chirho: Vec::new(),
                fd_eqs_chirho,
                fd_loc_chirho: fd_loc_chirho.clone(),
            })
        })
        .collect()
}

/// `improveFromInstEnv`: what follows from a constraint and the instances of its class.
pub fn improve_from_inst_env_chirho<L>(
    envs_chirho: InstEnvsChirho<'_>,
    mut fd_loc_chirho: impl FnMut(ClsInstChirho) -> L,
    class_chirho: ClassChirho,
    types_chirho: &[TypeChirho],
) -> Vec<FunDepEqnChirho<L>> {
    let deps_chirho = class_chirho.class_fun_deps_chirho();
    if deps_chirho.is_empty() {
        return Vec::new();
    }
    let vars_chirho = class_chirho.class_ty_vars_chirho();
    let rough_chirho = rough_match_tcs_chirho(types_chirho);
    let instances_chirho = class_instances_chirho(envs_chirho, class_chirho);
    let mut found_chirho = Vec::new();
    for dep_chirho in deps_chirho {
        let trimmed_chirho = trim_rough_match_tcs_chirho(vars_chirho, dep_chirho, &rough_chirho);
        for instance_chirho in &instances_chirho {
            if let Some((fd_qtvs_chirho, fd_eqs_chirho)) = improve_cls_fd_chirho(
                vars_chirho,
                dep_chirho,
                *instance_chirho,
                types_chirho,
                &trimmed_chirho,
            ) {
                found_chirho.push(FunDepEqnChirho {
                    fd_qtvs_chirho,
                    fd_eqs_chirho,
                    fd_loc_chirho: fd_loc_chirho(*instance_chirho),
                });
            }
        }
    }
    found_chirho
}

/// `improveClsFD`.
fn improve_cls_fd_chirho(
    class_vars_chirho: &[TyVarChirho],
    dep_chirho: &FunDepChirho,
    instance_chirho: ClsInstChirho,
    types_chirho: &[TypeChirho],
    rough_chirho: &[RoughMatchTcChirho],
) -> Option<(Vec<TyVarChirho>, Vec<TypeEqnChirho>)> {
    let head_chirho = instance_chirho.head_chirho();
    if instance_cant_match_chirho(
        &rough_match_tcs_chirho(&head_chirho.types_chirho),
        rough_chirho,
    ) {
        return None;
    }
    let (inst_args_chirho, inst_results_chirho) =
        inst_fd_chirho(dep_chirho, class_vars_chirho, &head_chirho.types_chirho);
    let (args_chirho, results_chirho) = inst_fd_chirho(dep_chirho, class_vars_chirho, types_chirho);
    let mut in_scope_chirho = TyVarSetChirho::from(head_chirho.vars_chirho.as_slice());
    in_scope_chirho.union_chirho(&ty_co_vars_of_types_chirho(&args_chirho));
    let subst_chirho = tc_match_ty_kis_x_chirho(
        SubstChirho::empty_chirho(in_scope_chirho),
        &inst_args_chirho,
        &args_chirho,
    )?;
    if tc_match_ty_kis_x_chirho(subst_chirho.clone(), &inst_results_chirho, &results_chirho)
        .is_some()
    {
        // The instance matches: it will be used.
        return None;
    }
    let result_vars_chirho = ty_co_vars_of_types_chirho(&inst_results_chirho);
    let equations_chirho: Vec<TypeEqnChirho> = subst_chirho
        .subst_tys_chirho(&inst_results_chirho)
        .into_iter()
        .zip(results_chirho)
        .collect();
    if equations_chirho.is_empty() {
        return None;
    }
    let vars_chirho = head_chirho
        .vars_chirho
        .iter()
        .filter(|var_chirho| {
            !subst_chirho.contains_chirho(**var_chirho)
                && result_vars_chirho.contains_chirho(**var_chirho)
        })
        .map(|var_chirho| {
            var_chirho.set_kind_chirho(subst_chirho.subst_ty_chirho(var_chirho.kind_chirho()))
        })
        .collect();
    Some((vars_chirho, equations_chirho))
}

/// `trimRoughMatchTcs`: only what is on the left of the dependency counts.
fn trim_rough_match_tcs_chirho(
    class_vars_chirho: &[TyVarChirho],
    dep_chirho: &FunDepChirho,
    rough_chirho: &[RoughMatchTcChirho],
) -> Vec<RoughMatchTcChirho> {
    class_vars_chirho
        .iter()
        .zip(rough_chirho)
        .map(|(var_chirho, rough_chirho)| {
            if dep_chirho.0.contains(var_chirho) {
                *rough_chirho
            } else {
                RoughMatchTcChirho::WildCardChirho
            }
        })
        .collect()
}

/// `CoverageProblem`: the variables that a dependency does not determine.
#[derive(Clone, Debug)]
pub struct CoverageProblemChirho {
    pub not_covered_fundep_chirho: FunDepChirho,
    pub not_covered_fundep_inst_chirho: (Vec<TypeChirho>, Vec<TypeChirho>),
    pub not_covered_vars_chirho: TyVarSetChirho,
    /// Whether `UndecidableInstances` would not help either.
    pub failed_liberal_chirho: bool,
}

/// `checkInstCoverage`: that an instance's left sides determine its right sides, liberally
/// with the help of the instance's context.
pub fn check_inst_coverage_chirho(
    be_liberal_chirho: bool,
    class_chirho: ClassChirho,
    theta_chirho: &[PredTypeChirho],
    types_chirho: &[TypeChirho],
) -> Result<(), Box<CoverageProblemChirho>> {
    if theta_chirho
        .iter()
        .any(|pred_chirho| is_unsatisfiable_ct_maybe_chirho(*pred_chirho).is_some())
    {
        return Ok(());
    }
    for dep_chirho in class_chirho.class_fun_deps_chirho() {
        let (left_chirho, right_chirho) = inst_fd_chirho(
            dep_chirho,
            class_chirho.class_ty_vars_chirho(),
            types_chirho,
        );
        let left_vars_chirho = ty_co_vars_of_types_chirho(&left_chirho);
        let right_vars_chirho = ty_co_vars_of_types_chirho(&right_chirho);
        let undetermined_chirho = |determined_chirho: &TyVarSetChirho| {
            let mut vars_chirho = right_vars_chirho.clone();
            vars_chirho.minus_chirho(determined_chirho);
            vars_chirho
        };
        let liberal_chirho =
            undetermined_chirho(&close_wrt_fun_deps_chirho(theta_chirho, &left_vars_chirho));
        let not_covered_vars_chirho = if be_liberal_chirho {
            liberal_chirho.clone()
        } else {
            undetermined_chirho(&left_vars_chirho)
        };
        if !not_covered_vars_chirho.is_empty_chirho() {
            return Err(Box::new(CoverageProblemChirho {
                not_covered_fundep_chirho: dep_chirho.clone(),
                not_covered_fundep_inst_chirho: (left_chirho, right_chirho),
                not_covered_vars_chirho,
                failed_liberal_chirho: !liberal_chirho.is_empty_chirho(),
            }));
        }
    }
    Ok(())
}

/// `closeWrtFunDeps`: the variables that the given ones determine through the constraints.
pub fn close_wrt_fun_deps_chirho(
    preds_chirho: &[PredTypeChirho],
    fixed_chirho: &TyVarSetChirho,
) -> TyVarSetChirho {
    let mut determined_chirho = Vec::new();
    for pred_chirho in preds_chirho {
        for pred_chirho in
            std::iter::once(*pred_chirho).chain(trans_super_classes_chirho(*pred_chirho))
        {
            match classify_pred_type_chirho(pred_chirho) {
                PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) => {
                    determined_chirho.push((vec![left_chirho], vec![right_chirho]));
                    determined_chirho.push((vec![right_chirho], vec![left_chirho]));
                }
                PredChirho::ClassPredChirho(class_chirho, args_chirho)
                    if !is_ip_class_chirho(class_chirho) =>
                {
                    determined_chirho.extend(class_chirho.class_fun_deps_chirho().iter().map(
                        |dep_chirho| {
                            inst_fd_chirho(
                                dep_chirho,
                                class_chirho.class_ty_vars_chirho(),
                                args_chirho,
                            )
                        },
                    ));
                }
                _ => {}
            }
        }
    }
    let determined_chirho: Vec<(TyVarSetChirho, TyVarSetChirho)> = determined_chirho
        .into_iter()
        .map(|(left_chirho, right_chirho)| {
            (
                ty_co_vars_of_types_chirho(&left_chirho),
                injective_vars_of_types_chirho(true, &right_chirho),
            )
        })
        .collect();
    let mut fixed_chirho = fixed_chirho.clone();
    loop {
        let before_chirho = fixed_chirho.len_chirho();
        for (left_chirho, right_chirho) in &determined_chirho {
            if left_chirho.is_subset_chirho(&fixed_chirho) {
                fixed_chirho.union_chirho(&close_over_kinds_chirho(right_chirho));
            }
        }
        if fixed_chirho.len_chirho() == before_chirho {
            return fixed_chirho;
        }
    }
}

/// `checkFunDeps`: the instances whose dependencies disagree with a new one's.
pub fn check_fun_deps_chirho(
    envs_chirho: InstEnvsChirho<'_>,
    class_chirho: ClassChirho,
    instance_chirho: ClsInstChirho,
) -> Vec<ClsInstChirho> {
    let deps_chirho = class_chirho.class_fun_deps_chirho();
    if deps_chirho.is_empty() {
        return Vec::new();
    }
    let class_vars_chirho = class_chirho.class_ty_vars_chirho();
    let head_chirho = instance_chirho.head_chirho();
    let rough_chirho = rough_match_tcs_chirho(&head_chirho.types_chirho);
    class_instances_chirho(envs_chirho, class_chirho)
        .into_iter()
        .filter(|other_chirho| {
            let other_head_chirho = other_chirho.head_chirho();
            deps_chirho.iter().any(|dep_chirho| {
                let trimmed_chirho =
                    trim_rough_match_tcs_chirho(class_vars_chirho, dep_chirho, &rough_chirho);
                if instance_cant_match_chirho(
                    &trimmed_chirho,
                    &rough_match_tcs_chirho(&other_head_chirho.types_chirho),
                ) {
                    return false;
                }
                let (left_chirho, right_chirho) =
                    inst_fd_chirho(dep_chirho, class_vars_chirho, &head_chirho.types_chirho);
                let (other_left_chirho, other_right_chirho) = inst_fd_chirho(
                    dep_chirho,
                    class_vars_chirho,
                    &other_head_chirho.types_chirho,
                );
                let mut vars_chirho = TyVarSetChirho::from(head_chirho.vars_chirho.as_slice());
                vars_chirho.union_chirho(&TyVarSetChirho::from(
                    other_head_chirho.vars_chirho.as_slice(),
                ));
                tc_unify_fun_deps_chirho(&vars_chirho, &left_chirho, &other_left_chirho)
                    .is_some_and(|subst_chirho| {
                        tc_unify_fun_deps_chirho(
                            &vars_chirho,
                            &subst_chirho.subst_tys_chirho(&right_chirho),
                            &subst_chirho.subst_tys_chirho(&other_right_chirho),
                        )
                        .is_none()
                    })
            })
        })
        .collect()
}
