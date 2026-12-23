// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What a name can stand for: `compiler/GHC/Core/ConLike.hs` and
//! `compiler/GHC/Types/TyThing.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, SymbolChirho};

use super::axiom_chirho::CoAxiomChirho;
use super::data_con_chirho::{DataConChirho, EqSpecChirho, HsImplBangChirho};
use super::id_chirho::{IdChirho, IdDetailsChirho, RecSelParentChirho};
use super::names_chirho::FieldLabelChirho;
use super::pat_syn_chirho::PatSynChirho;
use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, PredTypeChirho, ScaledChirho, TyVarChirho, TypeChirho,
    binder_vars_chirho, mk_ty_con_app_chirho, ty_var_spec_to_binders_chirho,
};

/// `ConLike`: what a constructor pattern can name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConLikeChirho {
    RealDataConChirho(DataConChirho),
    PatSynConChirho(PatSynChirho),
}

/// `conLikeFullSig`.
pub struct ConLikeSigChirho {
    pub univ_ty_vars_chirho: Vec<TyVarChirho>,
    pub ex_ty_vars_chirho: Vec<TyVarChirho>,
    pub eq_spec_chirho: Vec<EqSpecChirho>,
    /// What a match gives.
    pub prov_theta_chirho: Vec<PredTypeChirho>,
    /// What a match needs; nothing for a data constructor.
    pub req_theta_chirho: Vec<PredTypeChirho>,
    pub arg_tys_chirho: Vec<ScaledChirho>,
    pub res_ty_chirho: TypeChirho,
}

impl ConLikeChirho {
    pub fn name_chirho(self) -> NameChirho {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.name_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.name_chirho(),
        }
    }

    pub fn is_vanilla_chirho(self) -> bool {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.is_vanilla_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.is_vanilla_chirho(),
        }
    }

    pub fn arity_chirho(self) -> usize {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.source_arity_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.arity_chirho(),
        }
    }

    pub fn vis_arity_chirho(self) -> usize {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.vis_arity_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.arity_chirho(),
        }
    }

    pub fn is_infix_chirho(self) -> bool {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.is_infix_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.is_infix_chirho(),
        }
    }

    pub fn field_labels_chirho(self) -> &'static [FieldLabelChirho] {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.field_labels_chirho(),
            Self::PatSynConChirho(pat_chirho) => pat_chirho.field_labels_chirho(),
        }
    }

    /// `conLikeFieldType`, nothing if it has no such field.
    pub fn field_type_maybe_chirho(self, label_chirho: SymbolChirho) -> Option<TypeChirho> {
        match self {
            Self::RealDataConChirho(con_chirho) => {
                Some(con_chirho.field_type_maybe_chirho(label_chirho)?.1)
            }
            Self::PatSynConChirho(pat_chirho) => pat_chirho.field_type_maybe_chirho(label_chirho),
        }
    }

    /// `conLikeInstOrigArgTys`.
    pub fn inst_orig_arg_tys_chirho(self, types_chirho: &[TypeChirho]) -> Vec<ScaledChirho> {
        match self {
            Self::RealDataConChirho(con_chirho) => {
                con_chirho.inst_orig_arg_tys_chirho(types_chirho)
            }
            Self::PatSynConChirho(pat_chirho) => pat_chirho
                .inst_arg_tys_chirho(types_chirho)
                .into_iter()
                .map(ScaledChirho::unrestricted_chirho)
                .collect(),
        }
    }

    pub fn user_ty_var_binders_chirho(self) -> Vec<ForAllTyBinderChirho> {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.user_ty_var_binders_chirho().to_vec(),
            Self::PatSynConChirho(pat_chirho) => {
                let signature_chirho = pat_chirho.signature_chirho();
                ty_var_spec_to_binders_chirho(
                    &[
                        &signature_chirho.univ_ty_vars_chirho[..],
                        &signature_chirho.ex_ty_vars_chirho[..],
                    ]
                    .concat(),
                )
            }
        }
    }

    pub fn ex_ty_vars_chirho(self) -> Vec<TyVarChirho> {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.ex_ty_vars_chirho().to_vec(),
            Self::PatSynConChirho(pat_chirho) => {
                binder_vars_chirho(&pat_chirho.signature_chirho().ex_ty_vars_chirho)
            }
        }
    }

    pub fn stupid_theta_chirho(self) -> &'static [PredTypeChirho] {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.stupid_theta_chirho(),
            Self::PatSynConChirho(_) => &[],
        }
    }

    /// `conLikeHasBuilder`: it can be an expression.
    pub fn has_builder_chirho(self) -> bool {
        match self {
            Self::RealDataConChirho(_) => true,
            Self::PatSynConChirho(pat_chirho) => pat_chirho.builder_chirho().is_some(),
        }
    }

    pub fn impl_bangs_chirho(self) -> Vec<HsImplBangChirho> {
        match self {
            Self::RealDataConChirho(con_chirho) => con_chirho.impl_bangs_chirho().to_vec(),
            Self::PatSynConChirho(pat_chirho) => {
                vec![HsImplBangChirho::HsLazyChirho; pat_chirho.arity_chirho()]
            }
        }
    }

    /// `conLikeResTy`: the type it matches, at the types of its universal variables.
    pub fn res_ty_chirho(self, types_chirho: &[TypeChirho]) -> TypeChirho {
        match self {
            Self::RealDataConChirho(con_chirho) => {
                mk_ty_con_app_chirho(con_chirho.ty_con_chirho(), types_chirho)
            }
            Self::PatSynConChirho(pat_chirho) => pat_chirho.inst_res_ty_chirho(types_chirho),
        }
    }

    /// `conLikeFullSig`.
    pub fn full_sig_chirho(self) -> ConLikeSigChirho {
        match self {
            Self::RealDataConChirho(con_chirho) => ConLikeSigChirho {
                univ_ty_vars_chirho: con_chirho.univ_ty_vars_chirho().to_vec(),
                ex_ty_vars_chirho: con_chirho.ex_ty_vars_chirho().to_vec(),
                eq_spec_chirho: con_chirho.eq_spec_chirho().to_vec(),
                prov_theta_chirho: con_chirho.other_theta_chirho().to_vec(),
                req_theta_chirho: Vec::new(),
                arg_tys_chirho: con_chirho.orig_arg_tys_chirho().to_vec(),
                res_ty_chirho: con_chirho.orig_res_ty_chirho(),
            },
            Self::PatSynConChirho(pat_chirho) => {
                let signature_chirho = pat_chirho.signature_chirho();
                ConLikeSigChirho {
                    univ_ty_vars_chirho: binder_vars_chirho(&signature_chirho.univ_ty_vars_chirho),
                    ex_ty_vars_chirho: binder_vars_chirho(&signature_chirho.ex_ty_vars_chirho),
                    eq_spec_chirho: Vec::new(),
                    prov_theta_chirho: signature_chirho.prov_theta_chirho.clone(),
                    req_theta_chirho: signature_chirho.req_theta_chirho.clone(),
                    arg_tys_chirho: pat_chirho.scaled_args_chirho(),
                    res_ty_chirho: signature_chirho.result_ty_chirho,
                }
            }
        }
    }
}

impl fmt::Debug for ConLikeChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}

/// `TyThing`: what a global name stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TyThingChirho {
    AnIdChirho(IdChirho),
    AConLikeChirho(ConLikeChirho),
    ATyConChirho(TyConChirho),
    ACoAxiomChirho(CoAxiomChirho),
}

impl TyThingChirho {
    pub fn name_chirho(self) -> NameChirho {
        match self {
            Self::AnIdChirho(id_chirho) => id_chirho.name_chirho(),
            Self::AConLikeChirho(con_chirho) => con_chirho.name_chirho(),
            Self::ATyConChirho(con_chirho) => con_chirho.name_chirho(),
            Self::ACoAxiomChirho(axiom_chirho) => axiom_chirho.name_chirho(),
        }
    }

    /// `tyThingCategory`.
    pub fn category_chirho(self) -> &'static str {
        match self {
            Self::AnIdChirho(_) => "identifier",
            Self::AConLikeChirho(ConLikeChirho::RealDataConChirho(_)) => "data constructor",
            Self::AConLikeChirho(ConLikeChirho::PatSynConChirho(_)) => "pattern synonym",
            Self::ATyConChirho(con_chirho) if con_chirho.is_class_ty_con_chirho() => "class",
            Self::ATyConChirho(_) => "type constructor",
            Self::ACoAxiomChirho(_) => "coercion axiom",
        }
    }

    /// `implicitTyThings`: what comes with it without a declaration of its own.
    pub fn implicit_chirho(self) -> Vec<Self> {
        match self {
            Self::AnIdChirho(_) | Self::ACoAxiomChirho(_) => Vec::new(),
            Self::AConLikeChirho(ConLikeChirho::PatSynConChirho(_)) => Vec::new(),
            Self::AConLikeChirho(ConLikeChirho::RealDataConChirho(con_chirho)) => {
                data_con_implicit_chirho(con_chirho)
            }
            Self::ATyConChirho(con_chirho) => ty_con_implicit_chirho(con_chirho),
        }
    }

    /// `tyThingParent_maybe`: the declaration it comes with.
    pub fn parent_chirho(self) -> Option<Self> {
        match self {
            Self::AConLikeChirho(ConLikeChirho::RealDataConChirho(con_chirho)) => {
                Some(Self::ATyConChirho(con_chirho.ty_con_chirho()))
            }
            Self::AConLikeChirho(ConLikeChirho::PatSynConChirho(_)) | Self::ACoAxiomChirho(_) => {
                None
            }
            Self::ATyConChirho(con_chirho) => con_chirho
                .promoted_data_con_maybe_chirho()
                .filter(|con_chirho| con_chirho.is_type_data_con_chirho())
                .map(DataConChirho::ty_con_chirho)
                .or_else(|| con_chirho.ty_con_assoc_maybe_chirho())
                .map(Self::ATyConChirho),
            Self::AnIdChirho(id_chirho) => match id_chirho.details_chirho() {
                IdDetailsChirho::RecSelIdChirho {
                    sel_tycon_chirho, ..
                } => Some(match sel_tycon_chirho {
                    RecSelParentChirho::RecSelDataChirho(con_chirho) => {
                        Self::ATyConChirho(con_chirho)
                    }
                    RecSelParentChirho::RecSelPatSynChirho(pat_chirho) => {
                        Self::AConLikeChirho(ConLikeChirho::PatSynConChirho(pat_chirho))
                    }
                }),
                IdDetailsChirho::ClassOpIdChirho(class_chirho) => {
                    Some(Self::ATyConChirho(class_chirho.class_ty_con_chirho()))
                }
                _ => None,
            },
        }
    }
}

/// `implicitTyConThings`.
fn ty_con_implicit_chirho(con_chirho: TyConChirho) -> Vec<TyThingChirho> {
    let mut things_chirho = Vec::new();
    if let Some(class_chirho) = con_chirho.ty_con_class_maybe_chirho() {
        things_chirho.extend(
            class_chirho
                .class_ats_chirho()
                .into_iter()
                .map(TyThingChirho::ATyConChirho),
        );
        things_chirho.extend(
            class_chirho
                .class_all_sel_ids_chirho()
                .map(TyThingChirho::AnIdChirho),
        );
    }
    things_chirho.extend(
        con_chirho
            .new_ty_con_co_maybe_chirho()
            .or_else(|| con_chirho.closed_syn_family_axiom_maybe_chirho())
            .map(TyThingChirho::ACoAxiomChirho),
    );
    let is_type_data_chirho = con_chirho.is_type_data_ty_con_chirho();
    for con_chirho in con_chirho.ty_con_data_cons_chirho() {
        if is_type_data_chirho {
            things_chirho.push(TyThingChirho::ATyConChirho(con_chirho.promoted_chirho()));
        } else {
            things_chirho.push(TyThingChirho::AConLikeChirho(
                ConLikeChirho::RealDataConChirho(*con_chirho),
            ));
            things_chirho.extend(data_con_implicit_chirho(*con_chirho));
        }
    }
    things_chirho
}

/// `dataConImplicitTyThings`.
fn data_con_implicit_chirho(con_chirho: DataConChirho) -> Vec<TyThingChirho> {
    std::iter::once(con_chirho.work_id_chirho())
        .chain(con_chirho.wrap_id_maybe_chirho())
        .map(TyThingChirho::AnIdChirho)
        .collect()
}
