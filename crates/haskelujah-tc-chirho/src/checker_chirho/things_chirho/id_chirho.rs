// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Term variables and what the compiler knows of them: `Id` of `compiler/GHC/Types/Var.hs`
//! and `IdDetails` of `compiler/GHC/Types/Id/Info.hs`. What GHC keeps on an id for its
//! optimiser (unfoldings, strictness, the marks of worker functions) is left out.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, SymbolChirho};

use super::builtin_chirho::many_ty_chirho;
use super::class_chirho::ClassChirho;
use super::con_like_chirho::ConLikeChirho;
use super::data_con_chirho::DataConChirho;
use super::names_chirho::FieldLabelChirho;
use super::pat_syn_chirho::PatSynChirho;
use super::ty_con_chirho::TyConChirho;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{MultChirho, TypeChirho};

/// `RecSelParent`: what a record selector takes apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecSelParentChirho {
    RecSelDataChirho(TyConChirho),
    RecSelPatSynChirho(PatSynChirho),
}

/// `RecSelInfo`: which constructors of the parent have the field.
#[derive(Clone, Debug, Default)]
pub struct RecSelInfoChirho {
    pub rsi_def_chirho: Vec<ConLikeChirho>,
    pub rsi_undef_chirho: Vec<ConLikeChirho>,
}

impl RecSelParentChirho {
    /// `recSelParentCons`.
    pub fn cons_chirho(self) -> Vec<ConLikeChirho> {
        match self {
            // A data family's own type constructor has none.
            Self::RecSelDataChirho(con_chirho) => con_chirho
                .ty_con_data_cons_chirho()
                .iter()
                .map(|con_chirho| ConLikeChirho::RealDataConChirho(*con_chirho))
                .collect(),
            Self::RecSelPatSynChirho(pat_chirho) => {
                vec![ConLikeChirho::PatSynConChirho(pat_chirho)]
            }
        }
    }

    /// `recSelFirstConName`: the constructor whose name a field's name space carries.
    pub fn first_con_name_chirho(self) -> Option<NameChirho> {
        self.cons_chirho()
            .first()
            .map(|con_chirho| con_chirho.name_chirho())
    }
}

/// `conLikesRecSelInfo`: the constructors that have all of the fields, and the others.
pub fn con_likes_rec_sel_info_chirho(
    cons_chirho: &[ConLikeChirho],
    fields_chirho: &[SymbolChirho],
) -> RecSelInfoChirho {
    let (rsi_def_chirho, rsi_undef_chirho) = cons_chirho.iter().partition(|con_chirho| {
        let labels_chirho = con_chirho.field_labels_chirho();
        fields_chirho.iter().all(|field_chirho| {
            labels_chirho
                .iter()
                .any(|label_chirho| label_chirho.fl_label_chirho() == *field_chirho)
        })
    });
    RecSelInfoChirho {
        rsi_def_chirho,
        rsi_undef_chirho,
    }
}

/// `IdDetails`.
#[derive(Clone, Copy, Debug)]
pub enum IdDetailsChirho {
    VanillaIdChirho,
    RecSelIdChirho {
        sel_tycon_chirho: RecSelParentChirho,
        /// The field's type mentions an existential, so it cannot be a function.
        sel_naughty_chirho: bool,
        sel_field_label_chirho: FieldLabelChirho,
    },
    DataConWorkIdChirho(DataConChirho),
    DataConWrapIdChirho(DataConChirho),
    /// A class's method, or the way to one of its superclasses.
    ClassOpIdChirho(ClassChirho),
    /// An instance's dictionary function.
    DFunIdChirho,
}

struct IdDataChirho {
    name_chirho: NameChirho,
    type_chirho: LazyChirho<TypeChirho>,
    details_chirho: LazyChirho<IdDetailsChirho>,
    /// How often a local variable may be used; nothing for a global one, which is free.
    mult_chirho: Option<MultChirho>,
}

/// `Id`: a term variable, equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct IdChirho(&'static IdDataChirho);

impl IdChirho {
    /// `mkGlobalId`.
    pub fn new_global_chirho(
        name_chirho: NameChirho,
        details_chirho: LazyChirho<IdDetailsChirho>,
        type_chirho: LazyChirho<TypeChirho>,
    ) -> Self {
        Self::make_chirho(name_chirho, details_chirho, type_chirho, None)
    }

    /// `mkExportedVanillaId`.
    pub fn new_vanilla_global_chirho(name_chirho: NameChirho, type_chirho: TypeChirho) -> Self {
        Self::new_global_chirho(
            name_chirho,
            LazyChirho::ready_chirho(IdDetailsChirho::VanillaIdChirho),
            LazyChirho::ready_chirho(type_chirho),
        )
    }

    /// `mkLocalId`.
    pub fn new_local_chirho(
        name_chirho: NameChirho,
        mult_chirho: MultChirho,
        type_chirho: TypeChirho,
    ) -> Self {
        Self::make_chirho(
            name_chirho,
            LazyChirho::ready_chirho(IdDetailsChirho::VanillaIdChirho),
            LazyChirho::ready_chirho(type_chirho),
            Some(mult_chirho),
        )
    }

    fn make_chirho(
        name_chirho: NameChirho,
        details_chirho: LazyChirho<IdDetailsChirho>,
        type_chirho: LazyChirho<TypeChirho>,
        mult_chirho: Option<MultChirho>,
    ) -> Self {
        Self(Box::leak(Box::new(IdDataChirho {
            name_chirho,
            type_chirho,
            details_chirho,
            mult_chirho,
        })))
    }

    /// `setIdType`: the same variable at another type.
    pub fn set_type_chirho(self, type_chirho: TypeChirho) -> Self {
        Self::make_chirho(
            self.name_chirho(),
            LazyChirho::ready_chirho(self.details_chirho()),
            LazyChirho::ready_chirho(type_chirho),
            self.0.mult_chirho,
        )
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.name_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.name_chirho.unique_chirho()
    }

    /// `idType`.
    pub fn type_chirho(self) -> TypeChirho {
        *self.0.type_chirho
    }

    /// `idMult`.
    pub fn mult_chirho(self) -> MultChirho {
        self.0.mult_chirho.unwrap_or_else(many_ty_chirho)
    }

    pub fn is_local_chirho(self) -> bool {
        self.0.mult_chirho.is_some()
    }

    pub fn details_chirho(self) -> IdDetailsChirho {
        *self.0.details_chirho
    }

    /// `isRecordSelector`.
    pub fn is_record_selector_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            IdDetailsChirho::RecSelIdChirho { .. }
        )
    }

    /// `isNaughtyRecordSelector`.
    pub fn is_naughty_record_selector_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            IdDetailsChirho::RecSelIdChirho {
                sel_naughty_chirho: true,
                ..
            }
        )
    }

    /// `sel_cons`: which constructors have the field this selects.
    pub fn rec_sel_info_chirho(self) -> Option<RecSelInfoChirho> {
        match self.details_chirho() {
            IdDetailsChirho::RecSelIdChirho {
                sel_tycon_chirho,
                sel_field_label_chirho,
                ..
            } => Some(con_likes_rec_sel_info_chirho(
                &sel_tycon_chirho.cons_chirho(),
                &[sel_field_label_chirho.fl_label_chirho()],
            )),
            _ => None,
        }
    }

    /// `isDataConId_maybe`: the constructor whose worker or wrapper it is.
    pub fn data_con_maybe_chirho(self) -> Option<DataConChirho> {
        match self.details_chirho() {
            IdDetailsChirho::DataConWorkIdChirho(con_chirho)
            | IdDetailsChirho::DataConWrapIdChirho(con_chirho) => Some(con_chirho),
            _ => None,
        }
    }

    /// `isClassOpId_maybe`.
    pub fn class_op_maybe_chirho(self) -> Option<ClassChirho> {
        match self.details_chirho() {
            IdDetailsChirho::ClassOpIdChirho(class_chirho) => Some(class_chirho),
            _ => None,
        }
    }

    pub fn is_dfun_id_chirho(self) -> bool {
        matches!(self.details_chirho(), IdDetailsChirho::DFunIdChirho)
    }

    /// `isImplicitId`: it comes with a type or a class.
    pub fn is_implicit_id_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            IdDetailsChirho::DataConWorkIdChirho(_)
                | IdDetailsChirho::DataConWrapIdChirho(_)
                | IdDetailsChirho::ClassOpIdChirho(_)
        )
    }
}

impl PartialEq for IdChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for IdChirho {}

impl Hash for IdChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for IdChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
