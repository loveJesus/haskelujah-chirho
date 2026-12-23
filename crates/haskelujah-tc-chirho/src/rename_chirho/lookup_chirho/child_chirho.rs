// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names that belong to another: methods and associated types of a class, and what an
//! export or import names with its type. `lookupSubBndrOcc` of `compiler/GHC/Rename/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{LChirho, NameChirho, RdrNameChirho, WithUserRdrChirho};

use super::unbound_chirho::{WhatLookingChirho, unbound_gre_chirho};
use super::used_chirho::DeprecationWarningsChirho;
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::TyConFlavourChirho;
use crate::rename_chirho::message_chirho::{RnMessageChirho, SubordinateChirho};
use crate::rename_chirho::reader_chirho::{GreChirho, GreInfoChirho, ParentGreChirho, pick_chirho};

/// `ChildLookupResult`.
#[derive(Clone, Debug)]
pub enum ChildLookupResultChirho {
    NameNotFoundChirho,
    /// The name is there, but belongs to these.
    IncorrectParentChirho(GreChirho, Vec<NameChirho>),
    FoundChildChirho(GreChirho),
}

/// `DisambigInfo`: what the names in scope that fit come to.
enum DisambigInfoChirho {
    NoOccurrenceChirho,
    /// One that belongs to nothing.
    UniqueOccurrenceChirho(GreChirho),
    /// One that belongs to the parent.
    DisambiguatedOccurrenceChirho(GreChirho),
    AmbiguousOccurrenceChirho(Vec<GreChirho>),
}

impl DisambigInfoChirho {
    /// `right_parent`.
    fn of_chirho(gre_chirho: GreChirho, parent_chirho: NameChirho) -> Self {
        match gre_chirho.gre_par_chirho {
            Some(own_chirho) if own_chirho == parent_chirho => {
                Self::DisambiguatedOccurrenceChirho(gre_chirho)
            }
            Some(_) => Self::NoOccurrenceChirho,
            None => Self::UniqueOccurrenceChirho(gre_chirho),
        }
    }

    /// The `Semigroup` instance.
    fn plus_chirho(self, other_chirho: Self) -> Self {
        use DisambigInfoChirho::{
            AmbiguousOccurrenceChirho as Ambiguous, DisambiguatedOccurrenceChirho as Disambiguated,
            NoOccurrenceChirho as No, UniqueOccurrenceChirho as Unique,
        };
        match (self, other_chirho) {
            (_, Disambiguated(gre_chirho)) | (Disambiguated(gre_chirho), _) => {
                Disambiguated(gre_chirho)
            }
            (No, other_chirho) => other_chirho,
            (own_chirho, No) => own_chirho,
            (Unique(a_chirho), Unique(b_chirho)) => Ambiguous(vec![a_chirho, b_chirho]),
            (Unique(a_chirho), Ambiguous(mut others_chirho)) => {
                others_chirho.insert(0, a_chirho);
                Ambiguous(others_chirho)
            }
            (Ambiguous(mut others_chirho), Unique(b_chirho)) => {
                others_chirho.push(b_chirho);
                Ambiguous(others_chirho)
            }
            (Ambiguous(mut a_chirho), Ambiguous(b_chirho)) => {
                a_chirho.extend(b_chirho);
                Ambiguous(a_chirho)
            }
        }
    }
}

impl TcMChirho<'_> {
    /// `lookupSubBndrOcc_helper`.
    pub fn lookup_child_chirho(
        self,
        must_have_parent_chirho: bool,
        warn_chirho: DeprecationWarningsChirho,
        parent_chirho: &ParentGreChirho,
        rdr_chirho: RdrNameChirho,
    ) -> ChildLookupResultChirho {
        let occ_chirho = rdr_chirho.occ_chirho();
        if parent_chirho.parent_name_chirho.is_unbound_chirho() {
            return ChildLookupResultChirho::FoundChildChirho(unbound_gre_chirho(occ_chirho));
        }
        let originals_chirho = self
            .global_rdr_chirho()
            .lookup_children_chirho(parent_chirho, occ_chirho);
        let picked_chirho = originals_chirho
            .iter()
            .filter_map(|gre_chirho| {
                if rdr_chirho.is_unqual_chirho() {
                    Some(gre_chirho.clone())
                } else {
                    pick_chirho(rdr_chirho, gre_chirho)
                }
            })
            .map(|gre_chirho| {
                DisambigInfoChirho::of_chirho(gre_chirho, parent_chirho.parent_name_chirho)
            })
            .fold(
                DisambigInfoChirho::NoOccurrenceChirho,
                DisambigInfoChirho::plus_chirho,
            );
        match picked_chirho {
            DisambigInfoChirho::UniqueOccurrenceChirho(gre_chirho) if !must_have_parent_chirho => {
                self.add_used_gre_chirho(warn_chirho, &gre_chirho);
                ChildLookupResultChirho::FoundChildChirho(gre_chirho)
            }
            DisambigInfoChirho::DisambiguatedOccurrenceChirho(gre_chirho) => {
                self.add_used_gre_chirho(warn_chirho, &gre_chirho);
                ChildLookupResultChirho::FoundChildChirho(gre_chirho)
            }
            DisambigInfoChirho::AmbiguousOccurrenceChirho(gres_chirho) => {
                self.child_clash_chirho(rdr_chirho, gres_chirho)
            }
            DisambigInfoChirho::NoOccurrenceChirho
            | DisambigInfoChirho::UniqueOccurrenceChirho(_) => {
                self.no_matching_parent_chirho(rdr_chirho, originals_chirho)
            }
        }
    }

    /// `noMatchingParentErr`.
    fn no_matching_parent_chirho(
        self,
        rdr_chirho: RdrNameChirho,
        originals_chirho: Vec<GreChirho>,
    ) -> ChildLookupResultChirho {
        let parents_chirho = originals_chirho
            .iter()
            .filter_map(|gre_chirho| gre_chirho.gre_par_chirho)
            .collect();
        match originals_chirho.as_slice() {
            [] => ChildLookupResultChirho::NameNotFoundChirho,
            [gre_chirho] => {
                ChildLookupResultChirho::IncorrectParentChirho(gre_chirho.clone(), parents_chirho)
            }
            [gre_chirho, ..]
                if originals_chirho.iter().all(GreChirho::is_field_chirho)
                    && self.xopt_chirho(ExtensionChirho::DuplicateRecordFieldsChirho) =>
            {
                ChildLookupResultChirho::IncorrectParentChirho(gre_chirho.clone(), parents_chirho)
            }
            _ => self.child_clash_chirho(rdr_chirho, originals_chirho),
        }
    }

    fn child_clash_chirho(
        self,
        rdr_chirho: RdrNameChirho,
        gres_chirho: Vec<GreChirho>,
    ) -> ChildLookupResultChirho {
        let first_chirho = gres_chirho[0].clone();
        self.add_name_clash_chirho(rdr_chirho, gres_chirho);
        ChildLookupResultChirho::FoundChildChirho(first_chirho)
    }

    /// `lookupSubBndrOcc`; the error is not reported.
    pub fn lookup_sub_bndr_chirho(
        self,
        warn_chirho: DeprecationWarningsChirho,
        parent_chirho: &ParentGreChirho,
        what_chirho: SubordinateChirho,
        rdr_chirho: RdrNameChirho,
    ) -> Result<NameChirho, RnMessageChirho> {
        if let Some(gre_chirho) = self.lookup_exact_or_orig_chirho(rdr_chirho) {
            return Ok(gre_chirho.gre_name_chirho);
        }
        match self.lookup_child_chirho(true, warn_chirho, parent_chirho, rdr_chirho) {
            ChildLookupResultChirho::FoundChildChirho(gre_chirho) => Ok(gre_chirho.gre_name_chirho),
            ChildLookupResultChirho::NameNotFoundChirho
            | ChildLookupResultChirho::IncorrectParentChirho(..) => {
                Err(RnMessageChirho::UnknownSubordinateChirho(
                    parent_chirho.parent_name_chirho,
                    what_chirho,
                    rdr_chirho,
                ))
            }
        }
    }

    /// `lookupInstDeclBndr`: a method or an associated type that an instance defines.
    pub fn lookup_inst_decl_bndr_chirho(
        self,
        class_chirho: NameChirho,
        what_chirho: SubordinateChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        if rdr_chirho.is_qual_chirho() {
            self.add_rn_err_chirho(RnMessageChirho::QualifiedBinderChirho(rdr_chirho));
        }
        self.lookup_sub_bndr_chirho(
            // The class was named, and has its own warning.
            DeprecationWarningsChirho::NoDeprecationWarningsChirho,
            &class_parent_chirho(class_chirho),
            what_chirho,
            rdr_chirho,
        )
        .unwrap_or_else(|message_chirho| {
            self.add_rn_err_chirho(message_chirho);
            NameChirho::unbound_chirho(rdr_chirho.occ_chirho())
        })
    }

    /// `lookupFamInstName`: the family of an instance, which may stand in one of a class.
    pub fn lookup_fam_inst_name_chirho(
        self,
        class_chirho: Option<NameChirho>,
        family_chirho: &LChirho<RdrNameChirho>,
    ) -> LChirho<WithUserRdrChirho> {
        self.wrap_loc_chirho(family_chirho, |tcm_chirho, rdr_chirho| {
            WithUserRdrChirho::new_chirho(
                *rdr_chirho,
                match class_chirho {
                    Some(class_chirho) => tcm_chirho.lookup_inst_decl_bndr_chirho(
                        class_chirho,
                        SubordinateChirho::AssociatedTypeOfClassChirho,
                        *rdr_chirho,
                    ),
                    None => {
                        tcm_chirho.lookup_occ_chirho(WhatLookingChirho::TyConChirho, *rdr_chirho)
                    }
                },
            )
        })
    }
}

/// `ParentGRE` of a class.
pub fn class_parent_chirho(class_chirho: NameChirho) -> ParentGreChirho {
    ParentGreChirho {
        parent_name_chirho: class_chirho,
        parent_info_chirho: GreInfoChirho::IAmTyConChirho(TyConFlavourChirho::ClassFlavourChirho),
    }
}
