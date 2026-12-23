// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The sizes of types that the termination conditions on instances compare: `PatersonSize`
//! of `compiler/GHC/Tc/Utils/TcType.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use super::builtin_chirho::TyConKeyChirho;
use super::class_chirho::ClassChirho;
use super::predicate_chirho::{
    PredChirho, classify_pred_type_chirho, is_equality_class_chirho, is_ip_class_chirho,
};
use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::types_chirho::{
    PatersonSizeChirho, PredTypeChirho, TyVarChirho, TypeChirho, TypeNodeChirho, core_view_chirho,
    filter_out_invisible_types_chirho,
};

/// `PatersonCondFailure`: why one type is not smaller than another.
#[derive(Clone, Debug)]
pub enum PatersonCondFailureChirho {
    /// These variables occur more often in it.
    PcfTyVarChirho(Vec<TyVarChirho>),
    PcfSizeChirho,
    PcfTyFamChirho(TyConChirho),
}

impl PatersonSizeChirho {
    /// `pSizeZero`.
    pub const ZERO_CHIRHO: Self = Self::of_size_chirho(0);
    /// `pSizeOne`.
    pub const ONE_CHIRHO: Self = Self::of_size_chirho(1);

    const fn of_size_chirho(ps_size_chirho: usize) -> Self {
        Self::PsVanillaChirho {
            ps_tvs_chirho: Vec::new(),
            ps_size_chirho,
        }
    }

    /// `ltPatersonSize`: nothing if this one is smaller.
    pub fn less_than_chirho(&self, other_chirho: &Self) -> Option<PatersonCondFailureChirho> {
        match (self, other_chirho) {
            (Self::PsTyFamChirho(con_chirho), _) | (_, Self::PsTyFamChirho(con_chirho)) => {
                Some(PatersonCondFailureChirho::PcfTyFamChirho(*con_chirho))
            }
            (
                Self::PsVanillaChirho {
                    ps_tvs_chirho: own_chirho,
                    ps_size_chirho: size_chirho,
                },
                Self::PsVanillaChirho {
                    ps_tvs_chirho: others_chirho,
                    ps_size_chirho: limit_chirho,
                },
            ) => {
                if size_chirho >= limit_chirho {
                    return Some(PatersonCondFailureChirho::PcfSizeChirho);
                }
                let mut left_chirho = others_chirho.clone();
                let mut bad_chirho = Vec::new();
                for var_chirho in own_chirho {
                    if let Some(place_chirho) = left_chirho
                        .iter()
                        .position(|other_chirho| other_chirho == var_chirho)
                    {
                        left_chirho.swap_remove(place_chirho);
                    } else if !bad_chirho.contains(var_chirho) {
                        bad_chirho.push(*var_chirho);
                    }
                }
                (!bad_chirho.is_empty())
                    .then_some(PatersonCondFailureChirho::PcfTyVarChirho(bad_chirho))
            }
        }
    }

    /// `addPSize`.
    fn add_chirho(&mut self, other_chirho: Self) {
        match (&mut *self, other_chirho) {
            (Self::PsTyFamChirho(_), _) => {}
            (_, family_chirho @ Self::PsTyFamChirho(_)) => *self = family_chirho,
            (
                Self::PsVanillaChirho {
                    ps_tvs_chirho,
                    ps_size_chirho,
                },
                Self::PsVanillaChirho {
                    ps_tvs_chirho: more_chirho,
                    ps_size_chirho: size_chirho,
                },
            ) => {
                ps_tvs_chirho.extend(more_chirho);
                *ps_size_chirho += size_chirho;
            }
        }
    }

    /// `pSizeType`.
    pub fn of_type_chirho(type_chirho: TypeChirho) -> Self {
        of_type_x_chirho(&mut Vec::new(), type_chirho)
    }

    /// `pSizeTypes`.
    pub fn of_types_chirho(types_chirho: &[TypeChirho]) -> Self {
        of_types_x_chirho(&mut Vec::new(), Self::ZERO_CHIRHO, types_chirho)
    }

    /// `pSizeHead`: of the head of an instance or of a constraint.
    pub fn of_head_chirho(pred_chirho: PredTypeChirho) -> Self {
        match classify_pred_type_chirho(pred_chirho) {
            PredChirho::ClassPredChirho(class_chirho, args_chirho) => {
                Self::of_class_pred_chirho(class_chirho, args_chirho)
            }
            _ => Self::of_type_chirho(pred_chirho),
        }
    }

    /// `pSizeClassPred`.
    pub fn of_class_pred_chirho(class_chirho: ClassChirho, args_chirho: &[TypeChirho]) -> Self {
        if is_terminating_class_chirho(class_chirho) {
            return Self::ZERO_CHIRHO;
        }
        of_types_x_chirho(
            &mut Vec::new(),
            Self::ONE_CHIRHO,
            &filter_out_invisible_types_chirho(class_chirho.class_ty_con_chirho(), args_chirho),
        )
    }

    /// `pSizeTyConApp`.
    pub fn of_ty_con_app_chirho(con_chirho: TyConChirho, args_chirho: &[TypeChirho]) -> Self {
        of_ty_con_app_x_chirho(&mut Vec::new(), con_chirho, args_chirho)
    }
}

/// `pSizeTypeX`. The variables bound on the way in are free nowhere.
fn of_type_x_chirho(
    bound_chirho: &mut Vec<TyVarChirho>,
    type_chirho: TypeChirho,
) -> PatersonSizeChirho {
    if let Some(view_chirho) = core_view_chirho(type_chirho) {
        return of_type_x_chirho(bound_chirho, view_chirho);
    }
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => {
            if bound_chirho.contains(&var_chirho) {
                PatersonSizeChirho::ONE_CHIRHO
            } else {
                PatersonSizeChirho::PsVanillaChirho {
                    ps_tvs_chirho: vec![var_chirho],
                    ps_size_chirho: 1,
                }
            }
        }
        TypeNodeChirho::LitTyChirho(_) => PatersonSizeChirho::ONE_CHIRHO,
        TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
            of_ty_con_app_x_chirho(bound_chirho, con_chirho, args_chirho)
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => of_types_x_chirho(
            bound_chirho,
            PatersonSizeChirho::ZERO_CHIRHO,
            &[function_chirho, argument_chirho],
        ),
        TypeNodeChirho::FunTyChirho {
            ft_mult_chirho,
            ft_arg_chirho,
            ft_res_chirho,
            ..
        } => of_types_x_chirho(
            bound_chirho,
            PatersonSizeChirho::ZERO_CHIRHO,
            &[ft_mult_chirho, ft_arg_chirho, ft_res_chirho],
        ),
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            let mut size_chirho = of_type_x_chirho(bound_chirho, binder_chirho.kind_chirho());
            bound_chirho.push(binder_chirho.var_chirho);
            size_chirho.add_chirho(of_type_x_chirho(bound_chirho, body_chirho));
            bound_chirho.pop();
            size_chirho
        }
    }
}

fn of_types_x_chirho(
    bound_chirho: &mut Vec<TyVarChirho>,
    mut size_chirho: PatersonSizeChirho,
    types_chirho: &[TypeChirho],
) -> PatersonSizeChirho {
    for type_chirho in types_chirho {
        size_chirho.add_chirho(of_type_x_chirho(bound_chirho, *type_chirho));
    }
    size_chirho
}

/// `pSizeTyConAppX` and `pSizeTyFamApp`.
fn of_ty_con_app_x_chirho(
    bound_chirho: &mut Vec<TyVarChirho>,
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> PatersonSizeChirho {
    if !con_chirho.is_type_family_ty_con_chirho() {
        return of_types_x_chirho(bound_chirho, PatersonSizeChirho::ONE_CHIRHO, args_chirho);
    }
    if is_stuck_type_family_chirho(con_chirho) {
        PatersonSizeChirho::ZERO_CHIRHO
    } else {
        PatersonSizeChirho::PsTyFamChirho(con_chirho)
    }
}

/// `isStuckTypeFamily`: it never reduces.
pub fn is_stuck_type_family_chirho(con_chirho: TyConChirho) -> bool {
    matches!(
        con_chirho.key_chirho(),
        Some(TyConKeyChirho::TypeErrorKeyChirho | TyConKeyChirho::AnyKeyChirho)
    )
}

/// `isTerminatingClass`: solving a constraint of it takes no instance.
pub fn is_terminating_class_chirho(class_chirho: ClassChirho) -> bool {
    is_ip_class_chirho(class_chirho)
        || is_equality_class_chirho(class_chirho)
        || matches!(
            class_chirho.class_ty_con_chirho().key_chirho(),
            Some(TyConKeyChirho::TypeableKeyChirho | TyConKeyChirho::UnsatisfiableKeyChirho)
        )
}
