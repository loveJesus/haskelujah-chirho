// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Whether something in a type can be rewritten by an equality of a role: `any_rewritable`
//! from `compiler/GHC/Tc/Utils/TcType.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_syntax_chirho::hs_chirho::RoleChirho;

use crate::checker_chirho::things_chirho::{CanEqLhsChirho, EqRelChirho, TyConChirho};
use crate::checker_chirho::types_chirho::{
    TyVarChirho, TypeChirho, TypeNodeChirho, expand_syn_ty_con_app_maybe_chirho,
    get_runtime_rep_chirho, tc_eq_ty_con_apps_chirho,
};

struct RewritableChirho<'a> {
    /// What to say to a free variable; the flag is whether it is under a type family.
    variable_chirho: &'a mut dyn FnMut(bool, EqRelChirho, TyVarChirho) -> bool,
    family_chirho: &'a mut dyn FnMut(bool, EqRelChirho, TyConChirho, &'static [TypeChirho]) -> bool,
    bound_chirho: Vec<TyVarChirho>,
}

impl RewritableChirho<'_> {
    fn go_chirho(
        &mut self,
        under_chirho: bool,
        rel_chirho: EqRelChirho,
        ty_chirho: TypeChirho,
    ) -> bool {
        match ty_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                !self.bound_chirho.contains(&var_chirho)
                    && (self.variable_chirho)(under_chirho, rel_chirho, var_chirho)
            }
            TypeNodeChirho::LitTyChirho(_) => false,
            TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
                self.go_chirho(under_chirho, rel_chirho, function_chirho)
                    || self.go_chirho(under_chirho, EqRelChirho::NomEqChirho, argument_chirho)
            }
            TypeNodeChirho::FunTyChirho {
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
                ..
            } => {
                self.go_chirho(
                    under_chirho,
                    EqRelChirho::NomEqChirho,
                    get_runtime_rep_chirho(ft_arg_chirho),
                ) || self.go_chirho(
                    under_chirho,
                    EqRelChirho::NomEqChirho,
                    get_runtime_rep_chirho(ft_res_chirho),
                ) || self.go_chirho(under_chirho, rel_chirho, ft_arg_chirho)
                    || self.go_chirho(under_chirho, rel_chirho, ft_res_chirho)
                    || self.go_chirho(under_chirho, EqRelChirho::NomEqChirho, ft_mult_chirho)
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                self.bound_chirho.push(binder_chirho.var_chirho);
                let found_chirho = self.go_chirho(under_chirho, rel_chirho, body_chirho);
                self.bound_chirho.pop();
                found_chirho
            }
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                self.go_ty_con_app_chirho(under_chirho, rel_chirho, con_chirho, args_chirho)
            }
        }
    }

    fn go_ty_con_app_chirho(
        &mut self,
        under_chirho: bool,
        rel_chirho: EqRelChirho,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
    ) -> bool {
        // A synonym may have a phantom argument that its expansion loses.
        if con_chirho.is_type_synonym_ty_con_chirho()
            && (rel_chirho == EqRelChirho::ReprEqChirho || !con_chirho.is_fam_free_ty_con_chirho())
            && let Some(expanded_chirho) =
                expand_syn_ty_con_app_maybe_chirho(con_chirho, args_chirho)
        {
            return self.go_chirho(under_chirho, rel_chirho, expanded_chirho);
        }
        let is_family_chirho = match rel_chirho {
            EqRelChirho::NomEqChirho => con_chirho.is_type_family_ty_con_chirho(),
            EqRelChirho::ReprEqChirho => con_chirho.is_family_ty_con_chirho(),
        };
        if is_family_chirho {
            let arity_chirho = con_chirho.ty_con_arity_chirho();
            return (self.family_chirho)(under_chirho, rel_chirho, con_chirho, args_chirho)
                || args_chirho
                    .iter()
                    .enumerate()
                    .any(|(index_chirho, arg_chirho)| {
                        self.go_chirho(
                            under_chirho || index_chirho < arity_chirho,
                            EqRelChirho::NomEqChirho,
                            *arg_chirho,
                        )
                    });
        }
        match rel_chirho {
            EqRelChirho::NomEqChirho => args_chirho.iter().any(|arg_chirho| {
                self.go_chirho(under_chirho, EqRelChirho::NomEqChirho, *arg_chirho)
            }),
            EqRelChirho::ReprEqChirho => args_chirho
                .iter()
                .zip(con_chirho.ty_con_roles_x_chirho(RoleChirho::RepresentationalChirho))
                .any(|(arg_chirho, role_chirho)| match role_chirho {
                    RoleChirho::NominalChirho => {
                        self.go_chirho(under_chirho, EqRelChirho::NomEqChirho, *arg_chirho)
                    }
                    RoleChirho::RepresentationalChirho => {
                        self.go_chirho(under_chirho, EqRelChirho::ReprEqChirho, *arg_chirho)
                    }
                    RoleChirho::PhantomChirho => false,
                }),
        }
    }
}

/// `anyRewritableTyVar`.
pub fn any_rewritable_ty_var_chirho(
    rel_chirho: EqRelChirho,
    wanted_chirho: &mut dyn FnMut(bool, EqRelChirho, TyVarChirho) -> bool,
    ty_chirho: TypeChirho,
) -> bool {
    RewritableChirho {
        variable_chirho: wanted_chirho,
        family_chirho: &mut |_, _, _, _| false,
        bound_chirho: Vec::new(),
    }
    .go_chirho(false, rel_chirho, ty_chirho)
}

/// `anyRewritableTyFamApp`.
pub fn any_rewritable_ty_fam_app_chirho(
    rel_chirho: EqRelChirho,
    wanted_chirho: &mut dyn FnMut(bool, EqRelChirho, TyConChirho, &'static [TypeChirho]) -> bool,
    ty_chirho: TypeChirho,
) -> bool {
    RewritableChirho {
        variable_chirho: &mut |_, _, _| false,
        family_chirho: wanted_chirho,
        bound_chirho: Vec::new(),
    }
    .go_chirho(false, rel_chirho, ty_chirho)
}

/// Whether the left side occurs where an equality of the relation could rewrite it.
pub fn any_rewritable_can_eq_lhs_chirho(
    rel_chirho: EqRelChirho,
    wanted_chirho: &mut dyn FnMut(bool, EqRelChirho) -> bool,
    lhs_chirho: CanEqLhsChirho,
    ty_chirho: TypeChirho,
) -> bool {
    match lhs_chirho {
        CanEqLhsChirho::TyVarLhsChirho(var_chirho) => any_rewritable_ty_var_chirho(
            rel_chirho,
            &mut |under_chirho, rel_chirho, other_chirho| {
                other_chirho == var_chirho && wanted_chirho(under_chirho, rel_chirho)
            },
            ty_chirho,
        ),
        CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
            any_rewritable_ty_fam_app_chirho(
                rel_chirho,
                &mut |under_chirho, rel_chirho, other_chirho, other_args_chirho| {
                    tc_eq_ty_con_apps_chirho(
                        (other_chirho, other_args_chirho),
                        (con_chirho, args_chirho),
                    ) && wanted_chirho(under_chirho, rel_chirho)
                },
                ty_chirho,
            )
        }
    }
}
