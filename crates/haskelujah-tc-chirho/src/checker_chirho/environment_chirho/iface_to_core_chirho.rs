// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! A library's declarations as the checker's own things: `compiler/GHC/IfaceToCore.hs`.
//!
//! Only a declaration's own name is settled at once. Its kind, its constructors, a class's
//! body and every type are converted when somebody looks at them, so a declaration can
//! mention itself and others that mention it, and what a program does not use costs little.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::rc::Rc;

use haskelujah_bootlib_chirho::interfaces_chirho as iface_chirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BooleanFormulaChirho, CTypeChirho, INTERNAL_UNIT_CHIRHO, ModuleChirho, NameChirho,
    OccNameChirho, OverlapModeChirho, RoleChirho, SrcStrictnessChirho, SrcUnpackednessChirho,
    WarningTxtChirho, WiredThingChirho,
};
use iface_chirho::{
    IfaceAxBranchChirho, IfaceClassBodyChirho, IfaceClsInstChirho, IfaceConDeclChirho,
    IfaceConDeclsChirho, IfaceDeclChirho, IfaceFamInstChirho, IfaceFamTyConFlavChirho,
    IfaceIdDetailsChirho, IfaceTyConChirho, IfaceTyConParentChirho, IfaceWarningTxtChirho,
    NameIdChirho, StringIdChirho,
};

use super::fam_inst_env_chirho::FamInstChirho;
use super::global_chirho::{lookup_con_like_chirho, lookup_id_chirho};
use super::iface_types_chirho::{
    IfaceEnvChirho, binder_names_chirho, tc_iface_axiom_chirho, tc_iface_ty_con_chirho,
};
use super::inst_env_chirho::{ClsInstChirho, OverlapFlagChirho};
use super::library_chirho::{library_name_chirho, library_occ_name_chirho, library_symbol_chirho};
use super::rough_map_chirho::RoughMatchTcChirho;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::things_chirho::*;
use crate::checker_chirho::types_chirho::{ScaledChirho, SubstChirho};

/// `tcIfaceDecl`: what a top-level declaration declares. Its constructors, methods and
/// associated families are found in it.
pub(super) fn tc_iface_decl_chirho(decl_chirho: IfaceDeclChirho) -> TyThingChirho {
    tc_decl_chirho(None, IfaceEnvChirho::default(), decl_chirho)
}

/// `tc_iface_decl`. An associated family is declared with its class's variables in scope.
fn tc_decl_chirho(
    parent_chirho: Option<TyConChirho>,
    env_chirho: IfaceEnvChirho,
    decl_chirho: IfaceDeclChirho,
) -> TyThingChirho {
    match decl_chirho {
        IfaceDeclChirho::IfaceIdChirho {
            if_name_chirho,
            if_type_chirho,
            if_id_details_chirho,
        } => TyThingChirho::AnIdChirho(IdChirho::new_global_chirho(
            library_name_chirho(if_name_chirho),
            LazyChirho::new_chirho(move || tc_id_details_chirho(&if_id_details_chirho)),
            LazyChirho::new_chirho(move || env_chirho.type_chirho(&if_type_chirho)),
        )),
        IfaceDeclChirho::IfaceDataChirho { .. } => {
            TyThingChirho::ATyConChirho(tc_data_chirho(env_chirho, decl_chirho))
        }
        IfaceDeclChirho::IfaceSynonymChirho {
            if_name_chirho,
            if_roles_chirho,
            if_binders_chirho,
            if_res_kind_chirho,
            if_syn_rhs_chirho,
        } => {
            let names_chirho = binder_names_chirho(&if_binders_chirho);
            TyThingChirho::ATyConChirho(TyConChirho::new_synonym_chirho(
                library_name_chirho(if_name_chirho),
                env_chirho.signature_chirho(
                    if_binders_chirho,
                    if_res_kind_chirho,
                    &if_roles_chirho,
                ),
                move |con_chirho| {
                    let env_chirho = env_chirho.with_ty_con_chirho(&names_chirho, con_chirho);
                    if con_chirho.key_chirho().is_some_and(is_short_kind_chirho) {
                        // `mkTyConApp` would write the synonym for its own meaning.
                        env_chirho.type_as_written_chirho(&if_syn_rhs_chirho)
                    } else {
                        env_chirho.type_chirho(&if_syn_rhs_chirho)
                    }
                },
            ))
        }
        IfaceDeclChirho::IfaceFamilyChirho {
            if_name_chirho,
            if_res_var_chirho,
            if_binders_chirho,
            if_res_kind_chirho,
            if_fam_flav_chirho,
            if_fam_inj_chirho,
        } => TyThingChirho::ATyConChirho(TyConChirho::new_family_chirho(
            library_name_chirho(if_name_chirho),
            env_chirho.signature_chirho(if_binders_chirho, if_res_kind_chirho, &[]),
            if_res_var_chirho.map(internal_ty_var_name_chirho),
            tc_fam_flavour_chirho(&if_fam_flav_chirho),
            parent_chirho,
            match if_fam_inj_chirho {
                iface_chirho::InjectivityChirho::NotInjectiveChirho => {
                    InjectivityChirho::NotInjectiveChirho
                }
                iface_chirho::InjectivityChirho::InjectiveChirho(flags_chirho) => {
                    InjectivityChirho::InjectiveChirho(flags_chirho)
                }
            },
        )),
        IfaceDeclChirho::IfaceClassChirho {
            if_name_chirho,
            if_roles_chirho,
            if_binders_chirho,
            if_fds_chirho,
            if_body_chirho,
        } => {
            let names_chirho = binder_names_chirho(&if_binders_chirho);
            let body_env_chirho = env_chirho.clone();
            let body_names_chirho = names_chirho.clone();
            let class_chirho = ClassChirho::build_chirho(
                library_name_chirho(if_name_chirho),
                LazyChirho::new_chirho({
                    let mut env_chirho = env_chirho.clone();
                    move || {
                        (
                            env_chirho.bind_ty_con_binders_chirho(&if_binders_chirho),
                            tc_roles_chirho(&if_roles_chirho),
                        )
                    }
                }),
                move |class_chirho| {
                    let env_chirho = env_chirho
                        .with_ty_con_chirho(&names_chirho, class_chirho.class_ty_con_chirho());
                    let vars_chirho = |side_chirho: &[StringIdChirho]| {
                        side_chirho
                            .iter()
                            .map(|name_chirho| env_chirho.ty_var_chirho(*name_chirho))
                            .collect()
                    };
                    if_fds_chirho
                        .iter()
                        .map(|(from_chirho, to_chirho)| {
                            (vars_chirho(from_chirho), vars_chirho(to_chirho))
                        })
                        .collect()
                },
                move |class_chirho| {
                    let env_chirho = body_env_chirho
                        .with_ty_con_chirho(&body_names_chirho, class_chirho.class_ty_con_chirho());
                    tc_class_body_chirho(class_chirho, &env_chirho, if_body_chirho)
                },
            );
            TyThingChirho::ATyConChirho(class_chirho.class_ty_con_chirho())
        }
        IfaceDeclChirho::IfaceAxiomChirho {
            if_name_chirho,
            if_ty_con_chirho,
            if_role_chirho,
            if_ax_branches_chirho,
        } => TyThingChirho::ACoAxiomChirho(CoAxiomChirho::new_chirho(
            library_name_chirho(if_name_chirho),
            tc_role_chirho(if_role_chirho),
            tc_iface_ty_con_chirho(if_ty_con_chirho),
            LazyChirho::new_chirho(move || {
                if_ax_branches_chirho
                    .iter()
                    .map(tc_ax_branch_chirho)
                    .collect()
            }),
        )),
        IfaceDeclChirho::IfacePatSynChirho { .. } => TyThingChirho::AConLikeChirho(
            ConLikeChirho::PatSynConChirho(tc_pat_syn_chirho(env_chirho, decl_chirho)),
        ),
    }
}

/// The synonyms that stand for the kinds and representations every program is full of.
fn is_short_kind_chirho(key_chirho: TyConKeyChirho) -> bool {
    matches!(
        key_chirho,
        TyConKeyChirho::LiftedTypeKindKeyChirho
            | TyConKeyChirho::UnliftedTypeKindKeyChirho
            | TyConKeyChirho::ZeroBitTypeKindKeyChirho
            | TyConKeyChirho::ConstraintKindKeyChirho
            | TyConKeyChirho::LiftedRepKeyChirho
            | TyConKeyChirho::UnliftedRepKeyChirho
            | TyConKeyChirho::ZeroBitRepKeyChirho
    )
}

pub(super) fn internal_ty_var_name_chirho(text_chirho: StringIdChirho) -> NameChirho {
    NameChirho::internal_chirho(
        OccNameChirho::tv_chirho(library_symbol_chirho(text_chirho)),
        SpanChirho::DUMMY_CHIRHO,
    )
}

fn tc_role_chirho(role_chirho: iface_chirho::RoleChirho) -> RoleChirho {
    match role_chirho {
        iface_chirho::RoleChirho::NominalChirho => RoleChirho::NominalChirho,
        iface_chirho::RoleChirho::RepresentationalChirho => RoleChirho::RepresentationalChirho,
        iface_chirho::RoleChirho::PhantomChirho => RoleChirho::PhantomChirho,
    }
}

pub(super) fn tc_roles_chirho(roles_chirho: &[iface_chirho::RoleChirho]) -> Vec<RoleChirho> {
    roles_chirho.iter().copied().map(tc_role_chirho).collect()
}

fn tc_field_label_chirho(label_chirho: iface_chirho::FieldLabelChirho) -> FieldLabelChirho {
    FieldLabelChirho {
        fl_has_duplicate_record_fields_chirho: label_chirho.fl_has_duplicate_record_fields_chirho,
        fl_has_field_selector_chirho: label_chirho.fl_has_field_selector_chirho,
        fl_selector_chirho: library_name_chirho(label_chirho.fl_selector_chirho),
    }
}

/// `tcIdDetails`. That GHC compiled a function to take some arguments evaluated is no
/// matter of the checker's.
fn tc_id_details_chirho(details_chirho: &IfaceIdDetailsChirho) -> IdDetailsChirho {
    match details_chirho {
        IfaceIdDetailsChirho::IfVanillaIdChirho | IfaceIdDetailsChirho::IfWorkerLikeIdChirho(_) => {
            IdDetailsChirho::VanillaIdChirho
        }
        IfaceIdDetailsChirho::IfDFunIdChirho => IdDetailsChirho::DFunIdChirho,
        IfaceIdDetailsChirho::IfRecSelIdChirho {
            parent_chirho,
            naughty_chirho,
            label_chirho,
            ..
        } => IdDetailsChirho::RecSelIdChirho {
            sel_tycon_chirho: match parent_chirho {
                iface_chirho::RecSelParentChirho::RecSelDataChirho(con_chirho) => {
                    RecSelParentChirho::RecSelDataChirho(tc_iface_ty_con_chirho(*con_chirho))
                }
                iface_chirho::RecSelParentChirho::RecSelPatSynChirho(pattern_chirho) => {
                    RecSelParentChirho::RecSelPatSynChirho(tc_rec_sel_pat_syn_chirho(
                        pattern_chirho,
                    ))
                }
            },
            sel_naughty_chirho: *naughty_chirho,
            sel_field_label_chirho: tc_field_label_chirho(*label_chirho),
        },
    }
}

/// The interface repeats the pattern synonym's declaration; there is one synonym.
fn tc_rec_sel_pat_syn_chirho(pattern_chirho: &IfaceDeclChirho) -> PatSynChirho {
    let IfaceDeclChirho::IfacePatSynChirho { if_name_chirho, .. } = pattern_chirho else {
        panic!("a record selector's parent is no pattern synonym");
    };
    let name_chirho = library_name_chirho(*if_name_chirho);
    match lookup_con_like_chirho(name_chirho) {
        Some(ConLikeChirho::PatSynConChirho(pat_chirho)) => pat_chirho,
        _ => panic!("no library declares the pattern synonym {name_chirho:?}"),
    }
}

fn tc_data_chirho(env_chirho: IfaceEnvChirho, decl_chirho: IfaceDeclChirho) -> TyConChirho {
    let IfaceDeclChirho::IfaceDataChirho {
        if_name_chirho,
        if_binders_chirho,
        if_res_kind_chirho,
        if_c_type_chirho,
        if_roles_chirho,
        if_ctxt_chirho,
        if_cons_chirho,
        if_gadt_syntax_chirho,
        if_parent_chirho,
    } = decl_chirho
    else {
        unreachable!("only called for a data type");
    };
    let name_chirho = library_name_chirho(if_name_chirho);
    let names_chirho = binder_names_chirho(&if_binders_chirho);
    let signature_chirho =
        env_chirho.signature_chirho(if_binders_chirho, if_res_kind_chirho, &if_roles_chirho);
    let prim_chirho = ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Prim");
    if name_chirho.module_chirho() == Some(prim_chirho) {
        return TyConChirho::new_chirho(
            name_chirho,
            signature_chirho,
            TyConDetailsChirho::PrimTyConChirho,
        );
    }
    let theta_env_chirho = env_chirho.clone();
    let theta_names_chirho = names_chirho.clone();
    let parent_env_chirho = env_chirho.clone();
    let parent_names_chirho = names_chirho.clone();
    TyConChirho::new_alg_chirho(
        name_chirho,
        signature_chirho,
        AlgTyConPartsChirho {
            c_type_chirho: if_c_type_chirho.map(|c_type_chirho| CTypeChirho {
                header_chirho: c_type_chirho.header_chirho.map(|header_chirho| {
                    (&*library_symbol_chirho(header_chirho.header_chirho)).into()
                }),
                name_chirho: (&*library_symbol_chirho(c_type_chirho.type_chirho)).into(),
            }),
            gadt_syntax_chirho: if_gadt_syntax_chirho,
        },
        move |con_chirho| {
            theta_env_chirho
                .with_ty_con_chirho(&theta_names_chirho, con_chirho)
                .types_chirho(&if_ctxt_chirho)
        },
        move |con_chirho| {
            let env_chirho = env_chirho.with_ty_con_chirho(&names_chirho, con_chirho);
            tc_data_cons_chirho(&env_chirho, con_chirho, if_cons_chirho)
        },
        move |con_chirho| match if_parent_chirho {
            IfaceTyConParentChirho::IfNoParentChirho => match name_chirho.wired_thing_chirho() {
                Some(WiredThingChirho::SumTyConChirho(_)) => {
                    AlgTyConFlavChirho::UnboxedSumTyConChirho
                }
                _ => AlgTyConFlavChirho::VanillaAlgTyConChirho,
            },
            IfaceTyConParentChirho::IfDataInstanceChirho(
                axiom_chirho,
                family_chirho,
                arguments_chirho,
            ) => AlgTyConFlavChirho::DataFamInstTyConChirho {
                axiom_chirho: tc_iface_axiom_chirho(axiom_chirho),
                family_chirho: tc_iface_ty_con_chirho(family_chirho),
                args_chirho: parent_env_chirho
                    .with_ty_con_chirho(&parent_names_chirho, con_chirho)
                    .app_args_chirho(&arguments_chirho),
            },
        },
    )
}

/// `tcIfaceDataCons`.
fn tc_data_cons_chirho(
    env_chirho: &IfaceEnvChirho,
    con_chirho: TyConChirho,
    cons_chirho: IfaceConDeclsChirho,
) -> AlgTyConRhsChirho {
    match cons_chirho {
        IfaceConDeclsChirho::IfAbstractTyConChirho => AlgTyConRhsChirho::AbstractTyConChirho,
        IfaceConDeclsChirho::IfNewTyConChirho(constructor_chirho) => mk_new_ty_con_rhs_chirho(
            con_chirho,
            tc_con_decl_chirho(env_chirho, con_chirho, 1, *constructor_chirho),
        ),
        IfaceConDeclsChirho::IfDataTyConChirho(is_type_data_chirho, constructors_chirho) => {
            let data_cons_chirho: Vec<_> = constructors_chirho
                .into_iter()
                .enumerate()
                .map(|(index_chirho, constructor_chirho)| {
                    tc_con_decl_chirho(env_chirho, con_chirho, index_chirho + 1, constructor_chirho)
                })
                .collect();
            match (
                con_chirho.name_chirho().wired_thing_chirho(),
                &data_cons_chirho[..],
            ) {
                (Some(WiredThingChirho::TupleTyConChirho(boxity_chirho, _)), [data_con_chirho]) => {
                    AlgTyConRhsChirho::TupleTyConChirho {
                        data_con_chirho: *data_con_chirho,
                        tup_sort_chirho: TupleSortChirho::of_boxity_chirho(boxity_chirho),
                    }
                }
                (Some(WiredThingChirho::SumTyConChirho(_)), _) => {
                    AlgTyConRhsChirho::SumTyConChirho { data_cons_chirho }
                }
                _ => AlgTyConRhsChirho::DataTyConChirho {
                    data_cons_chirho,
                    is_type_data_chirho,
                },
            }
        }
    }
}

/// `tc_con_decl`.
fn tc_con_decl_chirho(
    env_chirho: &IfaceEnvChirho,
    con_chirho: TyConChirho,
    tag_chirho: usize,
    decl_chirho: IfaceConDeclChirho,
) -> DataConChirho {
    let mut env_chirho = env_chirho.clone();
    let ex_ty_vars_chirho = env_chirho.bind_bndrs_chirho(&decl_chirho.if_con_ex_tcvs_chirho);
    let user_ty_var_binders_chirho =
        env_chirho.bound_bndrs_chirho(&decl_chirho.if_con_user_tv_binders_chirho);
    let args_env_chirho = env_chirho.clone();
    let IfaceConDeclChirho {
        if_con_name_chirho,
        if_con_wrapper_chirho,
        if_con_infix_chirho,
        if_con_eq_spec_chirho,
        if_con_ctxt_chirho,
        if_con_arg_tys_chirho,
        if_con_fields_chirho,
        if_con_stricts_chirho,
        if_con_src_stricts_chirho,
        ..
    } = decl_chirho;
    let equations_env_chirho = env_chirho.clone();
    let equations_chirho = Rc::new(LazyChirho::new_chirho(move || {
        if_con_eq_spec_chirho
            .iter()
            .map(|(var_chirho, type_chirho)| EqSpecChirho {
                var_chirho: equations_env_chirho.ty_var_chirho(*var_chirho),
                type_chirho: equations_env_chirho.type_chirho(type_chirho),
            })
            .collect::<Vec<_>>()
    }));
    let eq_spec_chirho = equations_chirho.clone();
    let signature_chirho = LazyChirho::new_chirho(move || DataConSignatureChirho {
        eq_spec_chirho: (**eq_spec_chirho).clone(),
        theta_chirho: env_chirho.types_chirho(&if_con_ctxt_chirho),
        impl_bangs_chirho: if_con_stricts_chirho
            .iter()
            .map(|bang_chirho| match bang_chirho {
                iface_chirho::IfaceBangChirho::IfNoBangChirho => HsImplBangChirho::HsLazyChirho,
                iface_chirho::IfaceBangChirho::IfStrictChirho => HsImplBangChirho::HsStrictChirho,
                iface_chirho::IfaceBangChirho::IfUnpackChirho
                | iface_chirho::IfaceBangChirho::IfUnpackCoChirho(_) => {
                    HsImplBangChirho::HsUnpackChirho
                }
            })
            .collect(),
    });
    DataConChirho::build_chirho(DataConPartsChirho {
        name_chirho: library_name_chirho(if_con_name_chirho),
        tag_chirho,
        is_infix_chirho: if_con_infix_chirho,
        rep_ty_con_chirho: con_chirho,
        univ_ty_vars_chirho: con_chirho.ty_con_ty_vars_chirho().to_vec(),
        ex_ty_vars_chirho,
        user_ty_var_binders_chirho,
        src_bangs_chirho: if_con_src_stricts_chirho
            .iter()
            .map(|bang_chirho| tc_src_bang_chirho(*bang_chirho))
            .collect(),
        fields_chirho: if_con_fields_chirho
            .iter()
            .copied()
            .map(tc_field_label_chirho)
            .collect(),
        signature_chirho,
        orig_arg_tys_chirho: LazyChirho::new_chirho(move || {
            if_con_arg_tys_chirho
                .iter()
                .map(|(mult_chirho, type_chirho)| {
                    ScaledChirho::new_chirho(
                        args_env_chirho.type_chirho(mult_chirho),
                        args_env_chirho.type_chirho(type_chirho),
                    )
                })
                .collect()
        }),
        orig_res_ty_chirho: LazyChirho::new_chirho(move || {
            let (vars_chirho, types_chirho): (Vec<_>, Vec<_>) = equations_chirho
                .iter()
                .map(|spec_chirho| (spec_chirho.var_chirho, spec_chirho.type_chirho))
                .unzip();
            mk_family_ty_con_app_chirho(
                con_chirho,
                &SubstChirho::zip_chirho(&vars_chirho, &types_chirho)
                    .subst_ty_vars_chirho(con_chirho.ty_con_ty_vars_chirho()),
            )
        }),
        has_wrapper_chirho: Some(if_con_wrapper_chirho),
    })
}

fn tc_src_bang_chirho(bang_chirho: iface_chirho::IfaceSrcBangChirho) -> HsSrcBangChirho {
    HsSrcBangChirho {
        unpackedness_chirho: match bang_chirho.unpackedness_chirho {
            iface_chirho::SrcUnpackednessChirho::SrcUnpackChirho => {
                SrcUnpackednessChirho::SrcUnpackChirho
            }
            iface_chirho::SrcUnpackednessChirho::SrcNoUnpackChirho => {
                SrcUnpackednessChirho::SrcNoUnpackChirho
            }
            iface_chirho::SrcUnpackednessChirho::NoSrcUnpackChirho => {
                SrcUnpackednessChirho::NoSrcUnpackChirho
            }
        },
        strictness_chirho: match bang_chirho.strictness_chirho {
            iface_chirho::SrcStrictnessChirho::SrcLazyChirho => SrcStrictnessChirho::SrcLazyChirho,
            iface_chirho::SrcStrictnessChirho::SrcStrictChirho => {
                SrcStrictnessChirho::SrcStrictChirho
            }
            iface_chirho::SrcStrictnessChirho::NoSrcStrictChirho => {
                SrcStrictnessChirho::NoSrcStrictChirho
            }
        },
    }
}

/// `tc_fam_flav`.
fn tc_fam_flavour_chirho(flavour_chirho: &IfaceFamTyConFlavChirho) -> FamTyConFlavChirho {
    match flavour_chirho {
        IfaceFamTyConFlavChirho::IfaceDataFamilyTyConChirho => {
            FamTyConFlavChirho::DataFamilyTyConChirho
        }
        IfaceFamTyConFlavChirho::IfaceOpenSynFamilyTyConChirho => {
            FamTyConFlavChirho::OpenSynFamilyTyConChirho
        }
        IfaceFamTyConFlavChirho::IfaceClosedSynFamilyTyConChirho(branches_chirho) => {
            // The axiom has a declaration of its own.
            let axiom_chirho = branches_chirho
                .as_ref()
                .map(|(axiom_chirho, _)| *axiom_chirho);
            FamTyConFlavChirho::ClosedSynFamilyTyConChirho(LazyChirho::new_chirho(move || {
                axiom_chirho.map(tc_iface_axiom_chirho)
            }))
        }
        IfaceFamTyConFlavChirho::IfaceAbstractClosedSynFamilyTyConChirho => {
            FamTyConFlavChirho::AbstractClosedSynFamilyTyConChirho
        }
        IfaceFamTyConFlavChirho::IfaceBuiltInSynFamTyConChirho => {
            FamTyConFlavChirho::BuiltInSynFamTyConChirho
        }
    }
}

fn tc_class_body_chirho(
    class_chirho: ClassChirho,
    env_chirho: &IfaceEnvChirho,
    body_chirho: IfaceClassBodyChirho,
) -> ClassBodyChirho {
    let IfaceClassBodyChirho::IfConcreteClassChirho {
        if_class_ctxt_chirho,
        if_ats_chirho,
        if_sigs_chirho,
        if_min_def_chirho,
        if_unary_chirho,
    } = body_chirho
    else {
        return ClassBodyChirho::AbstractClassChirho;
    };
    let method_name_chirho = |text_chirho: StringIdChirho| {
        let occ_chirho = OccNameChirho::var_chirho(library_symbol_chirho(text_chirho));
        new_implicit_binder_chirho(class_chirho.name_chirho(), occ_chirho)
    };
    ClassBodyChirho::ConcreteClassChirho {
        cls_sc_sel_ids_chirho: class_chirho
            .mk_super_dict_sel_ids_chirho(if_class_ctxt_chirho.len()),
        cls_sc_theta_chirho: LazyChirho::new_chirho({
            let env_chirho = env_chirho.clone();
            move || env_chirho.types_chirho(&if_class_ctxt_chirho)
        }),
        cls_ats_chirho: if_ats_chirho
            .into_iter()
            .map(|at_chirho| tc_at_chirho(class_chirho, env_chirho, at_chirho))
            .collect(),
        cls_ops_chirho: if_sigs_chirho
            .into_iter()
            .map(|op_chirho| {
                let types_env_chirho = env_chirho.clone();
                let type_chirho = op_chirho.type_chirho;
                class_chirho.mk_op_item_chirho(
                    library_name_chirho(op_chirho.name_chirho),
                    LazyChirho::new_chirho(move || types_env_chirho.type_chirho(&type_chirho)),
                    op_chirho
                        .default_chirho
                        .map(|default_chirho| match default_chirho {
                            iface_chirho::DefMethSpecChirho::VanillaDmChirho => {
                                DefMethSpecChirho::VanillaDmChirho
                            }
                            iface_chirho::DefMethSpecChirho::GenericDmChirho(type_chirho) => {
                                let env_chirho = env_chirho.clone();
                                DefMethSpecChirho::GenericDmChirho(LazyChirho::new_chirho(
                                    move || env_chirho.type_chirho(&type_chirho),
                                ))
                            }
                        }),
                )
            })
            .collect(),
        cls_min_def_chirho: tc_boolean_formula_chirho(&method_name_chirho, &if_min_def_chirho),
        is_unary_chirho: if_unary_chirho,
    }
}

fn tc_boolean_formula_chirho(
    name_chirho: &dyn Fn(StringIdChirho) -> NameChirho,
    formula_chirho: &iface_chirho::IfaceBooleanFormulaChirho,
) -> BooleanFormulaChirho<NameChirho> {
    let parts_chirho = |parts_chirho: &[iface_chirho::IfaceBooleanFormulaChirho]| {
        parts_chirho
            .iter()
            .map(|part_chirho| tc_boolean_formula_chirho(name_chirho, part_chirho))
            .collect()
    };
    match formula_chirho {
        iface_chirho::IfaceBooleanFormulaChirho::IfVarChirho(text_chirho) => {
            BooleanFormulaChirho::VarChirho(name_chirho(*text_chirho))
        }
        iface_chirho::IfaceBooleanFormulaChirho::IfAndChirho(inner_chirho) => {
            BooleanFormulaChirho::AndChirho(parts_chirho(inner_chirho))
        }
        iface_chirho::IfaceBooleanFormulaChirho::IfOrChirho(inner_chirho) => {
            BooleanFormulaChirho::OrChirho(parts_chirho(inner_chirho))
        }
        iface_chirho::IfaceBooleanFormulaChirho::IfParensChirho(inner_chirho) => {
            tc_boolean_formula_chirho(name_chirho, inner_chirho)
        }
    }
}

/// `tc_at`.
fn tc_at_chirho(
    class_chirho: ClassChirho,
    env_chirho: &IfaceEnvChirho,
    at_chirho: iface_chirho::IfaceAtChirho,
) -> ClassAtItemChirho {
    let names_chirho = match &at_chirho.family_chirho {
        IfaceDeclChirho::IfaceFamilyChirho {
            if_binders_chirho, ..
        } => binder_names_chirho(if_binders_chirho),
        _ => panic!("{class_chirho:?} has an associated declaration that is no family"),
    };
    let TyThingChirho::ATyConChirho(ty_con_chirho) = tc_decl_chirho(
        Some(class_chirho.class_ty_con_chirho()),
        env_chirho.clone(),
        at_chirho.family_chirho,
    ) else {
        unreachable!("a family is a type constructor");
    };
    ClassAtItemChirho {
        ty_con_chirho,
        default_chirho: at_chirho.default_chirho.map(|type_chirho| {
            let env_chirho = env_chirho.clone();
            LazyChirho::new_chirho(move || {
                env_chirho
                    .with_ty_con_chirho(&names_chirho, ty_con_chirho)
                    .type_chirho(&type_chirho)
            })
        }),
    }
}

/// `tc_ax_branch`.
fn tc_ax_branch_chirho(branch_chirho: &IfaceAxBranchChirho) -> CoAxBranchChirho {
    let mut env_chirho = IfaceEnvChirho::default();
    let cab_tvs_chirho = env_chirho.bind_tv_bndrs_chirho(&branch_chirho.ifaxb_ty_vars_chirho);
    let cab_lhs_chirho = env_chirho.app_args_chirho(&branch_chirho.ifaxb_lhs_chirho);
    let cab_rhs_chirho = env_chirho.type_chirho(&branch_chirho.ifaxb_rhs_chirho);
    CoAxBranchChirho {
        cab_loc_chirho: SpanChirho::DUMMY_CHIRHO,
        cab_tvs_chirho,
        cab_eta_tvs_chirho: env_chirho
            .bind_tv_bndrs_chirho(&branch_chirho.ifaxb_eta_ty_vars_chirho),
        cab_roles_chirho: tc_roles_chirho(&branch_chirho.ifaxb_roles_chirho),
        cab_lhs_chirho,
        cab_rhs_chirho,
        cab_incomps_chirho: branch_chirho
            .ifaxb_incomps_chirho
            .iter()
            .map(|index_chirho| *index_chirho as usize)
            .collect(),
    }
}

fn tc_pat_syn_chirho(env_chirho: IfaceEnvChirho, decl_chirho: IfaceDeclChirho) -> PatSynChirho {
    let IfaceDeclChirho::IfacePatSynChirho {
        if_name_chirho,
        if_pat_is_infix_chirho,
        if_pat_matcher_chirho,
        if_pat_builder_chirho,
        if_pat_univ_bndrs_chirho,
        if_pat_ex_bndrs_chirho,
        if_pat_prov_ctxt_chirho,
        if_pat_req_ctxt_chirho,
        if_pat_args_chirho,
        if_pat_ty_chirho,
        if_field_labels_chirho,
    } = decl_chirho
    else {
        unreachable!("only called for a pattern synonym");
    };
    PatSynChirho::new_chirho(
        library_name_chirho(if_name_chirho),
        if_pat_is_infix_chirho,
        LazyChirho::new_chirho(move || {
            let mut env_chirho = env_chirho;
            let univ_ty_vars_chirho = env_chirho.bind_spec_bndrs_chirho(&if_pat_univ_bndrs_chirho);
            let ex_ty_vars_chirho = env_chirho.bind_spec_bndrs_chirho(&if_pat_ex_bndrs_chirho);
            PatSynSignatureChirho {
                univ_ty_vars_chirho,
                req_theta_chirho: env_chirho.types_chirho(&if_pat_req_ctxt_chirho),
                ex_ty_vars_chirho,
                prov_theta_chirho: env_chirho.types_chirho(&if_pat_prov_ctxt_chirho),
                args_chirho: env_chirho.types_chirho(&if_pat_args_chirho),
                result_ty_chirho: env_chirho.type_chirho(&if_pat_ty_chirho),
            }
        }),
        tc_pat_syn_function_chirho(if_pat_matcher_chirho),
        if_pat_builder_chirho.map(tc_pat_syn_function_chirho),
        if_field_labels_chirho
            .iter()
            .copied()
            .map(tc_field_label_chirho)
            .collect(),
    )
}

fn tc_pat_syn_function_chirho(
    (id_chirho, dummy_argument_chirho): (NameIdChirho, bool),
) -> PatSynFunctionChirho {
    let name_chirho = library_name_chirho(id_chirho);
    PatSynFunctionChirho {
        name_chirho,
        type_chirho: LazyChirho::new_chirho(move || tc_iface_id_chirho(name_chirho).type_chirho()),
        dummy_argument_chirho,
    }
}

fn tc_iface_id_chirho(name_chirho: NameChirho) -> IdChirho {
    lookup_id_chirho(name_chirho)
        .unwrap_or_else(|| panic!("no library declares the function {name_chirho:?}"))
}

fn tc_rough_ty_cons_chirho(cons_chirho: &[Option<IfaceTyConChirho>]) -> Vec<RoughMatchTcChirho> {
    cons_chirho
        .iter()
        .map(|con_chirho| match con_chirho {
            Some(con_chirho) => {
                RoughMatchTcChirho::KnownTcChirho(library_name_chirho(con_chirho.name_chirho))
            }
            None => RoughMatchTcChirho::WildCardChirho,
        })
        .collect()
}

/// `fromIfaceWarningTxt`, without the names its text mentions.
pub fn tc_warning_txt_chirho(warning_chirho: &IfaceWarningTxtChirho) -> WarningTxtChirho {
    let text_chirho = |lines_chirho: &[iface_chirho::WarningLineChirho]| {
        lines_chirho
            .iter()
            .map(|(line_chirho, _)| (&*library_symbol_chirho(line_chirho.text_chirho)).into())
            .collect()
    };
    match warning_chirho {
        IfaceWarningTxtChirho::IfWarningTxtChirho {
            category_chirho,
            lines_chirho,
            ..
        } => WarningTxtChirho::WarningTxtChirho {
            category_chirho: category_chirho.map(library_symbol_chirho),
            lines_chirho: text_chirho(lines_chirho),
        },
        IfaceWarningTxtChirho::IfDeprecatedTxtChirho(_, lines_chirho) => {
            WarningTxtChirho::DeprecatedTxtChirho(text_chirho(lines_chirho))
        }
    }
}

/// `tcIfaceInst`.
pub(super) fn tc_iface_inst_chirho(inst_chirho: &'static IfaceClsInstChirho) -> ClsInstChirho {
    let dfun_name_chirho = library_name_chirho(inst_chirho.if_dfun_chirho);
    ClsInstChirho::imported_chirho(
        library_name_chirho(inst_chirho.if_inst_cls_chirho),
        tc_rough_ty_cons_chirho(&inst_chirho.if_inst_tys_chirho),
        dfun_name_chirho,
        LazyChirho::new_chirho(move || tc_iface_id_chirho(dfun_name_chirho)),
        OverlapFlagChirho {
            overlap_mode_chirho: tc_overlap_mode_chirho(
                inst_chirho.if_oflag_chirho.overlap_mode_chirho,
            ),
            is_safe_overlap_chirho: inst_chirho.if_oflag_chirho.is_safe_overlap_chirho,
        },
        tc_orphan_chirho(inst_chirho.if_inst_orph_chirho),
        inst_chirho
            .if_inst_warn_chirho
            .as_ref()
            .map(tc_warning_txt_chirho),
    )
}

fn tc_overlap_mode_chirho(mode_chirho: iface_chirho::OverlapModeChirho) -> OverlapModeChirho {
    match mode_chirho {
        iface_chirho::OverlapModeChirho::NoOverlapChirho(_) => OverlapModeChirho::NoOverlapChirho,
        iface_chirho::OverlapModeChirho::OverlappableChirho(_) => {
            OverlapModeChirho::OverlappableChirho
        }
        iface_chirho::OverlapModeChirho::OverlappingChirho(_) => {
            OverlapModeChirho::OverlappingChirho
        }
        iface_chirho::OverlapModeChirho::OverlapsChirho(_) => OverlapModeChirho::OverlapsChirho,
        iface_chirho::OverlapModeChirho::IncoherentChirho(_) => OverlapModeChirho::IncoherentChirho,
        iface_chirho::OverlapModeChirho::NonCanonicalChirho(_) => {
            OverlapModeChirho::NonCanonicalChirho
        }
    }
}

/// `IsOrphan`: a name of the instance's own module that its head mentions, if one does.
fn tc_orphan_chirho(orphan_chirho: iface_chirho::IsOrphanChirho) -> Option<OccNameChirho> {
    match orphan_chirho {
        iface_chirho::IsOrphanChirho::IsOrphanChirho => None,
        iface_chirho::IsOrphanChirho::NotOrphanChirho(anchor_chirho) => {
            Some(library_occ_name_chirho(anchor_chirho))
        }
    }
}

/// `tcIfaceFamInst`.
pub(super) fn tc_iface_fam_inst_chirho(inst_chirho: &IfaceFamInstChirho) -> FamInstChirho {
    let axiom_chirho = inst_chirho.if_fam_inst_axiom_chirho;
    FamInstChirho::imported_chirho(
        library_name_chirho(inst_chirho.if_fam_inst_fam_chirho),
        tc_rough_ty_cons_chirho(&inst_chirho.if_fam_inst_tys_chirho),
        library_name_chirho(axiom_chirho),
        LazyChirho::new_chirho(move || tc_iface_axiom_chirho(axiom_chirho)),
        tc_orphan_chirho(inst_chirho.if_fam_inst_orph_chirho),
    )
}
