// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the renamer knows of a thing in scope beyond its name: `GREInfo`
//! (`compiler/GHC/Types/GREInfo.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use crate::checker_chirho::environment_chirho::lookup_global_chirho;
use crate::checker_chirho::things_chirho::{
    ConLikeChirho, FieldLabelChirho, IdDetailsChirho, RecSelParentChirho, TyConFlavourChirho,
    TyThingChirho,
};

/// `GREInfo`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GreInfoChirho {
    VanillaChirho,
    /// A name that was not found, put in scope so that it is reported once.
    UnboundGreChirho,
    IAmTyConChirho(TyConFlavourChirho<NameChirho>),
    IAmConLikeChirho(ConInfoChirho),
    IAmRecFieldChirho(RecFieldInfoChirho),
}

/// `ConInfo`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConInfoChirho {
    pub con_like_info_chirho: ConLikeInfoChirho,
    pub con_field_info_chirho: ConFieldInfoChirho,
}

/// `ConLikeInfo`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConLikeInfoChirho {
    /// With all the constructors of its type.
    ConIsDataChirho(Vec<NameChirho>),
    ConIsPatSynChirho,
}

/// `ConFieldInfo`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConFieldInfoChirho {
    ConHasRecordFieldsChirho(Vec<FieldLabelChirho>),
    ConHasPositionalArgsChirho,
    ConIsNullaryChirho,
}

impl ConInfoChirho {
    /// `mkConInfo`, from how many arguments the constructor takes and its fields.
    pub fn new_chirho(
        con_like_info_chirho: ConLikeInfoChirho,
        arity_chirho: usize,
        fields_chirho: Vec<FieldLabelChirho>,
    ) -> Self {
        Self {
            con_like_info_chirho,
            con_field_info_chirho: if arity_chirho == 0 {
                ConFieldInfoChirho::ConIsNullaryChirho
            } else if fields_chirho.is_empty() {
                ConFieldInfoChirho::ConHasPositionalArgsChirho
            } else {
                ConFieldInfoChirho::ConHasRecordFieldsChirho(fields_chirho)
            },
        }
    }

    /// `conInfoFields`.
    pub fn fields_chirho(&self) -> &[FieldLabelChirho] {
        match &self.con_field_info_chirho {
            ConFieldInfoChirho::ConHasRecordFieldsChirho(fields_chirho) => fields_chirho,
            ConFieldInfoChirho::ConHasPositionalArgsChirho
            | ConFieldInfoChirho::ConIsNullaryChirho => &[],
        }
    }

    /// `conLikeConInfo`.
    pub fn of_con_like_chirho(con_chirho: ConLikeChirho) -> Self {
        let con_like_info_chirho = match con_chirho {
            ConLikeChirho::RealDataConChirho(con_chirho) => ConLikeInfoChirho::ConIsDataChirho(
                con_chirho
                    .ty_con_chirho()
                    .ty_con_data_cons_chirho()
                    .iter()
                    .map(|con_chirho| con_chirho.name_chirho())
                    .collect(),
            ),
            ConLikeChirho::PatSynConChirho(_) => ConLikeInfoChirho::ConIsPatSynChirho,
        };
        Self::new_chirho(
            con_like_info_chirho,
            con_chirho.arity_chirho(),
            con_chirho.field_labels_chirho().to_vec(),
        )
    }
}

/// `ConLikeName`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConLikeNameChirho {
    DataConNameChirho(NameChirho),
    PatSynNameChirho(NameChirho),
}

impl ConLikeNameChirho {
    pub fn name_chirho(self) -> NameChirho {
        match self {
            Self::DataConNameChirho(name_chirho) | Self::PatSynNameChirho(name_chirho) => {
                name_chirho
            }
        }
    }

    /// `conLikeConLikeName`.
    pub fn of_con_like_chirho(con_chirho: ConLikeChirho) -> Self {
        match con_chirho {
            ConLikeChirho::RealDataConChirho(con_chirho) => {
                Self::DataConNameChirho(con_chirho.name_chirho())
            }
            ConLikeChirho::PatSynConChirho(pat_chirho) => {
                Self::PatSynNameChirho(pat_chirho.name_chirho())
            }
        }
    }
}

/// `RecFieldInfo`: a field, and which constructors have it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RecFieldInfoChirho {
    pub rec_field_label_chirho: FieldLabelChirho,
    pub rec_field_cons_chirho: Vec<ConLikeNameChirho>,
}

/// `tyThingGREInfo` of what an imported name stands for. A name that nothing is known of,
/// as one that only documentation mentions, is a plain one.
pub fn imported_info_chirho(name_chirho: NameChirho) -> GreInfoChirho {
    match lookup_global_chirho(name_chirho) {
        Some(thing_chirho) => ty_thing_info_chirho(thing_chirho),
        None => GreInfoChirho::VanillaChirho,
    }
}

/// `tyThingGREInfo`.
pub fn ty_thing_info_chirho(thing_chirho: TyThingChirho) -> GreInfoChirho {
    match thing_chirho {
        TyThingChirho::AConLikeChirho(con_chirho) => {
            GreInfoChirho::IAmConLikeChirho(ConInfoChirho::of_con_like_chirho(con_chirho))
        }
        TyThingChirho::ATyConChirho(con_chirho) => {
            GreInfoChirho::IAmTyConChirho(named_flavour_chirho(con_chirho.ty_con_flavour_chirho()))
        }
        TyThingChirho::ACoAxiomChirho(_) => GreInfoChirho::VanillaChirho,
        TyThingChirho::AnIdChirho(id_chirho) => match id_chirho.details_chirho() {
            IdDetailsChirho::RecSelIdChirho {
                sel_tycon_chirho,
                sel_field_label_chirho,
                ..
            } => GreInfoChirho::IAmRecFieldChirho(RecFieldInfoChirho {
                rec_field_label_chirho: sel_field_label_chirho,
                rec_field_cons_chirho: cons_with_field_chirho(
                    sel_tycon_chirho,
                    sel_field_label_chirho,
                ),
            }),
            _ => GreInfoChirho::VanillaChirho,
        },
    }
}

fn cons_with_field_chirho(
    parent_chirho: RecSelParentChirho,
    label_chirho: FieldLabelChirho,
) -> Vec<ConLikeNameChirho> {
    parent_chirho
        .cons_chirho()
        .into_iter()
        .filter(|con_chirho| {
            con_chirho
                .field_labels_chirho()
                .iter()
                .any(|own_chirho| own_chirho.fl_label_chirho() == label_chirho.fl_label_chirho())
        })
        .map(ConLikeNameChirho::of_con_like_chirho)
        .collect()
}

/// `fmap tyConName`: the class of an associated family by its name.
pub fn named_flavour_chirho(flavour_chirho: TyConFlavourChirho) -> TyConFlavourChirho<NameChirho> {
    use TyConFlavourChirho as F;
    match flavour_chirho {
        F::ClassFlavourChirho => F::ClassFlavourChirho,
        F::TupleFlavourChirho(boxity_chirho) => F::TupleFlavourChirho(boxity_chirho),
        F::SumFlavourChirho => F::SumFlavourChirho,
        F::DataTypeFlavourChirho => F::DataTypeFlavourChirho,
        F::NewtypeFlavourChirho => F::NewtypeFlavourChirho,
        F::AbstractTypeFlavourChirho => F::AbstractTypeFlavourChirho,
        F::OpenFamilyFlavourChirho(sort_chirho, parent_chirho) => F::OpenFamilyFlavourChirho(
            sort_chirho,
            parent_chirho.map(|class_chirho| class_chirho.name_chirho()),
        ),
        F::ClosedTypeFamilyFlavourChirho => F::ClosedTypeFamilyFlavourChirho,
        F::TypeSynonymFlavourChirho => F::TypeSynonymFlavourChirho,
        F::BuiltInTypeFlavourChirho => F::BuiltInTypeFlavourChirho,
        F::PromotedDataConFlavourChirho => F::PromotedDataConFlavourChirho,
    }
}
