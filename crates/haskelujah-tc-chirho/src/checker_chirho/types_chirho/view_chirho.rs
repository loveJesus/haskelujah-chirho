// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Looking through type synonyms, and mapping over types: `coreView`, `expandTypeSynonyms`
//! and `TyCoMapper` of `compiler/GHC/Core/Type.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::fvs_chirho::{shallow_ty_co_vars_of_types_chirho, ty_co_vars_of_type_chirho};
use super::rep_chirho::{
    TypeChirho, TypeFlagsChirho, TypeNodeChirho, mk_for_all_ty_chirho, mk_fun_ty_chirho,
    ty_con_app_chirho,
};
use super::sets_chirho::TyVarEnvChirho;
use super::subst_chirho::SubstChirho;
use super::var_chirho::{ForAllTyBinderChirho, TyVarChirho};
use super::{mk_app_ty_chirho, mk_app_tys_chirho, mk_ty_con_app_chirho};
use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho};

/// `coreView`: one type synonym at the head replaced by what it stands for.
pub fn core_view_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
            expand_syn_ty_con_app_maybe_chirho(con_chirho, arguments_chirho)
        }
        _ => None,
    }
}

/// `coreFullView`: no type synonym at the head.
pub fn core_full_view_chirho(mut type_chirho: TypeChirho) -> TypeChirho {
    while let Some(next_chirho) = core_view_chirho(type_chirho) {
        type_chirho = next_chirho;
    }
    type_chirho
}

/// `rewriterView`: looks only through the synonyms that hide something from a solver, a
/// type family or an argument that is dropped.
pub fn rewriter_view_chirho(type_chirho: TypeChirho) -> Option<TypeChirho> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho)
            if con_chirho.is_type_synonym_ty_con_chirho()
                && (con_chirho.is_forgetful_syn_ty_con_chirho()
                    || !con_chirho.is_fam_free_ty_con_chirho()) =>
        {
            expand_syn_ty_con_app_maybe_chirho(con_chirho, arguments_chirho)
        }
        _ => None,
    }
}

/// `expandSynTyConApp_maybe`: nothing for a synonym short of arguments.
pub fn expand_syn_ty_con_app_maybe_chirho(
    con_chirho: TyConChirho,
    arguments_chirho: &[TypeChirho],
) -> Option<TypeChirho> {
    let (vars_chirho, rhs_chirho) = con_chirho.syn_ty_con_defn_maybe_chirho()?;
    if arguments_chirho.len() < vars_chirho.len() {
        return None;
    }
    let (own_chirho, rest_chirho) = arguments_chirho.split_at(vars_chirho.len());
    let expanded_chirho = if vars_chirho.is_empty() {
        rhs_chirho
    } else {
        SubstChirho::new_chirho(
            shallow_ty_co_vars_of_types_chirho(own_chirho.iter().copied()),
            vars_chirho
                .iter()
                .copied()
                .zip(own_chirho.iter().copied())
                .collect(),
        )
        .subst_ty_chirho(rhs_chirho)
    };
    Some(mk_app_tys_chirho(expanded_chirho, rest_chirho))
}

/// `expandTypeSynonyms`: no type synonym anywhere, except in the kinds of free variables.
pub fn expand_type_synonyms_chirho(type_chirho: TypeChirho) -> TypeChirho {
    fn walk_chirho(subst_chirho: &SubstChirho, type_chirho: TypeChirho) -> TypeChirho {
        if !type_chirho.has_any_chirho(TypeFlagsChirho::SYNONYM_CHIRHO) {
            return subst_chirho.subst_ty_unchecked_chirho(type_chirho);
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let arguments_chirho: Vec<_> = arguments_chirho
                    .iter()
                    .map(|argument_chirho| walk_chirho(subst_chirho, *argument_chirho))
                    .collect();
                match con_chirho.syn_ty_con_defn_maybe_chirho() {
                    Some((vars_chirho, rhs_chirho))
                        if arguments_chirho.len() >= vars_chirho.len() =>
                    {
                        let (own_chirho, rest_chirho) =
                            arguments_chirho.split_at(vars_chirho.len());
                        let inside_chirho = SubstChirho {
                            in_scope_chirho: subst_chirho.in_scope_chirho.clone(),
                            tv_env_chirho: vars_chirho
                                .iter()
                                .copied()
                                .zip(own_chirho.iter().copied())
                                .collect(),
                        };
                        mk_app_tys_chirho(walk_chirho(&inside_chirho, rhs_chirho), rest_chirho)
                    }
                    _ => ty_con_app_chirho(con_chirho, &arguments_chirho),
                }
            }
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => mk_app_ty_chirho(
                walk_chirho(subst_chirho, function_chirho),
                walk_chirho(subst_chirho, argument_chirho),
            ),
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => mk_fun_ty_chirho(
                ft_af_chirho,
                walk_chirho(subst_chirho, ft_mult_chirho),
                walk_chirho(subst_chirho, ft_arg_chirho),
                walk_chirho(subst_chirho, ft_res_chirho),
            ),
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let mut inside_chirho = subst_chirho.clone();
                let var_chirho = inside_chirho
                    .subst_ty_var_bndr_using_chirho(binder_chirho.var_chirho, walk_chirho);
                mk_for_all_ty_chirho(
                    binder_chirho.with_var_chirho(var_chirho),
                    walk_chirho(&inside_chirho, body_chirho),
                )
            }
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                subst_chirho.subst_ty_var_chirho(var_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => type_chirho,
        }
    }
    if !type_chirho.has_any_chirho(TypeFlagsChirho::SYNONYM_CHIRHO) {
        return type_chirho;
    }
    let start_chirho = SubstChirho {
        in_scope_chirho: ty_co_vars_of_type_chirho(type_chirho).into(),
        tv_env_chirho: TyVarEnvChirho::default(),
    };
    walk_chirho(&start_chirho, type_chirho)
}

/// `isTyConKeyApp_maybe`.
pub fn is_ty_con_key_app_maybe_chirho(
    key_chirho: TyConKeyChirho,
    type_chirho: TypeChirho,
) -> Option<&'static [TypeChirho]> {
    match core_full_view_chirho(type_chirho).node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho)
            if con_chirho.has_key_chirho(key_chirho) =>
        {
            Some(arguments_chirho)
        }
        _ => None,
    }
}

/// `isNullaryTyConKeyApp`.
pub fn is_nullary_ty_con_key_app_chirho(
    key_chirho: TyConKeyChirho,
    type_chirho: TypeChirho,
) -> bool {
    is_ty_con_key_app_maybe_chirho(key_chirho, type_chirho).is_some()
}

/// `TyCoMapper`: what to do at the variables, binders and type constructors of a type.
/// Zonking is one. The mapper keeps its environment itself.
pub trait TyCoMapperChirho {
    /// `tcm_tyvar`.
    fn ty_var_chirho(&mut self, var_chirho: TyVarChirho) -> TypeChirho;

    /// `tcm_tycobinder`: goes under a binder and gives the variable it binds there.
    fn enter_chirho(&mut self, binder_chirho: ForAllTyBinderChirho) -> TyVarChirho;

    /// The end of the binder's scope.
    fn leave_chirho(&mut self, binder_chirho: ForAllTyBinderChirho);

    /// `tcm_tycon`.
    fn ty_con_chirho(&mut self, con_chirho: TyConChirho) -> TyConChirho {
        con_chirho
    }

    /// Whether the type would come out as it is. Tells by its flags.
    fn skips_chirho(&self, _type_chirho: TypeChirho) -> bool {
        false
    }

    /// `mapTyCoX`.
    fn map_type_chirho(&mut self, type_chirho: TypeChirho) -> TypeChirho {
        if self.skips_chirho(type_chirho) {
            return type_chirho;
        }
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => self.ty_var_chirho(var_chirho),
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => mk_app_ty_chirho(
                self.map_type_chirho(function_chirho),
                self.map_type_chirho(argument_chirho),
            ),
            TypeNodeChirho::LitTyChirho(_) => type_chirho,
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => mk_fun_ty_chirho(
                ft_af_chirho,
                self.map_type_chirho(ft_mult_chirho),
                self.map_type_chirho(ft_arg_chirho),
                self.map_type_chirho(ft_res_chirho),
            ),
            TypeNodeChirho::TyConAppChirho(con_chirho, arguments_chirho) => {
                let con_chirho = self.ty_con_chirho(con_chirho);
                let arguments_chirho = self.map_types_chirho(arguments_chirho);
                mk_ty_con_app_chirho(con_chirho, &arguments_chirho)
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                let var_chirho = self.enter_chirho(binder_chirho);
                let body_chirho = self.map_type_chirho(body_chirho);
                self.leave_chirho(binder_chirho);
                mk_for_all_ty_chirho(binder_chirho.with_var_chirho(var_chirho), body_chirho)
            }
        }
    }

    fn map_types_chirho(&mut self, types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
        types_chirho
            .iter()
            .map(|type_chirho| self.map_type_chirho(*type_chirho))
            .collect()
    }
}
