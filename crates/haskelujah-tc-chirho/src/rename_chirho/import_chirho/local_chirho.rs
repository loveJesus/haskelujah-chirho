// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names a module declares itself: `extendGlobalRdrEnvRn` and `getLocalNonValBinders`
//! of `compiler/GHC/Rename/Names.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    DataFamInstDeclChirho, HsGroupChirho, HsValBindsChirho, InstDeclChirho, LChirho,
    LInstDeclChirho, LTyClDeclChirho, NameChirho, PsChirho, RdrNameChirho, SigChirho,
};

use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::{FieldLabelChirho, TyConFlavourChirho};
use crate::rename_chirho::environment_chirho::{FixItemChirho, RnGblEnvChirho, RnLclEnvChirho};
use crate::rename_chirho::import_chirho::{
    ConsWithFieldsChirho, TyDeclBindersChirho, data_defn_binders_chirho, foreign_binders_chirho,
    ty_cl_decl_binders_chirho,
};
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::reader_chirho::{
    ConFieldInfoChirho, ConInfoChirho, ConLikeInfoChirho, ConLikeNameChirho,
    FieldsOrSelectorsChirho, GlobalRdrEnvChirho, GreChirho, NameSetChirho, WhichGresChirho,
    gre_clashes_with_chirho, leftmost_smallest_chirho, local_field_gres_chirho,
};
use crate::rename_chirho::scope_chirho::{MiniFixityEnvChirho, dups_on_chirho};
use crate::rename_chirho::type_chirho::inst_decl_class_chirho;

/// The environments that the rest of the module is renamed in.
#[derive(Clone, Debug)]
pub struct RnEnvsChirho {
    pub gbl_chirho: RnGblEnvChirho,
    pub lcl_chirho: RnLclEnvChirho,
}

impl TcMChirho<'_> {
    /// `restoreEnvs`, of the renamer's parts.
    pub fn with_rn_envs_chirho<T>(
        self,
        envs_chirho: RnEnvsChirho,
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_rn_gbl_chirho(envs_chirho.gbl_chirho, |tcm_chirho| {
            tcm_chirho.with_lcl_chirho(
                |lcl_chirho| lcl_chirho.tcl_rn_chirho = envs_chirho.lcl_chirho,
                action_chirho,
            )
        })
    }

    /// `extendGlobalRdrEnvRn`: these names are declared here. Fails if one of them is
    /// declared already.
    pub fn extend_global_rdr_env_chirho(
        self,
        news_chirho: &[GreChirho],
        fixities_chirho: &MiniFixityEnvChirho,
    ) -> TcResultChirho<RnEnvsChirho> {
        self.check_no_errs_chirho(|tcm_chirho| {
            let mut gbl_chirho = tcm_chirho.rn_gbl_chirho().clone();
            let mut lcl_chirho = tcm_chirho.lcl_chirho.tcl_rn_chirho.clone();
            let level_chirho = lcl_chirho.tcl_th_ctxt_chirho.index_chirho();
            if lcl_chirho.tcl_th_ctxt_chirho.is_brack_chirho() {
                // What a quotation declares hides what is around it.
                let news_chirho = GlobalRdrEnvChirho::new_chirho(news_chirho.iter().cloned());
                lcl_chirho.tcl_rdr_chirho = lcl_chirho.tcl_rdr_chirho.hiding_chirho(
                    news_chirho
                        .elements_chirho()
                        .into_iter()
                        .map(GreChirho::occ_chirho),
                );
                gbl_chirho.tcg_rdr_env_chirho = Rc::new(
                    GlobalRdrEnvChirho::clone(&gbl_chirho.tcg_rdr_env_chirho)
                        .shadow_chirho(false, &news_chirho),
                );
            }
            let names_chirho = Rc::make_mut(&mut gbl_chirho.tcg_rdr_env_chirho);
            let levels_chirho = Rc::make_mut(&mut gbl_chirho.tcg_th_bndrs_chirho);
            let known_chirho = Rc::make_mut(&mut gbl_chirho.tcg_fix_env_chirho);
            for new_chirho in news_chirho {
                let name_chirho = new_chirho.gre_name_chirho;
                let same_chirho: Vec<GreChirho> = names_chirho
                    .lookup_occ_chirho(
                        new_chirho.occ_chirho(),
                        WhichGresChirho::relevant_chirho(FieldsOrSelectorsChirho::WantBothChirho),
                    )
                    .into_iter()
                    .filter(|old_chirho| {
                        old_chirho.gre_lcl_chirho && gre_clashes_with_chirho(new_chirho, old_chirho)
                    })
                    .collect();
                if same_chirho.is_empty() {
                    names_chirho.insert_chirho(new_chirho.clone());
                } else {
                    tcm_chirho.add_dup_decl_err_chirho(new_chirho, &same_chirho);
                }
                levels_chirho.insert(name_chirho, level_chirho);
                if let Some(fixity_chirho) = fixities_chirho.lookup_chirho(name_chirho) {
                    known_chirho.insert(
                        name_chirho,
                        FixItemChirho {
                            occ_chirho: name_chirho.occ_chirho(),
                            fixity_chirho,
                        },
                    );
                }
            }
            Ok(RnEnvsChirho {
                gbl_chirho,
                lcl_chirho,
            })
        })
    }

    /// `addDupDeclErr`.
    fn add_dup_decl_err_chirho(self, new_chirho: &GreChirho, same_chirho: &[GreChirho]) {
        let mut names_chirho: Vec<NameChirho> = std::iter::once(new_chirho)
            .chain(same_chirho)
            .map(|gre_chirho| gre_chirho.gre_name_chirho)
            .collect();
        names_chirho.sort_by(|a_chirho, b_chirho| {
            leftmost_smallest_chirho(a_chirho.span_chirho(), b_chirho.span_chirho())
        });
        let last_chirho = names_chirho[names_chirho.len() - 1];
        self.add_rn_err_at_chirho(
            last_chirho.span_chirho(),
            RnMessageChirho::DuplicateDeclsChirho(new_chirho.occ_chirho(), names_chirho),
        );
    }

    /// `getLocalNonValBinders`: declares everything a group declares except what its value
    /// bindings bind, and says which names those are.
    pub fn local_non_val_binders_chirho(
        self,
        fixities_chirho: &MiniFixityEnvChirho,
        group_chirho: &HsGroupChirho<PsChirho>,
    ) -> TcResultChirho<(RnEnvsChirho, NameSetChirho)> {
        let types_chirho: Vec<GreChirho> = group_chirho
            .type_groups_chirho
            .iter()
            .flat_map(|group_chirho| &group_chirho.declarations_chirho)
            .flat_map(|declaration_chirho| self.declared_by_type_chirho(declaration_chirho))
            .collect();
        // An instance of a data family of this module needs the family's name.
        let envs_chirho = self.extend_global_rdr_env_chirho(&types_chirho, fixities_chirho)?;
        self.with_rn_envs_chirho(envs_chirho, |tcm_chirho| {
            let mut others_chirho: Vec<GreChirho> = group_chirho
                .type_groups_chirho
                .iter()
                .flat_map(|group_chirho| &group_chirho.instances_chirho)
                .flat_map(|instance_chirho| tcm_chirho.declared_by_instance_chirho(instance_chirho))
                .collect();
            let values_chirho = if tcm_chirho
                .rn_gbl_chirho()
                .tcg_src_chirho
                .is_boot_or_sig_chirho()
            {
                // In a boot file a signature declares its names.
                boot_binders_chirho(&group_chirho.values_chirho)
            } else {
                foreign_binders_chirho(&group_chirho.foreigns_chirho)
            };
            others_chirho.extend(values_chirho.into_iter().map(|name_chirho| {
                GreChirho::local_vanilla_chirho(
                    None,
                    tcm_chirho.new_top_src_binder_chirho(name_chirho),
                )
            }));
            let names_chirho = types_chirho
                .iter()
                .chain(&others_chirho)
                .map(|gre_chirho| gre_chirho.gre_name_chirho)
                .collect();
            let envs_chirho =
                tcm_chirho.extend_global_rdr_env_chirho(&others_chirho, fixities_chirho)?;
            Ok((envs_chirho, names_chirho))
        })
    }

    /// `new_tc`.
    fn declared_by_type_chirho(
        self,
        declaration_chirho: &LTyClDeclChirho<PsChirho>,
    ) -> Vec<GreChirho> {
        let TyDeclBindersChirho {
            main_binder_chirho: (main_chirho, flavour_chirho),
            associated_chirho,
            op_sigs_chirho,
            cons_chirho,
        } = ty_cl_decl_binders_chirho(declaration_chirho);
        let name_chirho = self.new_top_src_binder_chirho(main_chirho);
        let mut gres_chirho = vec![GreChirho::local_ty_con_chirho(
            with_parent_chirho(flavour_chirho, name_chirho),
            name_chirho,
        )];
        gres_chirho.extend(
            associated_chirho
                .into_iter()
                .map(|(family_chirho, flavour_chirho)| {
                    GreChirho::local_ty_con_chirho(
                        with_parent_chirho(flavour_chirho, name_chirho),
                        self.new_top_src_binder_chirho(family_chirho),
                    )
                }),
        );
        gres_chirho.extend(op_sigs_chirho.into_iter().map(|method_chirho| {
            GreChirho::local_vanilla_chirho(
                Some(name_chirho),
                self.new_top_src_binder_chirho(method_chirho),
            )
        }));
        gres_chirho.extend(self.declared_constructors_chirho(name_chirho, &cons_chirho));
        gres_chirho
    }

    /// `new_assoc`.
    fn declared_by_instance_chirho(
        self,
        instance_chirho: &LInstDeclChirho<PsChirho>,
    ) -> Vec<GreChirho> {
        match &instance_chirho.node_chirho {
            InstDeclChirho::TyFamInstDChirho(_) => Vec::new(),
            InstDeclChirho::DataFamInstDChirho(data_chirho) => {
                self.declared_by_data_instance_chirho(None, data_chirho)
            }
            InstDeclChirho::ClsInstDChirho(class_chirho) => {
                if class_chirho.data_families_chirho.is_empty() {
                    return Vec::new();
                }
                let class_name_chirho = inst_decl_class_chirho(
                    &class_chirho.type_chirho.node_chirho,
                )
                .and_then(|name_chirho| {
                    self.set_src_span_chirho(name_chirho.span_chirho, |tcm_chirho| {
                        tcm_chirho.lookup_global_occ_maybe_chirho(
                            WhichGresChirho::SameNameSpaceChirho,
                            name_chirho.node_chirho,
                        )
                    })
                });
                // Without its class the instance is renamed later, with the message.
                let Some(gre_chirho) = class_name_chirho else {
                    return Vec::new();
                };
                class_chirho
                    .data_families_chirho
                    .iter()
                    .flat_map(|data_chirho| {
                        self.declared_by_data_instance_chirho(
                            Some(gre_chirho.gre_name_chirho),
                            &data_chirho.node_chirho,
                        )
                    })
                    .collect()
            }
        }
    }

    /// `new_di`.
    fn declared_by_data_instance_chirho(
        self,
        class_chirho: Option<NameChirho>,
        data_chirho: &DataFamInstDeclChirho<PsChirho>,
    ) -> Vec<GreChirho> {
        let family_chirho = self
            .lookup_fam_inst_name_chirho(class_chirho, &data_chirho.tycon_chirho)
            .node_chirho;
        self.declared_constructors_chirho(
            family_chirho.name_chirho,
            &data_defn_binders_chirho(&data_chirho.rhs_chirho),
        )
    }

    /// The constructors and fields of a data type, which are the children of its name.
    fn declared_constructors_chirho(
        self,
        parent_chirho: NameChirho,
        binders_chirho: &ConsWithFieldsChirho,
    ) -> Vec<GreChirho> {
        let names_chirho: Vec<NameChirho> = binders_chirho
            .cons_chirho
            .iter()
            .map(|(con_chirho, _)| self.new_top_src_binder_chirho(*con_chirho))
            .collect();
        let labels_chirho: Vec<FieldLabelChirho> = binders_chirho
            .fields_chirho
            .iter()
            .map(|field_chirho| self.new_record_field_label_chirho(names_chirho[0], *field_chirho))
            .collect();
        let mut cons_chirho = Vec::with_capacity(names_chirho.len());
        for (name_chirho, (_, fields_chirho)) in
            names_chirho.iter().zip(&binders_chirho.cons_chirho)
        {
            let field_info_chirho = match fields_chirho.as_deref() {
                None => ConFieldInfoChirho::ConHasPositionalArgsChirho,
                Some([]) => ConFieldInfoChirho::ConIsNullaryChirho,
                Some(fields_chirho) => {
                    self.check_dup_fields_chirho(&labels_chirho, fields_chirho);
                    ConFieldInfoChirho::ConHasRecordFieldsChirho(
                        fields_chirho
                            .iter()
                            .map(|field_chirho| labels_chirho[field_chirho.node_chirho])
                            .collect(),
                    )
                }
            };
            cons_chirho.push((
                ConLikeNameChirho::DataConNameChirho(*name_chirho),
                ConInfoChirho {
                    con_like_info_chirho: ConLikeInfoChirho::ConIsDataChirho(names_chirho.clone()),
                    con_field_info_chirho: field_info_chirho,
                },
            ));
        }
        let fields_chirho = local_field_gres_chirho(Some(parent_chirho), &cons_chirho);
        cons_chirho
            .into_iter()
            .map(|con_chirho| GreChirho::local_con_like_chirho(Some(parent_chirho), con_chirho))
            .chain(fields_chirho)
            .collect()
    }

    /// `add_dup_fld_errs`: `C { x, x :: Int }`.
    fn check_dup_fields_chirho(
        self,
        labels_chirho: &[FieldLabelChirho],
        fields_chirho: &[LChirho<usize>],
    ) {
        for group_chirho in dups_on_chirho(fields_chirho, |field_chirho| field_chirho.node_chirho) {
            self.add_rn_err_at_chirho(
                group_chirho[1].span_chirho,
                RnMessageChirho::DuplicateFieldNameChirho(
                    labels_chirho[group_chirho[0].node_chirho]
                        .fl_selector_chirho
                        .occ_chirho(),
                ),
            );
        }
    }

    /// `newRecordFieldLabel`: the first constructor gives the field its name space.
    pub fn new_record_field_label_chirho(
        self,
        con_chirho: NameChirho,
        field_chirho: LChirho<RdrNameChirho>,
    ) -> FieldLabelChirho {
        let rdr_chirho = field_chirho.node_chirho;
        let binder_chirho = if rdr_chirho.exact_chirho().is_some() {
            rdr_chirho
        } else {
            RdrNameChirho::UnqualChirho(
                haskelujah_syntax_chirho::hs_chirho::OccNameChirho::field_chirho(
                    con_chirho.occ_chirho().text_chirho,
                    rdr_chirho.occ_chirho().text_chirho,
                ),
            )
        };
        FieldLabelChirho {
            fl_has_duplicate_record_fields_chirho: self
                .xopt_chirho(ExtensionChirho::DuplicateRecordFieldsChirho),
            fl_has_field_selector_chirho: self.xopt_chirho(ExtensionChirho::FieldSelectorsChirho),
            fl_selector_chirho: self.new_top_src_binder_chirho(LChirho::new_chirho(
                field_chirho.span_chirho,
                binder_chirho,
            )),
        }
    }
}

/// The flavour of something declared in this declaration: what has a parent has this one.
fn with_parent_chirho(
    flavour_chirho: TyConFlavourChirho<()>,
    parent_chirho: NameChirho,
) -> TyConFlavourChirho<NameChirho> {
    use TyConFlavourChirho as F;
    match flavour_chirho {
        F::OpenFamilyFlavourChirho(sort_chirho, own_chirho) => {
            F::OpenFamilyFlavourChirho(sort_chirho, own_chirho.map(|()| parent_chirho))
        }
        F::ClassFlavourChirho => F::ClassFlavourChirho,
        F::TupleFlavourChirho(boxity_chirho) => F::TupleFlavourChirho(boxity_chirho),
        F::SumFlavourChirho => F::SumFlavourChirho,
        F::DataTypeFlavourChirho => F::DataTypeFlavourChirho,
        F::NewtypeFlavourChirho => F::NewtypeFlavourChirho,
        F::AbstractTypeFlavourChirho => F::AbstractTypeFlavourChirho,
        F::ClosedTypeFamilyFlavourChirho => F::ClosedTypeFamilyFlavourChirho,
        F::TypeSynonymFlavourChirho => F::TypeSynonymFlavourChirho,
        F::BuiltInTypeFlavourChirho => F::BuiltInTypeFlavourChirho,
        F::PromotedDataConFlavourChirho => F::PromotedDataConFlavourChirho,
    }
}

/// The names that the signatures of a boot file declare.
fn boot_binders_chirho(values_chirho: &HsValBindsChirho<PsChirho>) -> Vec<LChirho<RdrNameChirho>> {
    let signatures_chirho = match values_chirho {
        HsValBindsChirho::ValBindsChirho(_, signatures_chirho) => signatures_chirho,
        HsValBindsChirho::XValBindsChirho(never_chirho) => match *never_chirho {},
    };
    signatures_chirho
        .iter()
        .flat_map(|signature_chirho| {
            let names_chirho: &[LChirho<RdrNameChirho>] = match &signature_chirho.node_chirho {
                SigChirho::TypeSigChirho(names_chirho, _) => names_chirho,
                _ => &[],
            };
            names_chirho.iter().map(|name_chirho| {
                LChirho::new_chirho(signature_chirho.span_chirho, name_chirho.node_chirho)
            })
        })
        .collect()
}
