// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which inert constraints a new equality makes work again: `kickOutRewritableLHS` of
//! `compiler/GHC/Tc/Solver/InertSet.hs`, after its Note [The KickOut Criteria].
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use super::inert_set_chirho::InertCansChirho;
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtFlavourChirho, CtFlavourRoleChirho, DictCtChirho, EqCtChirho, IrredCtChirho,
    eq_can_rewrite_chirho, eq_can_rewrite_fr_chirho,
};
use crate::checker_chirho::things_chirho::{CanEqLhsChirho, EqRelChirho, pred_type_eq_rel_chirho};
use crate::checker_chirho::types_chirho::{
    TyVarSetChirho, TypeChirho, TypeNodeChirho, eq_type_chirho, get_ty_var_maybe_chirho,
    tc_eq_ty_con_apps_chirho,
};
use crate::checker_chirho::utils_chirho::{
    any_rewritable_ty_fam_app_chirho, any_rewritable_ty_var_chirho,
};

/// `KickOutSpec`: what is new.
#[derive(Clone, Copy)]
pub enum KickOutSpecChirho<'a> {
    /// These variables have been unified.
    KoAfterUnifyChirho(&'a TyVarSetChirho),
    /// An equality with this left side is added.
    KoAfterAddingChirho(CanEqLhsChirho),
}

struct KickOutChirho<'a> {
    spec_chirho: KickOutSpecChirho<'a>,
    new_fr_chirho: CtFlavourRoleChirho,
}

impl KickOutChirho<'_> {
    fn may_rewrite_chirho(&self, old_chirho: CtFlavourRoleChirho) -> bool {
        eq_can_rewrite_fr_chirho(self.new_fr_chirho, old_chirho)
    }

    /// `fr_can_rewrite_ty`; `only_under_family` is `LookOnlyUnderFamApps`.
    fn can_rewrite_ty_chirho(
        &self,
        only_under_family_chirho: bool,
        role_chirho: EqRelChirho,
        ty_chirho: TypeChirho,
    ) -> bool {
        let new_role_chirho = self.new_fr_chirho.1;
        let place_counts_chirho = |under_family_chirho: bool, old_role_chirho: EqRelChirho| {
            (!only_under_family_chirho || under_family_chirho)
                && eq_can_rewrite_chirho(new_role_chirho, old_role_chirho)
        };
        match self.spec_chirho {
            KickOutSpecChirho::KoAfterUnifyChirho(vars_chirho) => any_rewritable_ty_var_chirho(
                role_chirho,
                &mut |under_family_chirho, old_role_chirho, var_chirho| {
                    place_counts_chirho(under_family_chirho, old_role_chirho)
                        && vars_chirho.contains_chirho(var_chirho)
                },
                ty_chirho,
            ),
            KickOutSpecChirho::KoAfterAddingChirho(CanEqLhsChirho::TyVarLhsChirho(
                new_var_chirho,
            )) => any_rewritable_ty_var_chirho(
                role_chirho,
                &mut |under_family_chirho, old_role_chirho, var_chirho| {
                    place_counts_chirho(under_family_chirho, old_role_chirho)
                        && new_var_chirho == var_chirho
                },
                ty_chirho,
            ),
            KickOutSpecChirho::KoAfterAddingChirho(CanEqLhsChirho::TyFamLhsChirho(
                new_con_chirho,
                new_args_chirho,
            )) => any_rewritable_ty_fam_app_chirho(
                role_chirho,
                &mut |under_family_chirho, old_role_chirho, con_chirho, args_chirho| {
                    place_counts_chirho(under_family_chirho, old_role_chirho)
                        && tc_eq_ty_con_apps_chirho(
                            (new_con_chirho, new_args_chirho),
                            (con_chirho, args_chirho),
                        )
                },
                ty_chirho,
            ),
        }
    }

    /// `kick_out_dict`.
    fn takes_dict_chirho(&self, dict_chirho: &DictCtChirho) -> bool {
        self.may_rewrite_chirho((
            dict_chirho.di_ev_chirho.flavour_chirho(),
            EqRelChirho::NomEqChirho,
        )) && dict_chirho.di_tys_chirho.iter().any(|ty_chirho| {
            self.can_rewrite_ty_chirho(false, EqRelChirho::NomEqChirho, *ty_chirho)
        })
    }

    /// `kick_out_irred`.
    fn takes_irred_chirho(&self, irred_chirho: &IrredCtChirho) -> bool {
        let pred_chirho = irred_chirho.ir_ev_chirho.pred_chirho();
        let rel_chirho = pred_type_eq_rel_chirho(pred_chirho);
        self.may_rewrite_chirho((irred_chirho.ir_ev_chirho.flavour_chirho(), rel_chirho))
            && self.can_rewrite_ty_chirho(false, rel_chirho, pred_chirho)
    }

    /// `kick_out_eq`.
    fn takes_eq_chirho(&self, eq_chirho: &EqCtChirho) -> bool {
        let old_fr_chirho = eq_chirho.flavour_role_chirho();
        let rel_chirho = eq_chirho.eq_eq_rel_chirho;
        if !self.may_rewrite_chirho(old_fr_chirho) {
            return false;
        }
        if self.can_rewrite_ty_chirho(false, rel_chirho, eq_chirho.eq_lhs_chirho.type_chirho()) {
            return true;
        }
        let old_can_rewrite_new_chirho =
            eq_can_rewrite_fr_chirho(old_fr_chirho, self.new_fr_chirho);
        self.can_rewrite_ty_chirho(
            old_can_rewrite_new_chirho,
            rel_chirho,
            eq_chirho.eq_rhs_chirho,
        ) || (!old_can_rewrite_new_chirho
            && match rel_chirho {
                EqRelChirho::NomEqChirho => self.is_new_lhs_chirho(eq_chirho.eq_rhs_chirho),
                EqRelChirho::ReprEqChirho => self.head_is_new_lhs_chirho(eq_chirho.eq_rhs_chirho),
            })
    }

    /// `is_new_lhs`.
    fn is_new_lhs_chirho(&self, ty_chirho: TypeChirho) -> bool {
        match self.spec_chirho {
            KickOutSpecChirho::KoAfterUnifyChirho(vars_chirho) => {
                get_ty_var_maybe_chirho(ty_chirho)
                    .is_some_and(|var_chirho| vars_chirho.contains_chirho(var_chirho))
            }
            KickOutSpecChirho::KoAfterAddingChirho(lhs_chirho) => {
                eq_type_chirho(ty_chirho, lhs_chirho.type_chirho())
            }
        }
    }

    /// `head_is_new_lhs`.
    fn head_is_new_lhs_chirho(&self, ty_chirho: TypeChirho) -> bool {
        match (ty_chirho.node_chirho(), self.spec_chirho) {
            (TypeNodeChirho::AppTyChirho(function_chirho, _), spec_chirho)
                if !matches!(
                    spec_chirho,
                    KickOutSpecChirho::KoAfterAddingChirho(CanEqLhsChirho::TyFamLhsChirho(..))
                ) =>
            {
                self.head_is_new_lhs_chirho(function_chirho)
            }
            (
                TypeNodeChirho::TyVarTyChirho(var_chirho),
                KickOutSpecChirho::KoAfterUnifyChirho(vars_chirho),
            ) => vars_chirho.contains_chirho(var_chirho),
            (
                TypeNodeChirho::TyVarTyChirho(var_chirho),
                KickOutSpecChirho::KoAfterAddingChirho(CanEqLhsChirho::TyVarLhsChirho(
                    new_var_chirho,
                )),
            ) => var_chirho == new_var_chirho,
            (
                TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho),
                KickOutSpecChirho::KoAfterAddingChirho(CanEqLhsChirho::TyFamLhsChirho(
                    new_con_chirho,
                    new_args_chirho,
                )),
            ) => tc_eq_ty_con_apps_chirho(
                (new_con_chirho, new_args_chirho),
                (con_chirho, args_chirho),
            ),
            _ => false,
        }
    }
}

/// What of a shared list is kicked out. A list that keeps everything stays shared.
fn take_from_chirho<T: Clone>(
    list_chirho: &mut Rc<Vec<T>>,
    wanted_chirho: impl Fn(&T) -> bool,
) -> Vec<T> {
    if !list_chirho.iter().any(&wanted_chirho) {
        return Vec::new();
    }
    let (taken_chirho, kept_chirho) = list_chirho.iter().cloned().partition(wanted_chirho);
    *list_chirho = Rc::new(kept_chirho);
    taken_chirho
}

impl InertCansChirho {
    /// `kickOutRewritableLHS`: takes out what the new equality, of flavour and role `new_fr`,
    /// may rewrite.
    pub fn kick_out_rewritable_chirho(
        &mut self,
        spec_chirho: KickOutSpecChirho<'_>,
        new_fr_chirho: CtFlavourRoleChirho,
    ) -> Vec<CtChirho> {
        let kick_chirho = KickOutChirho {
            spec_chirho,
            new_fr_chirho,
        };
        let dicts_chirho = self
            .inert_dicts_chirho
            .take_if_chirho(|dict_chirho| kick_chirho.takes_dict_chirho(dict_chirho));
        let irreds_chirho = take_from_chirho(&mut self.inert_irreds_chirho, |irred_chirho| {
            kick_chirho.takes_irred_chirho(irred_chirho)
        });
        let instances_chirho = if kick_chirho
            .may_rewrite_chirho((CtFlavourChirho::GivenChirho, EqRelChirho::NomEqChirho))
        {
            take_from_chirho(&mut self.inert_qcis_chirho, |instance_chirho| {
                kick_chirho.can_rewrite_ty_chirho(
                    false,
                    EqRelChirho::NomEqChirho,
                    instance_chirho.qci_ev_chirho.pred_chirho(),
                )
            })
        } else {
            Vec::new()
        };
        let ty_eqs_chirho =
            self.take_ty_eqs_chirho(|eq_chirho| kick_chirho.takes_eq_chirho(eq_chirho));
        let fun_eqs_chirho =
            self.take_fun_eqs_chirho(|eq_chirho| kick_chirho.takes_eq_chirho(eq_chirho));
        dicts_chirho
            .into_iter()
            .map(CtChirho::CDictCanChirho)
            .chain(irreds_chirho.into_iter().map(CtChirho::CIrredCanChirho))
            .chain(instances_chirho.into_iter().map(|instance_chirho| {
                CtChirho::CNonCanonicalChirho(instance_chirho.qci_ev_chirho)
            }))
            .chain(
                ty_eqs_chirho
                    .into_iter()
                    .chain(fun_eqs_chirho)
                    .map(CtChirho::CEqCanChirho),
            )
            .collect()
    }

    /// `partitionInertEqs`.
    pub fn take_ty_eqs_chirho(
        &mut self,
        wanted_chirho: impl Fn(&EqCtChirho) -> bool,
    ) -> Vec<EqCtChirho> {
        let vars_chirho: Vec<_> = self
            .inert_eqs_chirho
            .iter_chirho()
            .filter(|(_, own_chirho)| own_chirho.iter().any(&wanted_chirho))
            .map(|(var_chirho, _)| var_chirho)
            .collect();
        if vars_chirho.is_empty() {
            return Vec::new();
        }
        let eqs_chirho = Rc::make_mut(&mut self.inert_eqs_chirho);
        let mut taken_chirho = Vec::new();
        for var_chirho in vars_chirho {
            let own_chirho = eqs_chirho.remove_chirho(var_chirho).unwrap_or_default();
            let (mut out_chirho, kept_chirho): (Vec<_>, Vec<_>) =
                own_chirho.into_iter().partition(&wanted_chirho);
            taken_chirho.append(&mut out_chirho);
            if !kept_chirho.is_empty() {
                eqs_chirho.insert_chirho(var_chirho, kept_chirho);
            }
        }
        taken_chirho
    }

    /// `partitionFunEqs`.
    fn take_fun_eqs_chirho(
        &mut self,
        wanted_chirho: impl Fn(&EqCtChirho) -> bool,
    ) -> Vec<EqCtChirho> {
        if !self.fun_eqs_chirho().any(&wanted_chirho) {
            return Vec::new();
        }
        let mut taken_chirho = Vec::new();
        self.inert_funeqs_chirho.change_each_chirho(|own_chirho| {
            let (mut out_chirho, kept_chirho): (Vec<_>, Vec<_>) =
                own_chirho.iter().cloned().partition(&wanted_chirho);
            taken_chirho.append(&mut out_chirho);
            (!kept_chirho.is_empty()).then_some(kept_chirho)
        });
        taken_chirho
    }
}
