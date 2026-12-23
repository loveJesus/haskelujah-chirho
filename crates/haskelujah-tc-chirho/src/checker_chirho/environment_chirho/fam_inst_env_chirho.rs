// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The instances of type and data families, and reducing a family's application with them:
//! `compiler/GHC/Core/FamInstEnv.hs`.
//!
//! GHC gives the coercion between a type and what it reduces to; here there is only the
//! type.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashMap;
use std::fmt;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho, RoleChirho};

use super::global_chirho::with_library_family_instances_chirho;
use super::inst_env_chirho::{choose_orphan_anchor_chirho, orph_names_of_type_chirho};
use super::literal_families_chirho::try_match_fam_chirho;
use super::rough_map_chirho::{
    RoughLookupChirho, RoughMapChirho, RoughMatchLookupTcChirho, RoughMatchTcChirho,
    rough_match_tcs_chirho, rough_match_tcs_lookup_chirho,
};
use super::unify_chirho::{
    UnifyResultChirho, always_bind_fam_chirho, always_bind_tv_chirho, tc_match_tys_chirho,
    tc_unify_ty_for_injectivity_chirho, tc_unify_tys_fg_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::things_chirho::{CoAxBranchChirho, CoAxiomChirho, TyConChirho};
use crate::checker_chirho::types_chirho::{
    InScopeSetChirho, SubstChirho, TidyEnvChirho, TidyOccEnvChirho, TyVarChirho, TyVarSetChirho,
    TypeChirho, TypeFlagsChirho, TypeNodeChirho, apply_tys_x_chirho, eq_type_chirho,
    expand_syn_ty_con_app_maybe_chirho, mk_app_tys_chirho, mk_for_all_ty_chirho, mk_fun_ty_chirho,
    mk_ty_con_app_chirho, mk_ty_var_ty_chirho, split_app_tys_no_view_chirho,
    split_ty_con_app_maybe_chirho, tc_split_ty_con_app_maybe_chirho, ty_co_vars_of_type_chirho,
};

/// `FamFlavor`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FamFlavorChirho {
    SynFamilyInstChirho,
    /// `data instance`: the type constructor that has its constructors.
    DataFamilyInstChirho(TyConChirho),
}

/// The equation of an instance: for all `vars`, the family at `types` is `rhs`.
#[derive(Clone, Debug)]
pub struct FamInstHeadChirho {
    pub vars_chirho: Vec<TyVarChirho>,
    pub types_chirho: Vec<TypeChirho>,
    pub rhs_chirho: TypeChirho,
}

struct FamInstDataChirho {
    family_name_chirho: NameChirho,
    /// The family, and then the head of each argument.
    rough_chirho: Vec<RoughMatchTcChirho>,
    axiom_name_chirho: NameChirho,
    axiom_chirho: LazyChirho<CoAxiomChirho>,
    flavor_chirho: LazyChirho<FamFlavorChirho>,
    head_chirho: LazyChirho<FamInstHeadChirho>,
    /// `fi_orphan`: as an instance of a class has it.
    anchor_chirho: Option<OccNameChirho>,
}

/// `FamInst`. Its type variables are its own: no type that is looked up mentions them.
#[derive(Clone, Copy)]
pub struct FamInstChirho(&'static FamInstDataChirho);

impl fmt::Debug for FamInstChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.axiom_name_chirho.fmt(f_chirho)
    }
}

impl FamInstChirho {
    /// `mkImportedFamInst`: the equation comes from the axiom when somebody looks at it.
    pub(super) fn imported_chirho(
        family_name_chirho: NameChirho,
        rough_chirho: Vec<RoughMatchTcChirho>,
        axiom_name_chirho: NameChirho,
        axiom_chirho: LazyChirho<CoAxiomChirho>,
        anchor_chirho: Option<OccNameChirho>,
    ) -> Self {
        let instance_chirho = Self(Box::leak(Box::new(FamInstDataChirho {
            family_name_chirho,
            rough_chirho: with_family_chirho(family_name_chirho, rough_chirho),
            axiom_name_chirho,
            axiom_chirho,
            flavor_chirho: LazyChirho::hole_chirho(),
            head_chirho: LazyChirho::hole_chirho(),
            anchor_chirho,
        })));
        instance_chirho.0.flavor_chirho.defer_chirho(move || {
            let axiom_chirho = instance_chirho.axiom_chirho();
            split_ty_con_app_maybe_chirho(axiom_chirho.single_branch_chirho().cab_rhs_chirho)
                .map(|(con_chirho, _)| con_chirho)
                .filter(|con_chirho| {
                    con_chirho
                        .ty_con_fam_inst_sig_maybe_chirho()
                        .is_some_and(|(_, _, own_chirho)| own_chirho == axiom_chirho)
                })
                .map_or(
                    FamFlavorChirho::SynFamilyInstChirho,
                    FamFlavorChirho::DataFamilyInstChirho,
                )
        });
        instance_chirho.0.head_chirho.defer_chirho(move || {
            let branch_chirho = instance_chirho.axiom_chirho().single_branch_chirho();
            FamInstHeadChirho {
                vars_chirho: branch_chirho.cab_tvs_chirho.clone(),
                types_chirho: branch_chirho.cab_lhs_chirho.clone(),
                rhs_chirho: branch_chirho.cab_rhs_chirho,
            }
        });
        instance_chirho
    }

    /// `mkLocalFamInst`, with the fresh variables `newFamInst` gives the equation: the
    /// axiom's may be those of a class or an instance the family belongs to.
    ///
    /// # Panics
    ///
    /// If the axiom's name is not one other modules can see, or it has several equations.
    pub fn local_chirho(flavor_chirho: FamFlavorChirho, axiom_chirho: CoAxiomChirho) -> Self {
        let family_name_chirho = axiom_chirho.ty_con_chirho().name_chirho();
        let branch_chirho = axiom_chirho.single_branch_chirho();
        let module_chirho = axiom_chirho
            .name_chirho()
            .module_chirho()
            .expect("an instance has a global name");
        let names_chirho = branch_chirho
            .cab_lhs_chirho
            .iter()
            .flat_map(|type_chirho| orph_names_of_type_chirho(*type_chirho))
            .chain([family_name_chirho]);
        let (subst_chirho, vars_chirho) =
            freshen_ty_var_bndrs_chirho(&branch_chirho.cab_tvs_chirho);
        Self(Box::leak(Box::new(FamInstDataChirho {
            family_name_chirho,
            rough_chirho: with_family_chirho(
                family_name_chirho,
                rough_match_tcs_chirho(&branch_chirho.cab_lhs_chirho),
            ),
            axiom_name_chirho: axiom_chirho.name_chirho(),
            axiom_chirho: LazyChirho::ready_chirho(axiom_chirho),
            flavor_chirho: LazyChirho::ready_chirho(flavor_chirho),
            anchor_chirho: choose_orphan_anchor_chirho(module_chirho, names_chirho),
            head_chirho: LazyChirho::ready_chirho(FamInstHeadChirho {
                vars_chirho,
                types_chirho: subst_chirho.subst_tys_chirho(&branch_chirho.cab_lhs_chirho),
                rhs_chirho: subst_chirho.subst_ty_chirho(branch_chirho.cab_rhs_chirho),
            }),
        })))
    }

    /// The name of its axiom, which is the instance's own.
    pub fn name_chirho(self) -> NameChirho {
        self.0.axiom_name_chirho
    }

    pub fn family_name_chirho(self) -> NameChirho {
        self.0.family_name_chirho
    }

    /// `famInstAxiom`.
    pub fn axiom_chirho(self) -> CoAxiomChirho {
        *self.0.axiom_chirho
    }

    /// `famInstTyCon`: the family.
    pub fn ty_con_chirho(self) -> TyConChirho {
        self.axiom_chirho().ty_con_chirho()
    }

    pub fn flavor_chirho(self) -> FamFlavorChirho {
        *self.0.flavor_chirho
    }

    /// `famInstRepTyCon_maybe`.
    pub fn rep_ty_con_maybe_chirho(self) -> Option<TyConChirho> {
        match self.flavor_chirho() {
            FamFlavorChirho::DataFamilyInstChirho(con_chirho) => Some(con_chirho),
            FamFlavorChirho::SynFamilyInstChirho => None,
        }
    }

    pub fn head_chirho(self) -> &'static FamInstHeadChirho {
        &self.0.head_chirho
    }

    /// The same place in the environment, and an orphan where the other is one.
    #[cfg(test)]
    pub(super) fn same_facts_chirho(self, other_chirho: Self) -> bool {
        self.0.rough_chirho == other_chirho.0.rough_chirho
            && self.0.anchor_chirho == other_chirho.0.anchor_chirho
    }

    pub fn is_orphan_chirho(self) -> bool {
        self.0.anchor_chirho.is_none()
    }
}

fn with_family_chirho(
    family_chirho: NameChirho,
    mut rough_chirho: Vec<RoughMatchTcChirho>,
) -> Vec<RoughMatchTcChirho> {
    rough_chirho.insert(0, RoughMatchTcChirho::KnownTcChirho(family_chirho));
    rough_chirho
}

/// `freshenTyVarBndrs`: variables like these that occur nowhere yet.
pub fn freshen_ty_var_bndrs_chirho(vars_chirho: &[TyVarChirho]) -> (SubstChirho, Vec<TyVarChirho>) {
    let mut subst_chirho = SubstChirho::default();
    let vars_chirho = vars_chirho
        .iter()
        .map(|var_chirho| {
            let name_chirho = var_chirho.name_chirho();
            let new_chirho = TyVarChirho::new_chirho(
                NameChirho::internal_chirho(name_chirho.occ_chirho(), name_chirho.span_chirho()),
                subst_chirho.subst_ty_unchecked_chirho(var_chirho.kind_chirho()),
            );
            subst_chirho.extend_with_clone_chirho(*var_chirho, new_chirho);
            new_chirho
        })
        .collect();
    (subst_chirho, vars_chirho)
}

/// `FamInstEnv`.
#[derive(Default, Debug)]
pub struct FamInstEnvChirho(RoughMapChirho<FamInstChirho>);

impl FamInstEnvChirho {
    /// `extendFamInstEnv`.
    pub fn insert_chirho(&mut self, instance_chirho: FamInstChirho) {
        self.0
            .insert_chirho(&instance_chirho.0.rough_chirho, instance_chirho);
    }

    /// `famInstEnvElts`.
    pub fn elems_chirho(&self) -> Vec<FamInstChirho> {
        self.0.elems_chirho()
    }
}

/// The candidates of the program, then those of the libraries read so far. They are copied
/// out, since looking at one can read more interfaces.
fn candidates_chirho(
    local_chirho: &FamInstEnvChirho,
    key_chirho: &[RoughMatchLookupTcChirho],
    wanted_chirho: RoughLookupChirho,
) -> Vec<FamInstChirho> {
    let mut found_chirho = local_chirho.0.lookup_chirho(key_chirho, wanted_chirho);
    found_chirho.extend(with_library_family_instances_chirho(|library_chirho| {
        library_chirho.0.lookup_chirho(key_chirho, wanted_chirho)
    }));
    found_chirho
}

/// `familyInstances`.
pub fn family_instances_chirho(
    local_chirho: &FamInstEnvChirho,
    family_chirho: TyConChirho,
) -> Vec<FamInstChirho> {
    candidates_chirho(
        local_chirho,
        &[RoughMatchLookupTcChirho::KnownTcChirho(
            family_chirho.name_chirho(),
        )],
        RoughLookupChirho::UnifiersChirho,
    )
}

fn unify_lhs_chirho(left_chirho: &[TypeChirho], right_chirho: &[TypeChirho]) -> UnifyResultChirho {
    tc_unify_tys_fg_chirho(
        &always_bind_fam_chirho,
        &always_bind_tv_chirho,
        left_chirho,
        right_chirho,
    )
}

/// `compatibleBranches`: where both equations apply they say the same.
pub fn compatible_branches_chirho(
    left_chirho: &CoAxBranchChirho,
    right_chirho: &CoAxBranchChirho,
) -> bool {
    // An eta-reduced data instance has fewer arguments than another.
    let common_chirho = left_chirho
        .cab_lhs_chirho
        .len()
        .min(right_chirho.cab_lhs_chirho.len());
    match unify_lhs_chirho(
        &left_chirho.cab_lhs_chirho[..common_chirho],
        &right_chirho.cab_lhs_chirho[..common_chirho],
    ) {
        UnifyResultChirho::SurelyApartChirho => true,
        UnifyResultChirho::MaybeApartChirho(..) => false,
        UnifyResultChirho::UnifiableChirho(subst_chirho) => eq_type_chirho(
            subst_chirho.subst_ty_add_in_scope_chirho(left_chirho.cab_rhs_chirho),
            subst_chirho.subst_ty_add_in_scope_chirho(right_chirho.cab_rhs_chirho),
        ),
    }
}

/// `injectiveBranches`: whether both equations can be there when a family is injective in
/// the arguments marked. If not, the two instances that break it.
///
/// # Errors
///
/// The two equations at arguments where their right sides are the same.
pub fn injective_branches_chirho(
    injectivity_chirho: &[bool],
    left_chirho: &CoAxBranchChirho,
    right_chirho: &CoAxBranchChirho,
) -> Result<(), Box<(CoAxBranchChirho, CoAxBranchChirho)>> {
    let mut in_scope_chirho = TyVarSetChirho::from(&left_chirho.cab_tvs_chirho[..]);
    in_scope_chirho.union_chirho(&TyVarSetChirho::from(&right_chirho.cab_tvs_chirho[..]));
    let Some(subst_chirho) = tc_unify_ty_for_injectivity_chirho(
        true,
        in_scope_chirho.into(),
        left_chirho.cab_rhs_chirho,
        right_chirho.cab_rhs_chirho,
    ) else {
        return Ok(());
    };
    let at_chirho = |branch_chirho: &CoAxBranchChirho| CoAxBranchChirho {
        cab_lhs_chirho: subst_chirho.subst_tys_chirho(&branch_chirho.cab_lhs_chirho),
        cab_rhs_chirho: subst_chirho.subst_ty_chirho(branch_chirho.cab_rhs_chirho),
        ..branch_chirho.clone()
    };
    let (left_chirho, right_chirho) = (at_chirho(left_chirho), at_chirho(right_chirho));
    let same_chirho = injectivity_chirho
        .iter()
        .zip(
            left_chirho
                .cab_lhs_chirho
                .iter()
                .zip(&right_chirho.cab_lhs_chirho),
        )
        .all(|(injective_chirho, (l_chirho, r_chirho))| {
            !injective_chirho || eq_type_chirho(*l_chirho, *r_chirho)
        });
    if same_chirho {
        Ok(())
    } else {
        Err(Box::new((left_chirho, right_chirho)))
    }
}

/// `computeAxiomIncomps`.
fn compute_axiom_incomps_chirho(branches_chirho: &mut [CoAxBranchChirho]) {
    for index_chirho in 0..branches_chirho.len() {
        let (before_chirho, rest_chirho) = branches_chirho.split_at_mut(index_chirho);
        let branch_chirho = &mut rest_chirho[0];
        // The nearest first, as GHC has them.
        branch_chirho.cab_incomps_chirho = (0..index_chirho)
            .rev()
            .filter(|other_chirho| {
                !compatible_branches_chirho(branch_chirho, &before_chirho[*other_chirho])
            })
            .collect();
    }
}

/// `mkCoAxBranch`: the variables get spellings that tell them apart, none of them `_`.
pub fn mk_co_ax_branch_chirho(
    vars_chirho: &[TyVarChirho],
    eta_vars_chirho: &[TyVarChirho],
    lhs_chirho: &[TypeChirho],
    rhs_chirho: TypeChirho,
    roles_chirho: Vec<RoleChirho>,
    span_chirho: SpanChirho,
) -> CoAxBranchChirho {
    let mut env_chirho = TidyEnvChirho {
        occs_chirho: TidyOccEnvChirho::new_chirho([OccNameChirho::tv_chirho("_")]),
        ..TidyEnvChirho::default()
    };
    CoAxBranchChirho {
        cab_loc_chirho: span_chirho,
        cab_tvs_chirho: env_chirho.var_bndrs_chirho(vars_chirho),
        cab_eta_tvs_chirho: env_chirho.var_bndrs_chirho(eta_vars_chirho),
        cab_roles_chirho: roles_chirho,
        cab_lhs_chirho: env_chirho.types_chirho(lhs_chirho),
        cab_rhs_chirho: env_chirho.type_chirho(rhs_chirho),
        cab_incomps_chirho: Vec::new(),
    }
}

/// `mkBranchedCoAxiom`: a closed family's.
pub fn mk_branched_co_axiom_chirho(
    name_chirho: NameChirho,
    family_chirho: TyConChirho,
    mut branches_chirho: Vec<CoAxBranchChirho>,
) -> CoAxiomChirho {
    CoAxiomChirho::new_chirho(
        name_chirho,
        RoleChirho::NominalChirho,
        family_chirho,
        LazyChirho::new_chirho(move || {
            compute_axiom_incomps_chirho(&mut branches_chirho);
            branches_chirho
        }),
    )
}

/// `mkUnbranchedCoAxiom`.
pub fn mk_unbranched_co_axiom_chirho(
    role_chirho: RoleChirho,
    name_chirho: NameChirho,
    family_chirho: TyConChirho,
    branch_chirho: CoAxBranchChirho,
) -> CoAxiomChirho {
    CoAxiomChirho::new_chirho(
        name_chirho,
        role_chirho,
        family_chirho,
        LazyChirho::ready_chirho(vec![CoAxBranchChirho {
            cab_incomps_chirho: Vec::new(),
            ..branch_chirho
        }]),
    )
}

/// `mkSingleCoAxiom`.
pub fn mk_single_co_axiom_chirho(
    role_chirho: RoleChirho,
    name_chirho: NameChirho,
    (vars_chirho, eta_vars_chirho): (&[TyVarChirho], &[TyVarChirho]),
    (family_chirho, lhs_chirho): (TyConChirho, &[TypeChirho]),
    rhs_chirho: TypeChirho,
) -> CoAxiomChirho {
    let branch_chirho = mk_co_ax_branch_chirho(
        vars_chirho,
        eta_vars_chirho,
        lhs_chirho,
        rhs_chirho,
        vec![RoleChirho::NominalChirho; vars_chirho.len()],
        name_chirho.span_chirho(),
    );
    mk_unbranched_co_axiom_chirho(role_chirho, name_chirho, family_chirho, branch_chirho)
}

/// `FamInstMatch`: an instance and what its variables are, with the arguments that are more
/// than it takes after them.
#[derive(Clone, Debug)]
pub struct FamInstMatchChirho {
    pub instance_chirho: FamInstChirho,
    pub types_chirho: Vec<TypeChirho>,
}

fn family_key_chirho(
    family_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Vec<RoughMatchLookupTcChirho> {
    let mut key_chirho = rough_match_tcs_lookup_chirho(args_chirho);
    key_chirho.insert(
        0,
        RoughMatchLookupTcChirho::KnownTcChirho(family_chirho.name_chirho()),
    );
    key_chirho
}

/// `lookupFamInstEnv`.
pub fn lookup_fam_inst_env_chirho(
    local_chirho: &FamInstEnvChirho,
    family_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Vec<FamInstMatchChirho> {
    if !family_chirho.is_open_family_ty_con_chirho() {
        return Vec::new();
    }
    let key_chirho = family_key_chirho(family_chirho, args_chirho);
    candidates_chirho(local_chirho, &key_chirho, RoughLookupChirho::MatchesChirho)
        .into_iter()
        .filter_map(|instance_chirho| {
            let head_chirho = instance_chirho.head_chirho();
            // Only a data instance can have fewer arguments than its family takes.
            let taken_chirho = if family_chirho.is_type_family_ty_con_chirho() {
                family_chirho.ty_con_arity_chirho()
            } else {
                head_chirho.types_chirho.len()
            };
            let (own_chirho, rest_chirho) = args_chirho.split_at_checked(taken_chirho)?;
            let subst_chirho = tc_match_tys_chirho(&head_chirho.types_chirho, own_chirho)?;
            let mut types_chirho = subst_chirho.subst_ty_vars_chirho(&head_chirho.vars_chirho);
            types_chirho.extend(rest_chirho);
            Some(FamInstMatchChirho {
                instance_chirho,
                types_chirho,
            })
        })
        .collect()
}

/// `lookupFamInstEnvConflicts`: the instances that say something else than this one where
/// both apply.
pub fn lookup_fam_inst_env_conflicts_chirho(
    local_chirho: &FamInstEnvChirho,
    instance_chirho: FamInstChirho,
) -> Vec<FamInstChirho> {
    let family_chirho = instance_chirho.ty_con_chirho();
    if !family_chirho.is_open_family_ty_con_chirho() {
        return Vec::new();
    }
    let key_chirho = family_key_chirho(family_chirho, &instance_chirho.head_chirho().types_chirho);
    candidates_chirho(local_chirho, &key_chirho, RoughLookupChirho::UnifiersChirho)
        .into_iter()
        .filter(|other_chirho| {
            !compatible_branches_chirho(
                other_chirho.axiom_chirho().single_branch_chirho(),
                instance_chirho.axiom_chirho().single_branch_chirho(),
            )
        })
        .collect()
}

/// `lookupFamInstEnvInjectivityConflicts`: the equations that with this instance's break
/// the family's injectivity.
pub fn lookup_fam_inst_env_injectivity_conflicts_chirho(
    injectivity_chirho: &[bool],
    local_chirho: &FamInstEnvChirho,
    instance_chirho: FamInstChirho,
) -> Vec<&'static CoAxBranchChirho> {
    let family_chirho = instance_chirho.ty_con_chirho();
    if !family_chirho.is_open_family_ty_con_chirho() {
        return Vec::new();
    }
    let new_chirho = instance_chirho.axiom_chirho().single_branch_chirho();
    family_instances_chirho(local_chirho, family_chirho)
        .into_iter()
        .map(|other_chirho| other_chirho.axiom_chirho().single_branch_chirho())
        .filter(|old_chirho| {
            injective_branches_chirho(injectivity_chirho, old_chirho, new_chirho).is_err()
        })
        .collect()
}

/// `isDominatedBy`: an earlier equation always applies first.
pub fn is_dominated_by_chirho(
    branch_chirho: &CoAxBranchChirho,
    branches_chirho: &[CoAxBranchChirho],
) -> bool {
    branches_chirho.iter().any(|earlier_chirho| {
        tc_match_tys_chirho(
            &earlier_chirho.cab_lhs_chirho,
            &branch_chirho.cab_lhs_chirho,
        )
        .is_some()
    })
}

/// `reduceTyFamApp_maybe`: one step, for arguments that are reduced already. At the
/// representational role a data family is its instance's own type too.
pub fn reduce_ty_fam_app_maybe_chirho(
    local_chirho: &FamInstEnvChirho,
    role_chirho: RoleChirho,
    family_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    let by_instance_chirho = match role_chirho {
        RoleChirho::PhantomChirho => return None,
        RoleChirho::RepresentationalChirho => family_chirho.is_open_family_ty_con_chirho(),
        RoleChirho::NominalChirho => family_chirho.is_open_type_family_ty_con_chirho(),
    };
    if by_instance_chirho {
        let match_chirho = lookup_fam_inst_env_chirho(local_chirho, family_chirho, args_chirho)
            .into_iter()
            .next()?;
        let branch_chirho = match_chirho
            .instance_chirho
            .axiom_chirho()
            .single_branch_chirho();
        return Some(branch_rhs_chirho(branch_chirho, &match_chirho.types_chirho));
    }
    if let Some(axiom_chirho) = family_chirho.closed_syn_family_axiom_maybe_chirho() {
        let (branch_chirho, types_chirho) = choose_branch_chirho(axiom_chirho, args_chirho)?;
        return Some(branch_rhs_chirho(branch_chirho, &types_chirho));
    }
    if !family_chirho.is_built_in_syn_fam_ty_con_chirho() {
        return None;
    }
    // These take all their arguments and give no function.
    try_match_fam_chirho(family_chirho, args_chirho)
}

/// `mkAxInstRHS`.
fn branch_rhs_chirho(branch_chirho: &CoAxBranchChirho, types_chirho: &[TypeChirho]) -> TypeChirho {
    apply_tys_x_chirho(
        &branch_chirho.cab_tvs_chirho,
        branch_chirho.cab_rhs_chirho,
        types_chirho,
    )
}

/// `apartnessCheck`: whether no earlier branch that disagrees with this one can ever match.
pub fn apartness_check_chirho(
    axiom_chirho: CoAxiomChirho,
    branch_chirho: &CoAxBranchChirho,
    target_chirho: &[TypeChirho],
) -> bool {
    branch_chirho
        .cab_incomps_chirho
        .iter()
        .all(|earlier_chirho| {
            matches!(
                unify_lhs_chirho(
                    target_chirho,
                    &axiom_chirho.branches_chirho()[*earlier_chirho].cab_lhs_chirho
                ),
                UnifyResultChirho::SurelyApartChirho
            )
        })
}

/// `chooseBranch`: the first equation of a closed family that applies, and what its
/// variables are. Those before it that could still apply rule it out.
pub fn choose_branch_chirho(
    axiom_chirho: CoAxiomChirho,
    args_chirho: &[TypeChirho],
) -> Option<(&'static CoAxBranchChirho, Vec<TypeChirho>)> {
    let branches_chirho = axiom_chirho.branches_chirho();
    let taken_chirho = branches_chirho.first()?.cab_lhs_chirho.len();
    let (target_chirho, rest_chirho) = args_chirho.split_at_checked(taken_chirho)?;
    branches_chirho.iter().find_map(|branch_chirho| {
        let subst_chirho = tc_match_tys_chirho(&branch_chirho.cab_lhs_chirho, target_chirho)?;
        apartness_check_chirho(axiom_chirho, branch_chirho, target_chirho).then(|| {
            let mut types_chirho = subst_chirho.subst_ty_vars_chirho(&branch_chirho.cab_tvs_chirho);
            types_chirho.extend(rest_chirho);
            (branch_chirho, types_chirho)
        })
    })
}

/// `RecTcChecker`: how often each newtype has been opened, so that one made of itself comes
/// to an end.
#[derive(Clone, Default, Debug)]
pub struct RecTcCheckerChirho(HashMap<NameChirho, u32>);

/// `defaultRecTcMaxBound`.
const REC_TC_MAX_BOUND_CHIRHO: u32 = 100;

impl RecTcCheckerChirho {
    /// `checkRecTc`: counts one more, unless it has been enough.
    pub fn check_chirho(&mut self, con_chirho: TyConChirho) -> bool {
        let count_chirho = self.0.entry(con_chirho.name_chirho()).or_default();
        *count_chirho += 1;
        *count_chirho <= REC_TC_MAX_BOUND_CHIRHO + 1
    }
}

/// `NormaliseStepResult`.
#[derive(Clone, Copy, Debug)]
pub enum NormaliseStepResultChirho {
    DoneChirho,
    /// Going on would never end.
    AbortChirho,
    StepChirho(TypeChirho),
}

/// `instNewTyCon_maybe`: what a newtype at enough arguments is made of.
pub fn inst_new_ty_con_maybe_chirho(
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    let (vars_chirho, rhs_chirho, _) = con_chirho.unwrap_new_ty_con_etad_maybe_chirho()?;
    (vars_chirho.len() <= args_chirho.len())
        .then(|| apply_tys_x_chirho(vars_chirho, rhs_chirho, args_chirho))
}

/// `unwrapNewTypeStepper`.
pub fn unwrap_new_type_stepper_chirho(
    seen_chirho: &mut RecTcCheckerChirho,
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> NormaliseStepResultChirho {
    match inst_new_ty_con_maybe_chirho(con_chirho, args_chirho) {
        None => NormaliseStepResultChirho::DoneChirho,
        Some(_) if !seen_chirho.check_chirho(con_chirho) => NormaliseStepResultChirho::AbortChirho,
        Some(type_chirho) => NormaliseStepResultChirho::StepChirho(type_chirho),
    }
}

/// `topNormaliseTypeX`: takes steps at the head until none is left; nothing if there was
/// none, or no end to them.
pub fn top_normalise_type_x_chirho(
    mut stepper_chirho: impl FnMut(
        &mut RecTcCheckerChirho,
        TyConChirho,
        &[TypeChirho],
    ) -> NormaliseStepResultChirho,
    mut type_chirho: TypeChirho,
) -> Option<TypeChirho> {
    let mut seen_chirho = RecTcCheckerChirho::default();
    let mut stepped_chirho = false;
    while let Some((con_chirho, args_chirho)) = split_ty_con_app_maybe_chirho(type_chirho) {
        match stepper_chirho(&mut seen_chirho, con_chirho, args_chirho) {
            NormaliseStepResultChirho::DoneChirho => break,
            NormaliseStepResultChirho::AbortChirho => return None,
            NormaliseStepResultChirho::StepChirho(next_chirho) => {
                type_chirho = next_chirho;
                stepped_chirho = true;
            }
        }
    }
    stepped_chirho.then_some(type_chirho)
}

/// `topNormaliseType_maybe`: opens newtypes and reduces families at the head.
pub fn top_normalise_type_maybe_chirho(
    local_chirho: &FamInstEnvChirho,
    type_chirho: TypeChirho,
) -> Option<TypeChirho> {
    top_normalise_type_x_chirho(
        |seen_chirho, con_chirho, args_chirho| match unwrap_new_type_stepper_chirho(
            seen_chirho,
            con_chirho,
            args_chirho,
        ) {
            NormaliseStepResultChirho::DoneChirho => {
                match top_reduce_ty_fam_app_maybe_chirho(local_chirho, con_chirho, args_chirho) {
                    Some(type_chirho) => NormaliseStepResultChirho::StepChirho(type_chirho),
                    None => NormaliseStepResultChirho::DoneChirho,
                }
            }
            other_chirho => other_chirho,
        },
        type_chirho,
    )
}

/// `topNormaliseType`.
pub fn top_normalise_type_chirho(
    local_chirho: &FamInstEnvChirho,
    type_chirho: TypeChirho,
) -> TypeChirho {
    top_normalise_type_maybe_chirho(local_chirho, type_chirho).unwrap_or(type_chirho)
}

/// `topReduceTyFamApp_maybe`: one step at the head after reducing the arguments.
pub fn top_reduce_ty_fam_app_maybe_chirho(
    local_chirho: &FamInstEnvChirho,
    family_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    if !family_chirho.is_family_ty_con_chirho() {
        return None;
    }
    let role_chirho = RoleChirho::RepresentationalChirho;
    let normaliser_chirho = NormaliserChirho {
        local_chirho,
        subst_chirho: SubstChirho::default(),
    };
    let args_chirho = normaliser_chirho.args_chirho(role_chirho, family_chirho, args_chirho);
    reduce_ty_fam_app_maybe_chirho(local_chirho, role_chirho, family_chirho, &args_chirho)
}

/// `normaliseType`: reduces every family there is in a type.
pub fn normalise_type_chirho(
    local_chirho: &FamInstEnvChirho,
    role_chirho: RoleChirho,
    type_chirho: TypeChirho,
) -> TypeChirho {
    let in_scope_chirho = InScopeSetChirho::from(ty_co_vars_of_type_chirho(type_chirho));
    NormaliserChirho {
        local_chirho,
        subst_chirho: SubstChirho::empty_chirho(in_scope_chirho),
    }
    .type_chirho(role_chirho, type_chirho)
}

/// `NormM`. The substitution is for bound variables whose kinds were reduced.
#[derive(Clone)]
struct NormaliserChirho<'a> {
    local_chirho: &'a FamInstEnvChirho,
    subst_chirho: SubstChirho,
}

impl NormaliserChirho<'_> {
    /// `normalise_type`.
    fn type_chirho(&self, role_chirho: RoleChirho, type_chirho: TypeChirho) -> TypeChirho {
        // A synonym may hide a family; a data family is one that is not marked.
        let may_reduce_chirho = role_chirho == RoleChirho::RepresentationalChirho
            || type_chirho.has_any_chirho(
                TypeFlagsChirho::FAMILY_CHIRHO.with_chirho(TypeFlagsChirho::SYNONYM_CHIRHO),
            );
        if !may_reduce_chirho && self.subst_chirho.is_empty_chirho() {
            return type_chirho;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                self.ty_con_app_chirho(role_chirho, con_chirho, args_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => type_chirho,
            TypeNodeChirho::AppTyChirho(..) => {
                let (function_chirho, args_chirho) = split_app_tys_no_view_chirho(type_chirho);
                let new_chirho = self.type_chirho(role_chirho, function_chirho);
                if tc_split_ty_con_app_maybe_chirho(new_chirho).is_some() {
                    self.type_chirho(role_chirho, mk_app_tys_chirho(new_chirho, &args_chirho))
                } else {
                    let args_chirho: Vec<_> = args_chirho
                        .iter()
                        .map(|arg_chirho| self.type_chirho(RoleChirho::NominalChirho, *arg_chirho))
                        .collect();
                    mk_app_tys_chirho(new_chirho, &args_chirho)
                }
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => mk_fun_ty_chirho(
                ft_af_chirho,
                self.type_chirho(RoleChirho::NominalChirho, ft_mult_chirho),
                self.type_chirho(role_chirho, ft_arg_chirho),
                self.type_chirho(role_chirho, ft_res_chirho),
            ),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let mut inside_chirho = self.clone();
                let var_chirho = inside_chirho
                    .subst_chirho
                    .subst_ty_var_bndr_using_chirho(binder_chirho.var_chirho, |_, kind_chirho| {
                        self.type_chirho(RoleChirho::NominalChirho, kind_chirho)
                    });
                mk_for_all_ty_chirho(
                    binder_chirho.with_var_chirho(var_chirho),
                    inside_chirho.type_chirho(role_chirho, body_chirho),
                )
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) => self
                .subst_chirho
                .lookup_ty_var_chirho(var_chirho)
                .unwrap_or_else(|| mk_ty_var_ty_chirho(var_chirho)),
        }
    }

    /// `normalise_tc_app`.
    fn ty_con_app_chirho(
        &self,
        role_chirho: RoleChirho,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> TypeChirho {
        if !con_chirho.is_fam_free_ty_con_chirho()
            && let Some(expanded_chirho) =
                expand_syn_ty_con_app_maybe_chirho(con_chirho, args_chirho)
        {
            return self.type_chirho(role_chirho, expanded_chirho);
        }
        let args_chirho = self.args_chirho(role_chirho, con_chirho, args_chirho);
        if con_chirho.is_family_ty_con_chirho()
            && let Some(reduced_chirho) = reduce_ty_fam_app_maybe_chirho(
                self.local_chirho,
                role_chirho,
                con_chirho,
                &args_chirho,
            )
        {
            // Its variables have been replaced already.
            return Self {
                local_chirho: self.local_chirho,
                subst_chirho: SubstChirho::empty_chirho(self.subst_chirho.in_scope_chirho.clone()),
            }
            .type_chirho(role_chirho, reduced_chirho);
        }
        mk_ty_con_app_chirho(con_chirho, &args_chirho)
    }

    /// `normalise_tc_args`.
    fn args_chirho(
        &self,
        role_chirho: RoleChirho,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> Vec<TypeChirho> {
        con_chirho
            .ty_con_roles_x_chirho(role_chirho)
            .zip(args_chirho)
            .map(|(role_chirho, arg_chirho)| self.type_chirho(role_chirho, *arg_chirho))
            .collect()
    }
}
