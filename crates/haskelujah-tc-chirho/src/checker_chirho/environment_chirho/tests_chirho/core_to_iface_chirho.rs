// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The checker's things as an interface holds them: `compiler/GHC/CoreToIface.hs` and
//! `compiler/GHC/Iface/Decl.hs`. Only the tests need this way back.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashMap;

use haskelujah_bootlib_chirho::interfaces_chirho as iface_chirho;
use haskelujah_syntax_chirho::hs_chirho::{
    BooleanFormulaChirho, NameChirho, RoleChirho, SpecificityChirho, SrcStrictnessChirho,
    SrcUnpackednessChirho, SymbolChirho,
};
use iface_chirho::{
    IfaceAppArgsChirho, IfaceBndrChirho, IfaceDeclChirho, IfaceTvBndrChirho, IfaceTyConChirho,
    IfaceTyConSortChirho, IfaceTyLitChirho, IfaceTypeChirho, NameIdChirho, StringIdChirho,
};

use crate::checker_chirho::environment_chirho::{library_name_chirho, library_symbol_chirho};
use crate::checker_chirho::things_chirho::*;
use crate::checker_chirho::types_chirho::*;

/// The numbers the interface file has for names and spellings.
pub struct ToIfaceChirho {
    names_chirho: HashMap<NameChirho, NameIdChirho>,
    strings_chirho: HashMap<SymbolChirho, StringIdChirho>,
}

impl ToIfaceChirho {
    pub fn new_chirho() -> Self {
        let file_chirho = iface_chirho::LibraryInterfacesChirho::embedded_chirho();
        let ids_chirho = |count_chirho: usize| 0..u32::try_from(count_chirho).unwrap();
        Self {
            names_chirho: ids_chirho(file_chirho.names_chirho().len())
                .map(NameIdChirho)
                .map(|id_chirho| (library_name_chirho(id_chirho), id_chirho))
                .collect(),
            strings_chirho: ids_chirho(file_chirho.string_count_chirho())
                .map(StringIdChirho)
                .map(|id_chirho| (library_symbol_chirho(id_chirho), id_chirho))
                .collect(),
        }
    }

    pub fn name_chirho(&self, name_chirho: NameChirho) -> NameIdChirho {
        *self
            .names_chirho
            .get(&name_chirho)
            .unwrap_or_else(|| panic!("{name_chirho:?} is not in the file"))
    }

    /// A spelling the file does not have gets a number nothing in it has.
    fn string_chirho(&self, text_chirho: &str) -> StringIdChirho {
        let text_chirho = SymbolChirho::from(text_chirho);
        self.strings_chirho
            .get(&text_chirho)
            .copied()
            .unwrap_or(StringIdChirho(u32::MAX))
    }

    fn codes_chirho(&self, codes_chirho: &[u32]) -> StringIdChirho {
        let text_chirho: String = codes_chirho.iter().copied().map(character_chirho).collect();
        self.string_chirho(&text_chirho)
    }

    /// `toIfaceTyVar`.
    fn ty_var_chirho(&self, var_chirho: TyVarChirho) -> StringIdChirho {
        self.string_chirho(var_chirho.name_chirho().text_chirho())
    }

    /// `toIfaceTvBndr`.
    fn tv_bndr_chirho(&self, var_chirho: TyVarChirho) -> IfaceTvBndrChirho {
        IfaceTvBndrChirho {
            name_chirho: self.ty_var_chirho(var_chirho),
            kind_chirho: self.type_chirho(var_chirho.kind_chirho()),
        }
    }

    fn tv_bndrs_chirho(&self, vars_chirho: &[TyVarChirho]) -> Vec<IfaceTvBndrChirho> {
        vars_chirho
            .iter()
            .map(|var_chirho| self.tv_bndr_chirho(*var_chirho))
            .collect()
    }

    /// `toIfaceBndr`.
    fn bndr_chirho(&self, var_chirho: TyVarChirho) -> IfaceBndrChirho {
        IfaceBndrChirho::IfaceTvBndrChirho(self.tv_bndr_chirho(var_chirho))
    }

    fn for_all_bndr_chirho(
        &self,
        binder_chirho: ForAllTyBinderChirho,
    ) -> iface_chirho::IfaceForAllBndrChirho {
        iface_chirho::IfaceForAllBndrChirho {
            binder_chirho: self.bndr_chirho(binder_chirho.var_chirho),
            flag_chirho: flag_chirho(binder_chirho.flag_chirho),
        }
    }

    /// `toIfaceType`.
    pub fn type_chirho(&self, type_chirho: TypeChirho) -> IfaceTypeChirho {
        match type_chirho.node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => {
                IfaceTypeChirho::IfaceTyVarChirho(self.ty_var_chirho(var_chirho))
            }
            TypeNodeChirho::AppTyChirho(..) => {
                let (function_chirho, args_chirho) = split_app_tys_chirho(type_chirho);
                IfaceTypeChirho::IfaceAppTyChirho(
                    Box::new(self.type_chirho(function_chirho)),
                    self.app_args_chirho(type_kind_chirho(function_chirho), &args_chirho),
                )
            }
            TypeNodeChirho::LitTyChirho(literal_chirho) => {
                IfaceTypeChirho::IfaceLitTyChirho(self.ty_lit_chirho(literal_chirho))
            }
            TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                IfaceTypeChirho::IfaceForAllTyChirho(
                    Box::new(self.for_all_bndr_chirho(binder_chirho)),
                    Box::new(self.type_chirho(body_chirho)),
                )
            }
            TypeNodeChirho::FunTyChirho {
                ft_af_chirho,
                ft_mult_chirho,
                ft_arg_chirho,
                ft_res_chirho,
            } => IfaceTypeChirho::IfaceFunTyChirho {
                flag_chirho: match ft_af_chirho {
                    FunTyFlagChirho::FtfTTChirho => iface_chirho::FunTyFlagChirho::FtfTTChirho,
                    FunTyFlagChirho::FtfTCChirho => iface_chirho::FunTyFlagChirho::FtfTCChirho,
                    FunTyFlagChirho::FtfCTChirho => iface_chirho::FunTyFlagChirho::FtfCTChirho,
                    FunTyFlagChirho::FtfCCChirho => iface_chirho::FunTyFlagChirho::FtfCCChirho,
                },
                mult_chirho: Box::new(self.type_chirho(ft_mult_chirho)),
                argument_chirho: Box::new(self.type_chirho(ft_arg_chirho)),
                result_chirho: Box::new(self.type_chirho(ft_res_chirho)),
            },
            TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho) => {
                self.ty_con_app_chirho(con_chirho, args_chirho)
            }
        }
    }

    fn types_chirho(&self, types_chirho: &[TypeChirho]) -> Vec<IfaceTypeChirho> {
        types_chirho
            .iter()
            .map(|type_chirho| self.type_chirho(*type_chirho))
            .collect()
    }

    fn ty_con_app_chirho(
        &self,
        con_chirho: TyConChirho,
        args_chirho: &[TypeChirho],
    ) -> IfaceTypeChirho {
        let kind_chirho = con_chirho.ty_con_kind_chirho();
        let arity_chirho = con_chirho.ty_con_arity_chirho();
        if let Some(sort_chirho) = con_chirho.ty_con_tuple_maybe_chirho()
            && args_chirho.len() == arity_chirho
        {
            return IfaceTypeChirho::IfaceTupleTyChirho {
                sort_chirho: tuple_sort_chirho(sort_chirho),
                promoted_chirho: iface_chirho::PromotionFlagChirho::NotPromotedChirho,
                arguments_chirho: self.app_args_chirho(kind_chirho, args_chirho),
            };
        }
        if let Some(data_con_chirho) = con_chirho.promoted_data_con_maybe_chirho()
            && data_con_chirho
                .ty_con_chirho()
                .is_boxed_tuple_ty_con_chirho()
            && args_chirho.len() == 2 * arity_chirho
        {
            return IfaceTypeChirho::IfaceTupleTyChirho {
                sort_chirho: iface_chirho::TupleSortChirho::BoxedTupleChirho,
                promoted_chirho: iface_chirho::PromotionFlagChirho::IsPromotedChirho,
                arguments_chirho: self.app_args_chirho(kind_chirho, &args_chirho[arity_chirho..]),
            };
        }
        let mut head_chirho = self.ty_con_chirho(con_chirho);
        if matches!(con_chirho.name_chirho().text_chirho(), "~#" | "~R#" | "~~")
            && let [left_chirho, right_chirho, ..] = args_chirho
        {
            head_chirho.promoted_chirho = iface_chirho::PromotionFlagChirho::NotPromotedChirho;
            head_chirho.sort_chirho = if eq_type_chirho(*left_chirho, *right_chirho) {
                IfaceTyConSortChirho::IfaceEqualityTyConChirho
            } else {
                IfaceTyConSortChirho::IfaceNormalTyConChirho
            };
        }
        IfaceTypeChirho::IfaceTyConAppChirho(
            head_chirho,
            self.app_args_chirho(kind_chirho, args_chirho),
        )
    }

    /// `toIfaceTyCon`.
    pub fn ty_con_chirho(&self, con_chirho: TyConChirho) -> IfaceTyConChirho {
        let tuple_chirho = |con_chirho: TyConChirho| {
            let sort_chirho = con_chirho.ty_con_tuple_maybe_chirho()?;
            let arity_chirho = u32::try_from(con_chirho.ty_con_arity_chirho()).unwrap();
            Some(IfaceTyConSortChirho::IfaceTupleTyConChirho(
                if sort_chirho == TupleSortChirho::UnboxedTupleChirho {
                    arity_chirho / 2
                } else {
                    arity_chirho
                },
                tuple_sort_chirho(sort_chirho),
            ))
        };
        let sum_chirho = || {
            let count_chirho = con_chirho.ty_con_data_cons_maybe_chirho()?.len();
            con_chirho.is_unboxed_sum_ty_con_chirho().then(|| {
                IfaceTyConSortChirho::IfaceSumTyConChirho(u32::try_from(count_chirho).unwrap())
            })
        };
        IfaceTyConChirho {
            name_chirho: self.name_chirho(con_chirho.name_chirho()),
            promoted_chirho: if con_chirho.is_data_kinds_promoted_data_con_chirho() {
                iface_chirho::PromotionFlagChirho::IsPromotedChirho
            } else {
                iface_chirho::PromotionFlagChirho::NotPromotedChirho
            },
            sort_chirho: tuple_chirho(con_chirho)
                .or_else(|| {
                    tuple_chirho(con_chirho.promoted_data_con_maybe_chirho()?.ty_con_chirho())
                })
                .or_else(sum_chirho)
                .unwrap_or(IfaceTyConSortChirho::IfaceNormalTyConChirho),
        }
    }

    fn ty_lit_chirho(&self, literal_chirho: TyLitChirho) -> IfaceTyLitChirho {
        match literal_chirho {
            TyLitChirho::NumTyLitChirho(number_chirho) => IfaceTyLitChirho::IfaceNumTyLitChirho(
                self.string_chirho(&number_chirho.to_string()),
            ),
            TyLitChirho::StrTyLitChirho(codes_chirho) => {
                IfaceTyLitChirho::IfaceStrTyLitChirho(self.codes_chirho(codes_chirho))
            }
            TyLitChirho::CharTyLitChirho(code_chirho) => {
                IfaceTyLitChirho::IfaceCharTyLitChirho(character_chirho(code_chirho))
            }
        }
    }

    /// `toIfaceAppArgsX`: the arguments, each marked the way the kind takes it.
    fn app_args_chirho(
        &self,
        mut kind_chirho: KindChirho,
        args_chirho: &[TypeChirho],
    ) -> IfaceAppArgsChirho {
        let in_scope_chirho = ty_co_vars_of_types_chirho(args_chirho);
        let mut subst_chirho = SubstChirho::empty_chirho(in_scope_chirho.clone());
        args_chirho
            .iter()
            .map(|arg_chirho| {
                let marked_chirho = |flag_chirho| (self.type_chirho(*arg_chirho), flag_chirho);
                loop {
                    kind_chirho = core_full_view_chirho(kind_chirho);
                    match kind_chirho.node_chirho() {
                        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
                            subst_chirho.extend_chirho(binder_chirho.var_chirho, *arg_chirho);
                            kind_chirho = body_chirho;
                            return marked_chirho(flag_chirho(binder_chirho.flag_chirho));
                        }
                        TypeNodeChirho::FunTyChirho { ft_res_chirho, .. } => {
                            kind_chirho = ft_res_chirho;
                            return marked_chirho(iface_chirho::ForAllTyFlagChirho::RequiredChirho);
                        }
                        _ => {
                            assert!(
                                !subst_chirho.is_empty_chirho(),
                                "{kind_chirho:?} takes no argument {arg_chirho:?}"
                            );
                            kind_chirho = subst_chirho.subst_ty_chirho(kind_chirho);
                            subst_chirho = SubstChirho::empty_chirho(in_scope_chirho.clone());
                        }
                    }
                }
            })
            .collect()
    }

    /// `tyThingToIfaceDecl`.
    pub fn decl_chirho(&self, thing_chirho: TyThingChirho) -> IfaceDeclChirho {
        match thing_chirho {
            TyThingChirho::AnIdChirho(id_chirho) => IfaceDeclChirho::IfaceIdChirho {
                if_name_chirho: self.name_chirho(id_chirho.name_chirho()),
                if_type_chirho: self.type_chirho(id_chirho.type_chirho()),
                if_id_details_chirho: self.id_details_chirho(id_chirho),
            },
            TyThingChirho::ATyConChirho(con_chirho) => {
                self.ty_con_decl_chirho(&mut TidyEnvChirho::default(), con_chirho)
            }
            TyThingChirho::ACoAxiomChirho(axiom_chirho) => IfaceDeclChirho::IfaceAxiomChirho {
                if_name_chirho: self.name_chirho(axiom_chirho.name_chirho()),
                if_ty_con_chirho: self.ty_con_chirho(axiom_chirho.ty_con_chirho()),
                if_role_chirho: role_chirho(axiom_chirho.role_chirho()),
                if_ax_branches_chirho: self.ax_branches_chirho(axiom_chirho),
            },
            TyThingChirho::AConLikeChirho(ConLikeChirho::PatSynConChirho(pat_chirho)) => {
                self.pat_syn_chirho(pat_chirho)
            }
            TyThingChirho::AConLikeChirho(ConLikeChirho::RealDataConChirho(con_chirho)) => {
                panic!("{con_chirho:?} is a part of its type's declaration")
            }
        }
    }

    /// `toIfaceIdDetails`.
    fn id_details_chirho(&self, id_chirho: IdChirho) -> iface_chirho::IfaceIdDetailsChirho {
        match id_chirho.details_chirho() {
            IdDetailsChirho::DFunIdChirho => iface_chirho::IfaceIdDetailsChirho::IfDFunIdChirho,
            IdDetailsChirho::RecSelIdChirho {
                sel_tycon_chirho,
                sel_naughty_chirho,
                sel_field_label_chirho,
            } => iface_chirho::IfaceIdDetailsChirho::IfRecSelIdChirho {
                parent_chirho: match sel_tycon_chirho {
                    RecSelParentChirho::RecSelDataChirho(con_chirho) => {
                        iface_chirho::RecSelParentChirho::RecSelDataChirho(
                            self.ty_con_chirho(con_chirho),
                        )
                    }
                    RecSelParentChirho::RecSelPatSynChirho(pat_chirho) => {
                        iface_chirho::RecSelParentChirho::RecSelPatSynChirho(Box::new(
                            self.pat_syn_chirho(pat_chirho),
                        ))
                    }
                },
                first_con_chirho: self.name_chirho(
                    sel_tycon_chirho
                        .first_con_name_chirho()
                        .expect("a field has a constructor"),
                ),
                naughty_chirho: sel_naughty_chirho,
                label_chirho: self.field_label_chirho(sel_field_label_chirho),
            },
            _ => iface_chirho::IfaceIdDetailsChirho::IfVanillaIdChirho,
        }
    }

    fn field_label_chirho(&self, label_chirho: FieldLabelChirho) -> iface_chirho::FieldLabelChirho {
        iface_chirho::FieldLabelChirho {
            fl_has_duplicate_record_fields_chirho: label_chirho
                .fl_has_duplicate_record_fields_chirho,
            fl_has_field_selector_chirho: label_chirho.fl_has_field_selector_chirho,
            fl_selector_chirho: self.name_chirho(label_chirho.fl_selector_chirho),
        }
    }

    fn field_labels_chirho(
        &self,
        labels_chirho: &[FieldLabelChirho],
    ) -> Vec<iface_chirho::FieldLabelChirho> {
        labels_chirho
            .iter()
            .map(|label_chirho| self.field_label_chirho(*label_chirho))
            .collect()
    }

    /// `tidyTyConBinders`: a variable that has its new name already, as a class's do in
    /// its associated families, keeps it.
    fn binders_chirho(
        &self,
        env_chirho: &mut TidyEnvChirho,
        con_chirho: TyConChirho,
    ) -> (Vec<TyVarChirho>, Vec<iface_chirho::IfaceTyConBinderChirho>) {
        con_chirho
            .ty_con_binders_chirho()
            .iter()
            .map(|binder_chirho| {
                let known_chirho = env_chirho.vars_chirho.get_chirho(binder_chirho.var_chirho);
                let var_chirho = match known_chirho {
                    Some(var_chirho) => *var_chirho,
                    None => env_chirho.var_bndr_chirho(binder_chirho.var_chirho),
                };
                (
                    var_chirho,
                    iface_chirho::IfaceTyConBinderChirho {
                        binder_chirho: self.bndr_chirho(var_chirho),
                        visibility_chirho: match binder_chirho.flag_chirho {
                            TyConBndrVisChirho::NamedTcbChirho(named_chirho) => {
                                iface_chirho::TyConBndrVisChirho::NamedTcbChirho(flag_chirho(
                                    named_chirho,
                                ))
                            }
                            TyConBndrVisChirho::AnonTcbChirho => {
                                iface_chirho::TyConBndrVisChirho::AnonTcbChirho
                            }
                        },
                    },
                )
            })
            .unzip()
    }

    /// `tyConToIfaceDecl`.
    fn ty_con_decl_chirho(
        &self,
        env_chirho: &mut TidyEnvChirho,
        con_chirho: TyConChirho,
    ) -> IfaceDeclChirho {
        if let Some(class_chirho) = con_chirho.ty_con_class_maybe_chirho() {
            return self.class_chirho(env_chirho, class_chirho);
        }
        let if_name_chirho = self.name_chirho(con_chirho.name_chirho());
        let (vars_chirho, if_binders_chirho) = self.binders_chirho(env_chirho, con_chirho);
        let env_chirho = &*env_chirho;
        let if_res_kind_chirho = self.tidy_chirho(env_chirho, con_chirho.ty_con_res_kind_chirho());
        let if_roles_chirho = roles_chirho(con_chirho.ty_con_roles_chirho());
        if let Some(rhs_chirho) = con_chirho.syn_ty_con_rhs_maybe_chirho() {
            return IfaceDeclChirho::IfaceSynonymChirho {
                if_name_chirho,
                if_roles_chirho,
                if_binders_chirho,
                if_res_kind_chirho,
                if_syn_rhs_chirho: self.tidy_chirho(env_chirho, rhs_chirho),
            };
        }
        if let Some(flavour_chirho) = con_chirho.fam_ty_con_flav_maybe_chirho() {
            return IfaceDeclChirho::IfaceFamilyChirho {
                if_name_chirho,
                if_res_var_chirho: con_chirho
                    .ty_con_family_res_var_maybe_chirho()
                    .map(|name_chirho| self.string_chirho(name_chirho.text_chirho())),
                if_binders_chirho,
                if_res_kind_chirho,
                if_fam_flav_chirho: self.fam_flav_chirho(flavour_chirho),
                if_fam_inj_chirho: match con_chirho.ty_con_injectivity_info_chirho() {
                    InjectivityChirho::NotInjectiveChirho => {
                        iface_chirho::InjectivityChirho::NotInjectiveChirho
                    }
                    InjectivityChirho::InjectiveChirho(flags_chirho) => {
                        iface_chirho::InjectivityChirho::InjectiveChirho(flags_chirho)
                    }
                },
            };
        }
        let data_con_chirho = |con_chirho: &DataConChirho| {
            self.con_decl_chirho(env_chirho, &vars_chirho, *con_chirho)
        };
        IfaceDeclChirho::IfaceDataChirho {
            if_name_chirho,
            if_binders_chirho,
            if_res_kind_chirho,
            if_c_type_chirho: con_chirho
                .ty_con_c_type_maybe_chirho()
                .map(|c_type_chirho| {
                    let no_source_chirho = iface_chirho::SourceTextChirho::NoSourceTextChirho;
                    iface_chirho::CTypeChirho {
                        source_chirho: no_source_chirho,
                        header_chirho: c_type_chirho.header_chirho.as_ref().map(|header_chirho| {
                            iface_chirho::HeaderChirho {
                                source_chirho: no_source_chirho,
                                header_chirho: self.codes_chirho(&header_chirho.0),
                            }
                        }),
                        type_source_chirho: no_source_chirho,
                        type_chirho: self.codes_chirho(&c_type_chirho.name_chirho.0),
                    }
                }),
            if_roles_chirho,
            if_ctxt_chirho: self
                .tidy_all_chirho(env_chirho, con_chirho.ty_con_stupid_theta_chirho()),
            if_cons_chirho: match con_chirho.alg_ty_con_rhs_maybe_chirho() {
                Some(AlgTyConRhsChirho::AbstractTyConChirho) => {
                    iface_chirho::IfaceConDeclsChirho::IfAbstractTyConChirho
                }
                Some(AlgTyConRhsChirho::NewTyConChirho {
                    data_con_chirho: con_chirho,
                    ..
                }) => iface_chirho::IfaceConDeclsChirho::IfNewTyConChirho(Box::new(
                    data_con_chirho(con_chirho),
                )),
                Some(rhs_chirho) => iface_chirho::IfaceConDeclsChirho::IfDataTyConChirho(
                    matches!(
                        rhs_chirho,
                        AlgTyConRhsChirho::DataTyConChirho {
                            is_type_data_chirho: true,
                            ..
                        }
                    ),
                    rhs_chirho
                        .visible_data_cons_chirho()
                        .iter()
                        .map(data_con_chirho)
                        .collect(),
                ),
                None => {
                    assert!(con_chirho.is_prim_ty_con_chirho(), "{con_chirho:?}");
                    iface_chirho::IfaceConDeclsChirho::IfDataTyConChirho(false, Vec::new())
                }
            },
            if_gadt_syntax_chirho: con_chirho.is_gadt_syntax_ty_con_chirho(),
            if_parent_chirho: match con_chirho.ty_con_fam_inst_sig_maybe_chirho() {
                None => iface_chirho::IfaceTyConParentChirho::IfNoParentChirho,
                Some((family_chirho, args_chirho, axiom_chirho)) => {
                    iface_chirho::IfaceTyConParentChirho::IfDataInstanceChirho(
                        self.name_chirho(axiom_chirho.name_chirho()),
                        self.ty_con_chirho(family_chirho),
                        self.app_args_chirho(
                            family_chirho.ty_con_kind_chirho(),
                            &env_chirho.types_chirho(args_chirho),
                        ),
                    )
                }
            },
        }
    }

    fn fam_flav_chirho(
        &self,
        flavour_chirho: &FamTyConFlavChirho,
    ) -> iface_chirho::IfaceFamTyConFlavChirho {
        use iface_chirho::IfaceFamTyConFlavChirho;
        match flavour_chirho {
            FamTyConFlavChirho::DataFamilyTyConChirho => {
                IfaceFamTyConFlavChirho::IfaceDataFamilyTyConChirho
            }
            FamTyConFlavChirho::OpenSynFamilyTyConChirho => {
                IfaceFamTyConFlavChirho::IfaceOpenSynFamilyTyConChirho
            }
            FamTyConFlavChirho::ClosedSynFamilyTyConChirho(axiom_chirho) => {
                IfaceFamTyConFlavChirho::IfaceClosedSynFamilyTyConChirho(axiom_chirho.map(
                    |axiom_chirho| {
                        (
                            self.name_chirho(axiom_chirho.name_chirho()),
                            self.ax_branches_chirho(axiom_chirho),
                        )
                    },
                ))
            }
            FamTyConFlavChirho::AbstractClosedSynFamilyTyConChirho => {
                IfaceFamTyConFlavChirho::IfaceAbstractClosedSynFamilyTyConChirho
            }
            FamTyConFlavChirho::BuiltInSynFamTyConChirho => {
                IfaceFamTyConFlavChirho::IfaceBuiltInSynFamTyConChirho
            }
        }
    }

    /// `coAxBranchToIfaceBranch`.
    fn ax_branches_chirho(
        &self,
        axiom_chirho: CoAxiomChirho,
    ) -> Vec<iface_chirho::IfaceAxBranchChirho> {
        let kind_chirho = axiom_chirho.ty_con_chirho().ty_con_kind_chirho();
        axiom_chirho
            .branches_chirho()
            .iter()
            .map(|branch_chirho| iface_chirho::IfaceAxBranchChirho {
                ifaxb_ty_vars_chirho: self.tv_bndrs_chirho(&branch_chirho.cab_tvs_chirho),
                ifaxb_eta_ty_vars_chirho: self.tv_bndrs_chirho(&branch_chirho.cab_eta_tvs_chirho),
                ifaxb_co_vars_chirho: Vec::new(),
                ifaxb_lhs_chirho: self.app_args_chirho(kind_chirho, &branch_chirho.cab_lhs_chirho),
                ifaxb_roles_chirho: roles_chirho(&branch_chirho.cab_roles_chirho),
                ifaxb_rhs_chirho: self.type_chirho(branch_chirho.cab_rhs_chirho),
                ifaxb_incomps_chirho: branch_chirho
                    .cab_incomps_chirho
                    .iter()
                    .map(|index_chirho| u32::try_from(*index_chirho).unwrap())
                    .collect(),
            })
            .collect()
    }

    /// `ifaceConDecl`.
    fn con_decl_chirho(
        &self,
        env_chirho: &TidyEnvChirho,
        ty_con_vars_chirho: &[TyVarChirho],
        con_chirho: DataConChirho,
    ) -> iface_chirho::IfaceConDeclChirho {
        let mut env_chirho = TidyEnvChirho {
            occs_chirho: env_chirho.occs_chirho.clone(),
            vars_chirho: con_chirho
                .univ_ty_vars_chirho()
                .iter()
                .copied()
                .zip(ty_con_vars_chirho.iter().copied())
                .collect(),
        };
        let ex_vars_chirho = env_chirho.var_bndrs_chirho(con_chirho.ex_ty_vars_chirho());
        iface_chirho::IfaceConDeclChirho {
            if_con_name_chirho: self.name_chirho(con_chirho.name_chirho()),
            if_con_wrapper_chirho: con_chirho.wrap_id_maybe_chirho().is_some(),
            if_con_infix_chirho: con_chirho.is_infix_chirho(),
            if_con_ex_tcvs_chirho: ex_vars_chirho
                .iter()
                .map(|var_chirho| self.bndr_chirho(*var_chirho))
                .collect(),
            if_con_user_tv_binders_chirho: con_chirho
                .user_ty_var_binders_chirho()
                .iter()
                .map(|binder_chirho| {
                    self.for_all_bndr_chirho(
                        binder_chirho.with_var_chirho(
                            env_chirho.ty_var_occ_chirho(binder_chirho.var_chirho),
                        ),
                    )
                })
                .collect(),
            if_con_eq_spec_chirho: con_chirho
                .eq_spec_chirho()
                .iter()
                .map(|spec_chirho| {
                    (
                        self.ty_var_chirho(env_chirho.ty_var_occ_chirho(spec_chirho.var_chirho)),
                        self.tidy_chirho(&env_chirho, spec_chirho.type_chirho),
                    )
                })
                .collect(),
            if_con_ctxt_chirho: self.tidy_all_chirho(&env_chirho, con_chirho.other_theta_chirho()),
            if_con_arg_tys_chirho: con_chirho
                .orig_arg_tys_chirho()
                .iter()
                .map(|scaled_chirho| {
                    (
                        self.tidy_chirho(&env_chirho, scaled_chirho.scaled_mult_chirho),
                        self.tidy_chirho(&env_chirho, scaled_chirho.scaled_thing_chirho),
                    )
                })
                .collect(),
            if_con_fields_chirho: self.field_labels_chirho(con_chirho.field_labels_chirho()),
            if_con_stricts_chirho: con_chirho
                .impl_bangs_chirho()
                .iter()
                .map(|bang_chirho| match bang_chirho {
                    HsImplBangChirho::HsLazyChirho => iface_chirho::IfaceBangChirho::IfNoBangChirho,
                    HsImplBangChirho::HsStrictChirho => {
                        iface_chirho::IfaceBangChirho::IfStrictChirho
                    }
                    HsImplBangChirho::HsUnpackChirho => {
                        iface_chirho::IfaceBangChirho::IfUnpackChirho
                    }
                })
                .collect(),
            if_con_src_stricts_chirho: con_chirho
                .src_bangs_chirho()
                .iter()
                .map(|bang_chirho| src_bang_chirho(*bang_chirho))
                .collect(),
        }
    }

    /// `classToIfaceDecl`.
    fn class_chirho(
        &self,
        env_chirho: &mut TidyEnvChirho,
        class_chirho: ClassChirho,
    ) -> IfaceDeclChirho {
        let con_chirho = class_chirho.class_ty_con_chirho();
        let (_, if_binders_chirho) = self.binders_chirho(env_chirho, con_chirho);
        let env_chirho = &*env_chirho;
        let side_chirho = |vars_chirho: &[TyVarChirho]| {
            vars_chirho
                .iter()
                .map(|var_chirho| self.ty_var_chirho(env_chirho.ty_var_occ_chirho(*var_chirho)))
                .collect()
        };
        IfaceDeclChirho::IfaceClassChirho {
            if_name_chirho: self.name_chirho(con_chirho.name_chirho()),
            if_roles_chirho: roles_chirho(con_chirho.ty_con_roles_chirho()),
            if_binders_chirho,
            if_fds_chirho: class_chirho
                .class_fun_deps_chirho()
                .iter()
                .map(|(from_chirho, to_chirho)| (side_chirho(from_chirho), side_chirho(to_chirho)))
                .collect(),
            if_body_chirho: if class_chirho.is_abstract_class_chirho() {
                iface_chirho::IfaceClassBodyChirho::IfAbstractClassChirho
            } else {
                iface_chirho::IfaceClassBodyChirho::IfConcreteClassChirho {
                    if_class_ctxt_chirho: self
                        .tidy_all_chirho(env_chirho, class_chirho.class_sc_theta_chirho()),
                    if_ats_chirho: class_chirho
                        .class_at_items_chirho()
                        .iter()
                        .map(|item_chirho| {
                            let mut env_chirho = env_chirho.clone();
                            let family_chirho =
                                self.ty_con_decl_chirho(&mut env_chirho, item_chirho.ty_con_chirho);
                            iface_chirho::IfaceAtChirho {
                                family_chirho,
                                default_chirho: item_chirho.default_chirho.as_ref().map(
                                    |type_chirho| self.tidy_chirho(&env_chirho, **type_chirho),
                                ),
                            }
                        })
                        .collect(),
                    if_sigs_chirho: class_chirho
                        .class_op_items_chirho()
                        .iter()
                        .map(|item_chirho| {
                            self.class_op_chirho(env_chirho, class_chirho, item_chirho)
                        })
                        .collect(),
                    if_min_def_chirho: self
                        .boolean_formula_chirho(&class_chirho.class_minimal_def_chirho()),
                    if_unary_chirho: con_chirho.is_unary_class_ty_con_chirho(),
                }
            },
        }
    }

    /// `toIfaceClassOp`: the method's type is taken from the function that selects it.
    fn class_op_chirho(
        &self,
        env_chirho: &TidyEnvChirho,
        class_chirho: ClassChirho,
        item_chirho: &ClassOpItemChirho,
    ) -> iface_chirho::IfaceClassOpChirho {
        let mut type_chirho = item_chirho.sel_id_chirho.type_chirho();
        for var_chirho in class_chirho.class_ty_vars_chirho() {
            let TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) =
                type_chirho.node_chirho()
            else {
                panic!("{type_chirho:?} has too few variables");
            };
            assert_eq!(binder_chirho.var_chirho, *var_chirho);
            type_chirho = body_chirho;
        }
        let type_chirho = fun_result_ty_chirho(type_chirho);
        assert!(type_chirho.same_chirho(*item_chirho.op_ty_chirho));
        iface_chirho::IfaceClassOpChirho {
            name_chirho: self.name_chirho(item_chirho.sel_id_chirho.name_chirho()),
            type_chirho: self.tidy_chirho(env_chirho, type_chirho),
            default_chirho: item_chirho.default_chirho.as_ref().map(|(_, spec_chirho)| {
                match spec_chirho {
                    DefMethSpecChirho::VanillaDmChirho => {
                        iface_chirho::DefMethSpecChirho::VanillaDmChirho
                    }
                    DefMethSpecChirho::GenericDmChirho(type_chirho) => {
                        iface_chirho::DefMethSpecChirho::GenericDmChirho(
                            self.tidy_chirho(env_chirho, **type_chirho),
                        )
                    }
                }
            }),
        }
    }

    /// `toIfaceBooleanFormula`.
    fn boolean_formula_chirho(
        &self,
        formula_chirho: &BooleanFormulaChirho<NameChirho>,
    ) -> iface_chirho::IfaceBooleanFormulaChirho {
        let parts_chirho = |parts_chirho: &[BooleanFormulaChirho<NameChirho>]| {
            parts_chirho
                .iter()
                .map(|part_chirho| self.boolean_formula_chirho(part_chirho))
                .collect()
        };
        match formula_chirho {
            BooleanFormulaChirho::VarChirho(name_chirho) => {
                iface_chirho::IfaceBooleanFormulaChirho::IfVarChirho(
                    self.string_chirho(name_chirho.text_chirho()),
                )
            }
            BooleanFormulaChirho::AndChirho(inner_chirho) => {
                iface_chirho::IfaceBooleanFormulaChirho::IfAndChirho(parts_chirho(inner_chirho))
            }
            BooleanFormulaChirho::OrChirho(inner_chirho) => {
                iface_chirho::IfaceBooleanFormulaChirho::IfOrChirho(parts_chirho(inner_chirho))
            }
        }
    }

    /// `patSynToIfaceDecl`.
    fn pat_syn_chirho(&self, pat_chirho: PatSynChirho) -> IfaceDeclChirho {
        let signature_chirho = pat_chirho.signature_chirho();
        let mut env_chirho = TidyEnvChirho::default();
        let mut binders_chirho = |binders_chirho: &[InvisTvBinderChirho]| {
            env_chirho
                .binders_chirho(binders_chirho)
                .into_iter()
                .map(|binder_chirho| iface_chirho::IfaceForAllSpecBndrChirho {
                    binder_chirho: self.bndr_chirho(binder_chirho.var_chirho),
                    specificity_chirho: match binder_chirho.flag_chirho {
                        SpecificityChirho::InferredChirho => {
                            iface_chirho::SpecificityChirho::InferredSpecChirho
                        }
                        SpecificityChirho::SpecifiedChirho => {
                            iface_chirho::SpecificityChirho::SpecifiedSpecChirho
                        }
                    },
                })
                .collect::<Vec<_>>()
        };
        let if_pat_univ_bndrs_chirho = binders_chirho(&signature_chirho.univ_ty_vars_chirho);
        let if_pat_ex_bndrs_chirho = binders_chirho(&signature_chirho.ex_ty_vars_chirho);
        let function_chirho = |function_chirho: &PatSynFunctionChirho| {
            (
                self.name_chirho(function_chirho.name_chirho),
                function_chirho.dummy_argument_chirho,
            )
        };
        IfaceDeclChirho::IfacePatSynChirho {
            if_name_chirho: self.name_chirho(pat_chirho.name_chirho()),
            if_pat_is_infix_chirho: pat_chirho.is_infix_chirho(),
            if_pat_matcher_chirho: function_chirho(pat_chirho.matcher_chirho()),
            if_pat_builder_chirho: pat_chirho.builder_chirho().map(function_chirho),
            if_pat_univ_bndrs_chirho,
            if_pat_ex_bndrs_chirho,
            if_pat_prov_ctxt_chirho: self
                .tidy_all_chirho(&env_chirho, &signature_chirho.prov_theta_chirho),
            if_pat_req_ctxt_chirho: self
                .tidy_all_chirho(&env_chirho, &signature_chirho.req_theta_chirho),
            if_pat_args_chirho: self.tidy_all_chirho(&env_chirho, &signature_chirho.args_chirho),
            if_pat_ty_chirho: self.tidy_chirho(&env_chirho, signature_chirho.result_ty_chirho),
            if_field_labels_chirho: self.field_labels_chirho(pat_chirho.field_labels_chirho()),
        }
    }

    /// `tidyToIfaceType`.
    fn tidy_chirho(&self, env_chirho: &TidyEnvChirho, type_chirho: TypeChirho) -> IfaceTypeChirho {
        self.type_chirho(env_chirho.type_chirho(type_chirho))
    }

    /// `tidyToIfaceContext`.
    fn tidy_all_chirho(
        &self,
        env_chirho: &TidyEnvChirho,
        types_chirho: &[TypeChirho],
    ) -> Vec<IfaceTypeChirho> {
        self.types_chirho(&env_chirho.types_chirho(types_chirho))
    }
}

fn character_chirho(code_chirho: u32) -> char {
    char::from_u32(code_chirho).expect("the file has no surrogates")
}

fn flag_chirho(flag_chirho: ForAllTyFlagChirho) -> iface_chirho::ForAllTyFlagChirho {
    match flag_chirho {
        ForAllTyFlagChirho::RequiredChirho => iface_chirho::ForAllTyFlagChirho::RequiredChirho,
        ForAllTyFlagChirho::INFERRED_CHIRHO => iface_chirho::ForAllTyFlagChirho::InferredChirho,
        ForAllTyFlagChirho::SPECIFIED_CHIRHO => iface_chirho::ForAllTyFlagChirho::SpecifiedChirho,
    }
}

fn tuple_sort_chirho(sort_chirho: TupleSortChirho) -> iface_chirho::TupleSortChirho {
    match sort_chirho {
        TupleSortChirho::BoxedTupleChirho => iface_chirho::TupleSortChirho::BoxedTupleChirho,
        TupleSortChirho::UnboxedTupleChirho => iface_chirho::TupleSortChirho::UnboxedTupleChirho,
        TupleSortChirho::ConstraintTupleChirho => {
            iface_chirho::TupleSortChirho::ConstraintTupleChirho
        }
    }
}

fn role_chirho(role_chirho: RoleChirho) -> iface_chirho::RoleChirho {
    match role_chirho {
        RoleChirho::NominalChirho => iface_chirho::RoleChirho::NominalChirho,
        RoleChirho::RepresentationalChirho => iface_chirho::RoleChirho::RepresentationalChirho,
        RoleChirho::PhantomChirho => iface_chirho::RoleChirho::PhantomChirho,
    }
}

fn roles_chirho(roles_chirho: &[RoleChirho]) -> Vec<iface_chirho::RoleChirho> {
    roles_chirho.iter().copied().map(role_chirho).collect()
}

fn src_bang_chirho(bang_chirho: HsSrcBangChirho) -> iface_chirho::IfaceSrcBangChirho {
    iface_chirho::IfaceSrcBangChirho {
        unpackedness_chirho: match bang_chirho.unpackedness_chirho {
            SrcUnpackednessChirho::SrcUnpackChirho => {
                iface_chirho::SrcUnpackednessChirho::SrcUnpackChirho
            }
            SrcUnpackednessChirho::SrcNoUnpackChirho => {
                iface_chirho::SrcUnpackednessChirho::SrcNoUnpackChirho
            }
            SrcUnpackednessChirho::NoSrcUnpackChirho => {
                iface_chirho::SrcUnpackednessChirho::NoSrcUnpackChirho
            }
        },
        strictness_chirho: match bang_chirho.strictness_chirho {
            SrcStrictnessChirho::SrcLazyChirho => iface_chirho::SrcStrictnessChirho::SrcLazyChirho,
            SrcStrictnessChirho::SrcStrictChirho => {
                iface_chirho::SrcStrictnessChirho::SrcStrictChirho
            }
            SrcStrictnessChirho::NoSrcStrictChirho => {
                iface_chirho::SrcStrictnessChirho::NoSrcStrictChirho
            }
        },
    }
}
