// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Which names a declaration declares, as the parser leaves it: `hsLTyClDeclBinders` and
//! its relatives in `compiler/GHC/Hs/Utils.hs`. The place of a name declared so is its whole
//! declaration.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;

use haskelujah_syntax_chirho::hs_chirho::{
    ConDeclChirho, FamilyInfoChirho, ForeignDeclChirho, HsConDeclGADTDetailsChirho,
    HsConDeclRecFieldChirho, HsConDetailsChirho, HsDataDefnChirho, LChirho, LConDeclChirho,
    LTyClDeclChirho, NewOrDataChirho, PassChirho, PsChirho, RdrNameChirho, SigChirho,
    TyClDeclChirho,
};

use crate::checker_chirho::things_chirho::{TyConFlavourChirho, TypeOrDataChirho};

/// `TyDeclBinders`.
pub struct TyDeclBindersChirho {
    pub main_binder_chirho: (LChirho<RdrNameChirho>, TyConFlavourChirho<()>),
    /// Associated types.
    pub associated_chirho: Vec<(LChirho<RdrNameChirho>, TyConFlavourChirho<()>)>,
    pub op_sigs_chirho: Vec<LChirho<RdrNameChirho>>,
    pub cons_chirho: ConsWithFieldsChirho,
}

/// A constructor and the numbers of its fields, or nothing if its arguments have no names.
pub type ConWithFieldsChirho = (LChirho<RdrNameChirho>, Option<Vec<LChirho<usize>>>);

/// `LConsWithFields`: constructors, and the fields they number.
#[derive(Default)]
pub struct ConsWithFieldsChirho {
    pub cons_chirho: Vec<ConWithFieldsChirho>,
    pub fields_chirho: Vec<LChirho<RdrNameChirho>>,
}

/// `familyInfoTyConFlavour`.
pub fn family_flavour_chirho<P: PassChirho, Parent>(
    parent_chirho: Option<Parent>,
    info_chirho: &FamilyInfoChirho<P>,
) -> TyConFlavourChirho<Parent> {
    match info_chirho {
        FamilyInfoChirho::DataFamilyChirho => TyConFlavourChirho::OpenFamilyFlavourChirho(
            TypeOrDataChirho::IAmDataChirho,
            parent_chirho,
        ),
        FamilyInfoChirho::OpenTypeFamilyChirho => TyConFlavourChirho::OpenFamilyFlavourChirho(
            TypeOrDataChirho::IAmTypeChirho,
            parent_chirho,
        ),
        FamilyInfoChirho::ClosedTypeFamilyChirho(_) => {
            TyConFlavourChirho::ClosedTypeFamilyFlavourChirho
        }
    }
}

/// `hsLTyClDeclBinders`.
pub fn ty_cl_decl_binders_chirho(
    declaration_chirho: &LTyClDeclChirho<PsChirho>,
) -> TyDeclBindersChirho {
    let span_chirho = declaration_chirho.span_chirho;
    let (name_chirho, flavour_chirho) = match &declaration_chirho.node_chirho {
        TyClDeclChirho::FamDeclChirho(family_chirho) => (
            &family_chirho.name_chirho,
            family_flavour_chirho(None, &family_chirho.info_chirho),
        ),
        TyClDeclChirho::SynDeclChirho { name_chirho, .. } => {
            (name_chirho, TyConFlavourChirho::TypeSynonymFlavourChirho)
        }
        TyClDeclChirho::DataDeclChirho {
            name_chirho,
            definition_chirho,
            ..
        } => (
            name_chirho,
            match definition_chirho.constructors_chirho.new_or_data_chirho() {
                NewOrDataChirho::NewTypeChirho => TyConFlavourChirho::NewtypeFlavourChirho,
                NewOrDataChirho::DataTypeChirho => TyConFlavourChirho::DataTypeFlavourChirho,
            },
        ),
        TyClDeclChirho::ClassDeclChirho(class_chirho) => (
            &class_chirho.name_chirho,
            TyConFlavourChirho::ClassFlavourChirho,
        ),
    };
    let mut binders_chirho = TyDeclBindersChirho {
        main_binder_chirho: (
            LChirho::new_chirho(span_chirho, name_chirho.node_chirho),
            flavour_chirho,
        ),
        associated_chirho: Vec::new(),
        op_sigs_chirho: Vec::new(),
        cons_chirho: ConsWithFieldsChirho::default(),
    };
    match &declaration_chirho.node_chirho {
        TyClDeclChirho::ClassDeclChirho(class_chirho) => {
            binders_chirho.associated_chirho = class_chirho
                .families_chirho
                .iter()
                .map(|family_chirho| {
                    (
                        LChirho::new_chirho(
                            family_chirho.span_chirho,
                            family_chirho.node_chirho.name_chirho.node_chirho,
                        ),
                        family_flavour_chirho(Some(()), &family_chirho.node_chirho.info_chirho),
                    )
                })
                .collect();
            for signature_chirho in &class_chirho.signatures_chirho {
                if let SigChirho::ClassOpSigChirho {
                    is_default_chirho: false,
                    names_chirho,
                    ..
                } = &signature_chirho.node_chirho
                {
                    binders_chirho
                        .op_sigs_chirho
                        .extend(names_chirho.iter().map(|name_chirho| {
                            LChirho::new_chirho(
                                signature_chirho.span_chirho,
                                name_chirho.node_chirho,
                            )
                        }));
                }
            }
        }
        TyClDeclChirho::DataDeclChirho {
            definition_chirho, ..
        } => binders_chirho.cons_chirho = data_defn_binders_chirho(definition_chirho),
        TyClDeclChirho::FamDeclChirho(_) | TyClDeclChirho::SynDeclChirho { .. } => {}
    }
    binders_chirho
}

/// `hsDataDefnBinders`.
pub fn data_defn_binders_chirho(
    definition_chirho: &HsDataDefnChirho<PsChirho>,
) -> ConsWithFieldsChirho {
    con_decls_binders_chirho(definition_chirho.constructors_chirho.as_slice_chirho())
}

/// `hsConDeclsBinders`: a field that several constructors have is one field.
pub fn con_decls_binders_chirho(
    constructors_chirho: &[LConDeclChirho<PsChirho>],
) -> ConsWithFieldsChirho {
    let mut all_chirho = ConsWithFieldsChirho::default();
    let mut numbers_chirho: HashMap<RdrNameChirho, usize> = HashMap::new();
    for constructor_chirho in constructors_chirho {
        let mut number_all_chirho = |fields_chirho: &LChirho<
            Vec<LChirho<HsConDeclRecFieldChirho<PsChirho>>>,
        >| {
            let mut own_chirho: Vec<LChirho<usize>> = fields_chirho
                .node_chirho
                .iter()
                .flat_map(|field_chirho| &field_chirho.node_chirho.names_chirho)
                // From the last to the first, as GHC folds them: where a field is written
                // twice its place is the last one.
                .rev()
                .map(|name_chirho| {
                    let rdr_chirho = name_chirho.node_chirho.label_chirho.node_chirho;
                    let number_chirho = *numbers_chirho.entry(rdr_chirho).or_insert_with(|| {
                        all_chirho
                            .fields_chirho
                            .push(LChirho::new_chirho(name_chirho.span_chirho, rdr_chirho));
                        all_chirho.fields_chirho.len() - 1
                    });
                    LChirho::new_chirho(name_chirho.span_chirho, number_chirho)
                })
                .collect();
            own_chirho.reverse();
            own_chirho
        };
        let span_chirho = constructor_chirho.span_chirho;
        match &constructor_chirho.node_chirho {
            ConDeclChirho::ConDeclGADTChirho {
                names_chirho,
                args_chirho,
                ..
            } => {
                let fields_chirho = match args_chirho {
                    HsConDeclGADTDetailsChirho::RecConGADTChirho(fields_chirho) => {
                        Some(number_all_chirho(fields_chirho))
                    }
                    HsConDeclGADTDetailsChirho::PrefixConGADTChirho(args_chirho) => {
                        args_chirho.is_empty().then(Vec::new)
                    }
                };
                all_chirho
                    .cons_chirho
                    .extend(names_chirho.iter().map(|name_chirho| {
                        (
                            LChirho::new_chirho(span_chirho, name_chirho.node_chirho),
                            fields_chirho.clone(),
                        )
                    }));
            }
            ConDeclChirho::ConDeclH98Chirho {
                name_chirho,
                args_chirho,
                ..
            } => {
                let fields_chirho = match args_chirho {
                    HsConDetailsChirho::RecConChirho(fields_chirho) => {
                        Some(number_all_chirho(fields_chirho))
                    }
                    HsConDetailsChirho::PrefixConChirho(args_chirho) => {
                        args_chirho.is_empty().then(Vec::new)
                    }
                    HsConDetailsChirho::InfixConChirho(..) => None,
                };
                all_chirho.cons_chirho.push((
                    LChirho::new_chirho(span_chirho, name_chirho.node_chirho),
                    fields_chirho,
                ));
            }
        }
    }
    all_chirho
}

/// `hsForeignDeclsBinders`.
pub fn foreign_binders_chirho(
    foreigns_chirho: &[LChirho<ForeignDeclChirho<PsChirho>>],
) -> Vec<LChirho<RdrNameChirho>> {
    foreigns_chirho
        .iter()
        .filter_map(|foreign_chirho| match &foreign_chirho.node_chirho {
            ForeignDeclChirho::ForeignImportChirho { name_chirho, .. } => Some(
                LChirho::new_chirho(foreign_chirho.span_chirho, name_chirho.node_chirho),
            ),
            ForeignDeclChirho::ForeignExportChirho { .. } => None,
        })
        .collect()
}
