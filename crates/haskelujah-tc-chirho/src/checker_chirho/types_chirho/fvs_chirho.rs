// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The type variables a type mentions: `compiler/GHC/Core/TyCo/FVs.hs`.
//!
//! The deep functions also take the variables of the variables' kinds. The lists come in
//! GHC's order (`compiler/GHC/Utils/FV.hs`): by last occurrence, from left to right, a
//! kind's variables before the variable.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::rep_chirho::{
    TypeChirho, TypeFlagsChirho, TypeNodeChirho, app_ty_chirho, mk_for_all_ty_chirho,
    mk_fun_ty_chirho, mk_ty_var_ty_chirho, ty_con_app_chirho,
};
use super::sets_chirho::{TyVarEnvChirho, TyVarSetChirho};
use super::var_chirho::{TyVarChirho, VarBndrChirho};
use super::{core_view_chirho, partition_invisible_types_chirho, rewriter_view_chirho};
use crate::checker_chirho::things_chirho::{InjectivityChirho, TyConChirho, builtin_chirho};

const TY_VAR_CHIRHO: TypeFlagsChirho = TypeFlagsChirho::TY_VAR_CHIRHO;

/// `tyCoVarsOfType`: deep.
pub fn ty_co_vars_of_type_chirho(type_chirho: TypeChirho) -> TyVarSetChirho {
    ty_co_vars_of_types_chirho(&[type_chirho])
}

/// `tyCoVarsOfTypes`: deep.
pub fn ty_co_vars_of_types_chirho(types_chirho: &[TypeChirho]) -> TyVarSetChirho {
    let mut found_chirho = TyVarSetChirho::default();
    for type_chirho in types_chirho {
        add_vars_chirho(*type_chirho, true, &mut Vec::new(), &mut found_chirho);
    }
    found_chirho
}

/// `shallowTyCoVarsOfType`: without the variables' kinds.
pub fn shallow_ty_co_vars_of_type_chirho(type_chirho: TypeChirho) -> TyVarSetChirho {
    shallow_ty_co_vars_of_types_chirho([type_chirho])
}

/// `shallowTyCoVarsOfTypes`.
pub fn shallow_ty_co_vars_of_types_chirho(
    types_chirho: impl IntoIterator<Item = TypeChirho>,
) -> TyVarSetChirho {
    let mut found_chirho = TyVarSetChirho::default();
    for type_chirho in types_chirho {
        add_vars_chirho(type_chirho, false, &mut Vec::new(), &mut found_chirho);
    }
    found_chirho
}

fn add_vars_chirho(
    type_chirho: TypeChirho,
    deep_chirho: bool,
    bound_chirho: &mut Vec<TyVarChirho>,
    found_chirho: &mut TyVarSetChirho,
) {
    if !type_chirho.has_any_chirho(TY_VAR_CHIRHO) {
        return;
    }
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => {
            if !bound_chirho.contains(&var_chirho)
                && found_chirho.insert_chirho(var_chirho)
                && deep_chirho
            {
                // The kind was well scoped where the variable was bound, not here.
                let kind_chirho = var_chirho.kind_chirho();
                add_vars_chirho(kind_chirho, true, &mut Vec::new(), found_chirho);
            }
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            add_vars_chirho(function_chirho, deep_chirho, bound_chirho, found_chirho);
            add_vars_chirho(argument_chirho, deep_chirho, bound_chirho, found_chirho);
        }
        TypeNodeChirho::TyConAppChirho(_, arguments_chirho) => {
            for argument_chirho in arguments_chirho {
                add_vars_chirho(*argument_chirho, deep_chirho, bound_chirho, found_chirho);
            }
        }
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            let kind_chirho = binder_chirho.kind_chirho();
            add_vars_chirho(kind_chirho, deep_chirho, bound_chirho, found_chirho);
            bound_chirho.push(binder_chirho.var_chirho);
            add_vars_chirho(body_chirho, deep_chirho, bound_chirho, found_chirho);
            bound_chirho.pop();
        }
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => {
            for part_chirho in [ft_mult_chirho, ft_arg_chirho, ft_res_chirho] {
                add_vars_chirho(part_chirho, deep_chirho, bound_chirho, found_chirho);
            }
        }
        TypeNodeChirho::LitTyChirho(_) => {}
    }
}

/// `closeOverKinds`.
#[must_use]
pub fn close_over_kinds_chirho(vars_chirho: &TyVarSetChirho) -> TyVarSetChirho {
    let mut closed_chirho = vars_chirho.clone();
    for var_chirho in vars_chirho.iter_chirho() {
        let kind_chirho = var_chirho.kind_chirho();
        add_vars_chirho(kind_chirho, true, &mut Vec::new(), &mut closed_chirho);
    }
    closed_chirho
}

/// GHC's `FV`: collects variables from right to left.
#[derive(Default)]
pub struct FvChirho {
    /// The last one found is the first of the list.
    have_chirho: Vec<TyVarChirho>,
    set_chirho: TyVarSetChirho,
    bound_chirho: Vec<TyVarChirho>,
}

impl FvChirho {
    /// `fvVarList`.
    pub fn list_chirho(mut self) -> Vec<TyVarChirho> {
        self.have_chirho.reverse();
        self.have_chirho
    }

    /// `fvVarSet`.
    pub fn set_chirho(self) -> TyVarSetChirho {
        self.set_chirho
    }

    /// `unitFV`; tells whether it is new.
    pub fn unit_chirho(&mut self, var_chirho: TyVarChirho) -> bool {
        if self.bound_chirho.contains(&var_chirho) || !self.set_chirho.insert_chirho(var_chirho) {
            return false;
        }
        self.have_chirho.push(var_chirho);
        true
    }

    /// `delFV`.
    fn under_chirho(&mut self, var_chirho: TyVarChirho, inside_chirho: impl FnOnce(&mut Self)) {
        self.bound_chirho.push(var_chirho);
        inside_chirho(self);
        self.bound_chirho.pop();
    }

    /// `tyCoFVsOfType`.
    pub fn type_chirho(&mut self, type_chirho: TypeChirho) {
        if !type_chirho.has_any_chirho(TY_VAR_CHIRHO) {
            return;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                if self.unit_chirho(var_chirho) {
                    let bound_chirho = std::mem::take(&mut self.bound_chirho);
                    self.type_chirho(var_chirho.kind_chirho());
                    self.bound_chirho = bound_chirho;
                }
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.type_chirho(argument_chirho);
                self.type_chirho(function_chirho);
            }
            TypeNodeChirho::TyConAppChirho(_, arguments_chirho) => {
                self.types_chirho(arguments_chirho);
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.under_chirho(binder_chirho.var_chirho, |fv_chirho| {
                    fv_chirho.type_chirho(body_chirho);
                });
                self.type_chirho(binder_chirho.kind_chirho());
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => self.types_chirho(&[ft_mult_chirho, ft_arg_chirho, ft_res_chirho]),
            TypeNodeChirho::LitTyChirho(_) => {}
        }
    }

    /// `tyCoFVsOfTypes`.
    pub fn types_chirho(&mut self, types_chirho: &[TypeChirho]) {
        for type_chirho in types_chirho.iter().rev() {
            self.type_chirho(*type_chirho);
        }
    }

    /// `injectiveVarsOfType`: those the type determines. With `look_under`, also through
    /// the injective parameters of type families.
    pub fn injective_type_chirho(&mut self, look_under_chirho: bool, type_chirho: TypeChirho) {
        if let Some(type_chirho) = rewriter_view_chirho(type_chirho) {
            return self.injective_type_chirho(look_under_chirho, type_chirho);
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                self.injective_type_chirho(look_under_chirho, var_chirho.kind_chirho());
                self.unit_chirho(var_chirho);
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.injective_type_chirho(look_under_chirho, argument_chirho);
                self.injective_type_chirho(look_under_chirho, function_chirho);
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => {
                for part_chirho in [ft_res_chirho, ft_arg_chirho, ft_mult_chirho] {
                    self.injective_type_chirho(look_under_chirho, part_chirho);
                }
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let flags_chirho = if !con_chirho.is_type_family_ty_con_chirho() {
                    None
                } else if !look_under_chirho {
                    return;
                } else {
                    match con_chirho.ty_con_injectivity_info_chirho() {
                        InjectivityChirho::NotInjectiveChirho => return,
                        InjectivityChirho::InjectiveChirho(flags_chirho) => Some(flags_chirho),
                    }
                };
                for (index_chirho, argument_chirho) in arguments_chirho.iter().enumerate() {
                    let counts_chirho = flags_chirho
                        .as_ref()
                        .and_then(|flags_chirho| flags_chirho.get(index_chirho).copied())
                        .unwrap_or(true);
                    if counts_chirho {
                        self.injective_type_chirho(look_under_chirho, *argument_chirho);
                    }
                }
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.under_chirho(binder_chirho.var_chirho, |fv_chirho| {
                    fv_chirho.injective_type_chirho(look_under_chirho, body_chirho);
                });
                self.injective_type_chirho(look_under_chirho, binder_chirho.kind_chirho());
            }
            TypeNodeChirho::LitTyChirho(_) => {}
        }
    }

    /// `invisibleVarsOfType`: those in kinds and invisible arguments.
    pub fn invisible_type_chirho(&mut self, type_chirho: TypeChirho) {
        if let Some(type_chirho) = core_view_chirho(type_chirho) {
            return self.invisible_type_chirho(type_chirho);
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                self.invisible_type_chirho(var_chirho.kind_chirho());
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.invisible_type_chirho(argument_chirho);
                self.invisible_type_chirho(function_chirho);
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => {
                for part_chirho in [ft_res_chirho, ft_arg_chirho, ft_mult_chirho] {
                    self.invisible_type_chirho(part_chirho);
                }
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let (invisible_chirho, visible_chirho) =
                    partition_invisible_types_chirho(con_chirho, arguments_chirho);
                for argument_chirho in visible_chirho {
                    self.invisible_type_chirho(argument_chirho);
                }
                self.types_chirho(&invisible_chirho);
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.under_chirho(binder_chirho.var_chirho, |fv_chirho| {
                    fv_chirho.invisible_type_chirho(body_chirho);
                });
                self.type_chirho(binder_chirho.kind_chirho());
            }
            TypeNodeChirho::LitTyChirho(_) => {}
        }
    }
}

/// `tyCoVarsOfTypeList`.
pub fn ty_co_vars_of_type_list_chirho(type_chirho: TypeChirho) -> Vec<TyVarChirho> {
    ty_co_vars_of_types_list_chirho(&[type_chirho])
}

/// `tyCoVarsOfTypesList`.
pub fn ty_co_vars_of_types_list_chirho(types_chirho: &[TypeChirho]) -> Vec<TyVarChirho> {
    let mut fv_chirho = FvChirho::default();
    fv_chirho.types_chirho(types_chirho);
    fv_chirho.list_chirho()
}

/// `closeOverKindsList`.
pub fn close_over_kinds_list_chirho(vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
    let mut fv_chirho = FvChirho::default();
    for var_chirho in vars_chirho {
        fv_chirho.unit_chirho(*var_chirho);
    }
    for var_chirho in vars_chirho {
        fv_chirho.type_chirho(var_chirho.kind_chirho());
    }
    fv_chirho.list_chirho()
}

/// `injectiveVarsOfType`, as a set.
pub fn injective_vars_of_types_chirho(
    look_under_chirho: bool,
    types_chirho: &[TypeChirho],
) -> TyVarSetChirho {
    let mut fv_chirho = FvChirho::default();
    for type_chirho in types_chirho {
        fv_chirho.injective_type_chirho(look_under_chirho, *type_chirho);
    }
    fv_chirho.set_chirho()
}

/// `anyFreeVarsOfType`.
pub fn any_free_vars_of_type_chirho(
    wanted_chirho: &mut dyn FnMut(TyVarChirho) -> bool,
    type_chirho: TypeChirho,
) -> bool {
    fn walk_chirho(
        wanted_chirho: &mut dyn FnMut(TyVarChirho) -> bool,
        bound_chirho: &mut Vec<TyVarChirho>,
        type_chirho: TypeChirho,
    ) -> bool {
        if !type_chirho.has_any_chirho(TY_VAR_CHIRHO) {
            return false;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                !bound_chirho.contains(&var_chirho) && wanted_chirho(var_chirho)
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                walk_chirho(wanted_chirho, bound_chirho, function_chirho)
                    || walk_chirho(wanted_chirho, bound_chirho, argument_chirho)
            }
            TypeNodeChirho::TyConAppChirho(_, arguments_chirho) => arguments_chirho
                .iter()
                .any(|argument_chirho| walk_chirho(wanted_chirho, bound_chirho, *argument_chirho)),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                if walk_chirho(wanted_chirho, bound_chirho, binder_chirho.kind_chirho()) {
                    return true;
                }
                bound_chirho.push(binder_chirho.var_chirho);
                let found_chirho = walk_chirho(wanted_chirho, bound_chirho, body_chirho);
                bound_chirho.pop();
                found_chirho
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => [ft_mult_chirho, ft_arg_chirho, ft_res_chirho]
                .into_iter()
                .any(|part_chirho| walk_chirho(wanted_chirho, bound_chirho, part_chirho)),
            TypeNodeChirho::LitTyChirho(_) => false,
        }
    }
    walk_chirho(wanted_chirho, &mut Vec::new(), type_chirho)
}

/// `noFreeVarsOfType`.
pub fn no_free_vars_of_type_chirho(type_chirho: TypeChirho) -> bool {
    !any_free_vars_of_type_chirho(&mut |_| true, type_chirho)
}

/// `isInjectiveInType`: whether knowing the type is knowing the variable.
pub fn is_injective_in_type_chirho(var_chirho: TyVarChirho, type_chirho: TypeChirho) -> bool {
    if let Some(type_chirho) = rewriter_view_chirho(type_chirho) {
        return is_injective_in_type_chirho(var_chirho, type_chirho);
    }
    let inside_chirho = |part_chirho| is_injective_in_type_chirho(var_chirho, part_chirho);
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(other_chirho) => other_chirho == var_chirho,
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            inside_chirho(function_chirho) || inside_chirho(argument_chirho)
        }
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => [ft_mult_chirho, ft_arg_chirho, ft_res_chirho]
            .into_iter()
            .any(inside_chirho),
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            !con_chirho.is_type_family_ty_con_chirho()
                && arguments_chirho.iter().copied().any(inside_chirho)
        }
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            inside_chirho(binder_chirho.kind_chirho())
                || (binder_chirho.var_chirho != var_chirho && inside_chirho(body_chirho))
        }
        TypeNodeChirho::LitTyChirho(_) => false,
    }
}

/// `tyConsOfType`: the type constructors in a type, each once, type synonyms looked
/// through.
pub fn ty_cons_of_type_chirho(type_chirho: TypeChirho) -> Vec<TyConChirho> {
    fn add_chirho(con_chirho: TyConChirho, found_chirho: &mut Vec<TyConChirho>) {
        if !found_chirho.contains(&con_chirho) {
            found_chirho.push(con_chirho);
        }
    }
    fn walk_chirho(type_chirho: TypeChirho, found_chirho: &mut Vec<TyConChirho>) {
        if let Some(type_chirho) = core_view_chirho(type_chirho) {
            return walk_chirho(type_chirho, found_chirho);
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(_) | TypeNodeChirho::LitTyChirho(_) => {}
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                walk_chirho(function_chirho, found_chirho);
                walk_chirho(argument_chirho, found_chirho);
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                add_chirho(con_chirho, found_chirho);
                for argument_chirho in arguments_chirho {
                    walk_chirho(*argument_chirho, found_chirho);
                }
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                walk_chirho(binder_chirho.kind_chirho(), found_chirho);
                walk_chirho(body_chirho, found_chirho);
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => {
                add_chirho(
                    builtin_chirho::fun_ty_flag_ty_con_chirho(ft_af_chirho),
                    found_chirho,
                );
                for part_chirho in [ft_mult_chirho, ft_arg_chirho, ft_res_chirho] {
                    walk_chirho(part_chirho, found_chirho);
                }
            }
        }
    }
    let mut found_chirho = Vec::new();
    walk_chirho(type_chirho, &mut found_chirho);
    found_chirho
}

/// `scopedSort` (`compiler/GHC/Core/Predicate.hs`): every variable after those in its
/// kind, otherwise in the order given.
pub fn scoped_sort_chirho(vars_chirho: &[TyVarChirho]) -> Vec<TyVarChirho> {
    // The variables in their order, each with the variables of its kind and of the kinds
    // of all before it.
    let mut sorted_chirho: Vec<(TyVarChirho, TyVarSetChirho)> = Vec::new();
    for var_chirho in vars_chirho {
        let kind_vars_chirho = ty_co_vars_of_type_chirho(var_chirho.kind_chirho());
        // The variable goes before every one whose kind mentions it.
        let place_chirho = sorted_chirho
            .iter()
            .rposition(|(_, before_chirho)| !before_chirho.contains_chirho(*var_chirho))
            .map_or(0, |last_chirho| last_chirho + 1);
        for (_, before_chirho) in &mut sorted_chirho[place_chirho..] {
            before_chirho.union_chirho(&kind_vars_chirho);
        }
        let mut own_chirho = kind_vars_chirho;
        if let Some((_, before_chirho)) = place_chirho
            .checked_sub(1)
            .map(|previous_chirho| &sorted_chirho[previous_chirho])
        {
            own_chirho.union_chirho(before_chirho);
        }
        sorted_chirho.insert(place_chirho, (*var_chirho, own_chirho));
    }
    sorted_chirho
        .into_iter()
        .map(|(var_chirho, _)| var_chirho)
        .collect()
}

/// `tyCoVarsOfTypeWellScoped`.
pub fn ty_co_vars_of_type_well_scoped_chirho(type_chirho: TypeChirho) -> Vec<TyVarChirho> {
    scoped_sort_chirho(&ty_co_vars_of_type_list_chirho(type_chirho))
}

/// `tyCoVarsOfTypesWellScoped`.
pub fn ty_co_vars_of_types_well_scoped_chirho(types_chirho: &[TypeChirho]) -> Vec<TyVarChirho> {
    scoped_sort_chirho(&ty_co_vars_of_types_list_chirho(types_chirho))
}

/// `occCheckExpand`: the type without the variables, expanding the type synonyms that
/// mention one and do not use it. Nothing if that is not enough.
pub fn occ_check_expand_chirho(
    avoid_chirho: &[TyVarChirho],
    type_chirho: TypeChirho,
) -> Option<TypeChirho> {
    if avoid_chirho.is_empty() {
        return Some(type_chirho);
    }
    let check_chirho = OccCheckChirho {
        avoid_chirho: avoid_chirho.into(),
        renamed_chirho: TyVarEnvChirho::default(),
    };
    check_chirho.type_chirho(type_chirho)
}

#[derive(Clone)]
struct OccCheckChirho {
    avoid_chirho: TyVarSetChirho,
    /// Bound variables whose kind had to change.
    renamed_chirho: TyVarEnvChirho<TyVarChirho>,
}

impl OccCheckChirho {
    fn type_chirho(&self, type_chirho: TypeChirho) -> Option<TypeChirho> {
        if !type_chirho.has_any_chirho(TY_VAR_CHIRHO) {
            return Some(type_chirho);
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                if let Some(var_chirho) = self.renamed_chirho.get_chirho(var_chirho) {
                    return Some(mk_ty_var_ty_chirho(*var_chirho));
                }
                let bad_chirho = self.avoid_chirho.contains_chirho(var_chirho)
                    || ty_co_vars_of_type_chirho(var_chirho.kind_chirho())
                        .intersects_chirho(&self.avoid_chirho);
                (!bad_chirho).then_some(type_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => Some(type_chirho),
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => Some(app_ty_chirho(
                self.type_chirho(function_chirho)?,
                self.type_chirho(argument_chirho)?,
            )),
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => Some(mk_fun_ty_chirho(
                ft_af_chirho,
                self.type_chirho(ft_mult_chirho)?,
                self.type_chirho(ft_arg_chirho)?,
                self.type_chirho(ft_res_chirho)?,
            )),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let VarBndrChirho {
                    var_chirho,
                    flag_chirho,
                } = binder_chirho;
                let kind_chirho = self.type_chirho(var_chirho.kind_chirho())?;
                let new_chirho = var_chirho.set_kind_chirho(kind_chirho);
                let mut inside_chirho = self.clone();
                inside_chirho.avoid_chirho.remove_chirho(var_chirho);
                inside_chirho
                    .renamed_chirho
                    .insert_chirho(var_chirho, new_chirho);
                Some(mk_for_all_ty_chirho(
                    VarBndrChirho::new_chirho(new_chirho, flag_chirho),
                    inside_chirho.type_chirho(body_chirho)?,
                ))
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let checked_chirho: Option<Vec<_>> = arguments_chirho
                    .iter()
                    .map(|argument_chirho| self.type_chirho(*argument_chirho))
                    .collect();
                match checked_chirho {
                    Some(arguments_chirho) => {
                        Some(ty_con_app_chirho(con_chirho, &arguments_chirho))
                    }
                    None => self.type_chirho(core_view_chirho(type_chirho)?),
                }
            }
        }
    }
}
