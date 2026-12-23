// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The data types of `Decls.hs`, with their fields' selectors.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho, RoleChirho, SpecificityChirho,
    external_name_chirho,
};

use super::declare_chirho::{header_chirho, with_names_chirho};
use super::elaborate_chirho::{ElaboratorChirho, NamesChirho, ScopeChirho};
use super::read_chirho::{ReaderChirho, TermChirho};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::things_chirho::builtin_chirho::{
    lifted_type_kind_chirho, many_ty_chirho,
};
use crate::checker_chirho::things_chirho::{
    AlgTyConFlavChirho, AlgTyConPartsChirho, AlgTyConRhsChirho, ConLikeChirho, DataConChirho,
    DataConPartsChirho, DataConSignatureChirho, FieldLabelChirho, HsImplBangChirho, IdChirho,
    IdDetailsChirho, RecSelParentChirho, TyConChirho, TyConSignatureChirho, TyThingChirho,
    const_roles_chirho, mk_new_ty_con_rhs_chirho,
};
use crate::checker_chirho::types_chirho::{
    ForAllTyFlagChirho, ScaledChirho, TypeChirho, mk_for_all_ty_binders_chirho,
    mk_spec_for_all_tys_chirho, mk_ty_con_app_chirho, mk_ty_var_tys_chirho,
    mk_vis_fun_ty_many_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;

/// A constructor as it is written: its name, and its arguments with their fields.
#[derive(Clone, Debug)]
pub struct ConstructorChirho {
    pub name_chirho: String,
    pub arguments_chirho: Vec<(Option<String>, TermChirho)>,
}

/// A `data` or `newtype` declaration.
#[derive(Clone, Debug)]
pub struct DataDeclChirho {
    pub name_chirho: String,
    binders_chirho: Vec<TermChirho>,
    is_newtype_chirho: bool,
    pub constructors_chirho: Vec<ConstructorChirho>,
}

impl DataDeclChirho {
    pub fn read_chirho(line_chirho: &str) -> Self {
        let mut reader_chirho = ReaderChirho::new_chirho(line_chirho);
        let is_newtype_chirho = reader_chirho.accept_chirho("newtype");
        if !is_newtype_chirho {
            reader_chirho.accept_chirho("data");
        }
        let head_chirho = reader_chirho.term_chirho();
        let (name_chirho, binders_chirho) = head_chirho.split_chirho();
        let TermChirho::NameChirho(name_chirho) = name_chirho else {
            panic!("a data type has a name, not {name_chirho:?}");
        };
        assert!(
            reader_chirho.accept_chirho("="),
            "a data type has constructors"
        );
        let mut constructors_chirho = vec![constructor_chirho(&mut reader_chirho)];
        while reader_chirho.accept_chirho("|") {
            constructors_chirho.push(constructor_chirho(&mut reader_chirho));
        }
        Self {
            name_chirho: name_chirho.clone(),
            binders_chirho: binders_chirho.into_iter().cloned().collect(),
            is_newtype_chirho,
            constructors_chirho,
        }
    }

    /// The names of the constructors and the fields.
    pub fn value_names_chirho(&self, module_chirho: ModuleChirho) -> Vec<(String, NameChirho)> {
        let mut values_chirho = Vec::new();
        for constructor_chirho in &self.constructors_chirho {
            let name_chirho = external_name_chirho(
                module_chirho,
                OccNameChirho::data_chirho(&*constructor_chirho.name_chirho),
            );
            values_chirho.push((constructor_chirho.name_chirho.clone(), name_chirho));
            for (field_chirho, _) in &constructor_chirho.arguments_chirho {
                if let Some(field_chirho) = field_chirho {
                    values_chirho.push((
                        field_chirho.clone(),
                        self.field_name_chirho(module_chirho, field_chirho),
                    ));
                }
            }
        }
        values_chirho
    }

    fn field_name_chirho(&self, module_chirho: ModuleChirho, field_chirho: &str) -> NameChirho {
        // The first constructor's name tells the fields of two types apart.
        let space_chirho = NameSpaceChirho::FldNameChirho {
            parent_chirho: self.constructors_chirho[0].name_chirho.as_str().into(),
        };
        external_name_chirho(
            module_chirho,
            OccNameChirho {
                space_chirho,
                text_chirho: field_chirho.into(),
            },
        )
    }

    /// The type constructor, its constructors, and the selectors.
    pub fn declare_chirho(
        self,
        names_chirho: &NamesChirho,
        roles_chirho: Option<Vec<RoleChirho>>,
    ) -> Vec<TyThingChirho> {
        let global_chirho = names_chirho.types_chirho[&self.name_chirho];
        let binders_chirho: Vec<&TermChirho> = self.binders_chirho.iter().collect();
        let (binders_chirho, scope_chirho) = header_chirho(names_chirho, &binders_chirho);
        let roles_chirho = roles_chirho.unwrap_or_else(|| {
            const_roles_chirho(&binders_chirho, RoleChirho::RepresentationalChirho)
        });
        let signature_chirho = TyConSignatureChirho::new_chirho(
            binders_chirho,
            lifted_type_kind_chirho(),
            roles_chirho,
        );
        let decl_chirho = self.clone();
        let own_names_chirho = names_chirho.clone();
        let own_scope_chirho = scope_chirho.clone();
        let con_chirho = TyConChirho::new_alg_chirho(
            global_chirho,
            LazyChirho::ready_chirho(signature_chirho),
            AlgTyConPartsChirho {
                c_type_chirho: None,
                gadt_syntax_chirho: false,
            },
            |_| Vec::new(),
            move |con_chirho| {
                let mut data_cons_chirho: Vec<DataConChirho> = decl_chirho
                    .constructors_chirho
                    .iter()
                    .enumerate()
                    .map(|(index_chirho, constructor_chirho)| {
                        decl_chirho.data_con_chirho(
                            &own_names_chirho,
                            &own_scope_chirho,
                            con_chirho,
                            (index_chirho + 1, constructor_chirho),
                        )
                    })
                    .collect();
                if decl_chirho.is_newtype_chirho {
                    return mk_new_ty_con_rhs_chirho(con_chirho, data_cons_chirho.remove(0));
                }
                AlgTyConRhsChirho::DataTyConChirho {
                    data_cons_chirho,
                    is_type_data_chirho: false,
                }
            },
            |_| AlgTyConFlavChirho::VanillaAlgTyConChirho,
        );
        let mut things_chirho = vec![TyThingChirho::ATyConChirho(con_chirho)];
        things_chirho.extend(
            con_chirho
                .ty_con_data_cons_chirho()
                .iter()
                .map(|con_chirho| {
                    TyThingChirho::AConLikeChirho(ConLikeChirho::RealDataConChirho(*con_chirho))
                }),
        );
        let fields_chirho = self
            .constructors_chirho
            .iter()
            .flat_map(|constructor_chirho| &constructor_chirho.arguments_chirho);
        for (field_chirho, ty_chirho) in fields_chirho {
            if let Some(field_chirho) = field_chirho {
                let label_chirho = field_label_chirho(names_chirho.values_chirho[field_chirho]);
                let names_chirho = names_chirho.clone();
                let scope_chirho = scope_chirho.clone();
                let ty_chirho = ty_chirho.clone();
                let sigma_chirho = LazyChirho::new_chirho(move || {
                    let vars_chirho = con_chirho.ty_con_ty_vars_chirho();
                    let record_chirho =
                        mk_ty_con_app_chirho(con_chirho, &mk_ty_var_tys_chirho(vars_chirho));
                    let field_chirho = value_type_chirho(&names_chirho, &scope_chirho, &ty_chirho);
                    mk_spec_for_all_tys_chirho(
                        vars_chirho,
                        mk_vis_fun_ty_many_chirho(record_chirho, field_chirho),
                    )
                });
                let details_chirho = IdDetailsChirho::RecSelIdChirho {
                    sel_tycon_chirho: RecSelParentChirho::RecSelDataChirho(con_chirho),
                    sel_naughty_chirho: false,
                    sel_field_label_chirho: label_chirho,
                };
                let selector_chirho = IdChirho::new_global_chirho(
                    label_chirho.fl_selector_chirho,
                    LazyChirho::ready_chirho(details_chirho),
                    sigma_chirho,
                );
                things_chirho.push(TyThingChirho::AnIdChirho(selector_chirho));
            }
        }
        things_chirho
    }

    fn data_con_chirho(
        &self,
        names_chirho: &NamesChirho,
        scope_chirho: &ScopeChirho,
        con_chirho: TyConChirho,
        (tag_chirho, constructor_chirho): (usize, &ConstructorChirho),
    ) -> DataConChirho {
        let vars_chirho = con_chirho.ty_con_ty_vars_chirho().to_vec();
        let count_chirho = constructor_chirho.arguments_chirho.len();
        let types_chirho: Vec<TermChirho> = constructor_chirho
            .arguments_chirho
            .iter()
            .map(|(_, ty_chirho)| ty_chirho.clone())
            .collect();
        let own_names_chirho = names_chirho.clone();
        let scope_chirho = scope_chirho.clone();
        DataConChirho::build_chirho(DataConPartsChirho {
            name_chirho: names_chirho.values_chirho[&constructor_chirho.name_chirho],
            tag_chirho,
            is_infix_chirho: false,
            rep_ty_con_chirho: con_chirho,
            user_ty_var_binders_chirho: mk_for_all_ty_binders_chirho(
                ForAllTyFlagChirho::InvisibleChirho(SpecificityChirho::SpecifiedChirho),
                &vars_chirho,
            ),
            univ_ty_vars_chirho: vars_chirho,
            ex_ty_vars_chirho: Vec::new(),
            src_bangs_chirho: Vec::new(),
            fields_chirho: constructor_chirho
                .arguments_chirho
                .iter()
                .filter_map(|(field_chirho, _)| {
                    Some(field_label_chirho(
                        names_chirho.values_chirho[field_chirho.as_ref()?],
                    ))
                })
                .collect(),
            signature_chirho: LazyChirho::ready_chirho(DataConSignatureChirho {
                eq_spec_chirho: Vec::new(),
                theta_chirho: Vec::new(),
                impl_bangs_chirho: vec![HsImplBangChirho::HsLazyChirho; count_chirho],
            }),
            orig_arg_tys_chirho: LazyChirho::new_chirho(move || {
                types_chirho
                    .iter()
                    .map(|ty_chirho| {
                        ScaledChirho::new_chirho(
                            many_ty_chirho(),
                            value_type_chirho(&own_names_chirho, &scope_chirho, ty_chirho),
                        )
                    })
                    .collect()
            }),
            orig_res_ty_chirho: LazyChirho::new_chirho(move || {
                mk_ty_con_app_chirho(
                    con_chirho,
                    &mk_ty_var_tys_chirho(con_chirho.ty_con_ty_vars_chirho()),
                )
            }),
            has_wrapper_chirho: Some(false),
        })
    }
}

fn constructor_chirho(reader_chirho: &mut ReaderChirho) -> ConstructorChirho {
    let name_chirho = reader_chirho.word_chirho();
    let mut arguments_chirho = Vec::new();
    if reader_chirho.accept_chirho("{") {
        while !reader_chirho.accept_chirho("}") {
            let field_chirho = reader_chirho.word_chirho();
            assert!(reader_chirho.accept_chirho("::"), "a field has a type");
            arguments_chirho.push((Some(field_chirho), reader_chirho.term_chirho()));
            reader_chirho.accept_chirho(",");
        }
    } else {
        while let Some(argument_chirho) = reader_chirho.atom_chirho() {
            arguments_chirho.push((None, argument_chirho));
        }
    }
    ConstructorChirho {
        name_chirho,
        arguments_chirho,
    }
}

fn field_label_chirho(selector_chirho: NameChirho) -> FieldLabelChirho {
    FieldLabelChirho {
        fl_has_duplicate_record_fields_chirho: false,
        fl_has_field_selector_chirho: true,
        fl_selector_chirho: selector_chirho,
    }
}

fn value_type_chirho(
    names_chirho: &NamesChirho,
    scope_chirho: &ScopeChirho,
    term_chirho: &TermChirho,
) -> TypeChirho {
    with_names_chirho(names_chirho, |tc_chirho| {
        let elaborator_chirho = ElaboratorChirho {
            tc_chirho,
            names_chirho,
            scope_chirho,
        };
        zonk_tc_type_chirho(elaborator_chirho.check_chirho(term_chirho, lifted_type_kind_chirho()))
    })
}
