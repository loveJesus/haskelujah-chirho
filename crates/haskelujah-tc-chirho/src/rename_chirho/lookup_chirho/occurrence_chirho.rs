// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names where they are used: `lookupOccRn` and its relatives in
//! `compiler/GHC/Rename/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_syntax_chirho::hs_chirho::{LChirho, NameChirho, NameSpaceChirho, RdrNameChirho};

use super::unbound_chirho::{WhatLookingChirho, WhereLookingChirho};
use super::used_chirho::DeprecationWarningsChirho;
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::TyConKeyChirho;
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::reader_chirho::{FieldsOrSelectorsChirho, GreChirho, WhichGresChirho};

const WANT_NORMAL_CHIRHO: WhichGresChirho = WhichGresChirho::RelevantGresChirho {
    include_field_selectors_chirho: FieldsOrSelectorsChirho::WantNormalChirho,
    lookup_variables_for_fields_chirho: false,
    lookup_ty_cons_as_well_chirho: false,
};

impl TcMChirho<'_> {
    /// `lookupGreRn_maybe`: the one name in scope at the top level that this can mean.
    /// Several are an error, and the first is taken.
    pub fn lookup_gre_chirho(
        self,
        which_chirho: WhichGresChirho,
        rdr_chirho: RdrNameChirho,
    ) -> Option<GreChirho> {
        let mut gres_chirho = self
            .global_rdr_chirho()
            .lookup_rdr_chirho(rdr_chirho, which_chirho);
        match gres_chirho.len() {
            0 => None,
            1 => {
                let gre_chirho = gres_chirho.remove(0);
                self.add_used_gre_chirho(
                    DeprecationWarningsChirho::AllDeprecationWarningsChirho,
                    &gre_chirho,
                );
                Some(gre_chirho)
            }
            _ => {
                let first_chirho = gres_chirho[0].clone();
                self.add_name_clash_chirho(rdr_chirho, gres_chirho);
                Some(first_chirho)
            }
        }
    }

    /// `lookupGlobalOccRn_maybe`.
    pub fn lookup_global_occ_maybe_chirho(
        self,
        which_chirho: WhichGresChirho,
        rdr_chirho: RdrNameChirho,
    ) -> Option<GreChirho> {
        match self.exact_or_orig_chirho(rdr_chirho) {
            Some(found_chirho) => found_chirho.ok(),
            None => self.lookup_gre_chirho(which_chirho, rdr_chirho),
        }
    }

    /// `lookupOccRn_maybe`: a local name, or else one of the top level.
    pub fn lookup_occ_maybe_chirho(self, rdr_chirho: RdrNameChirho) -> Option<GreChirho> {
        self.lookup_local_chirho(rdr_chirho)
            .map(|name_chirho| GreChirho::local_vanilla_chirho(None, name_chirho))
            .or_else(|| self.lookup_global_occ_maybe_chirho(WANT_NORMAL_CHIRHO, rdr_chirho))
    }

    /// `lookupSameOccRn_maybe`: only in the name space it is written in.
    pub fn lookup_same_occ_maybe_chirho(self, rdr_chirho: RdrNameChirho) -> Option<NameChirho> {
        self.lookup_local_chirho(rdr_chirho).or_else(|| {
            Some(
                self.lookup_global_occ_maybe_chirho(
                    WhichGresChirho::SameNameSpaceChirho,
                    rdr_chirho,
                )?
                .gre_name_chirho,
            )
        })
    }

    /// `lookupOccRn`.
    pub fn lookup_occ_chirho(
        self,
        what_chirho: WhatLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        self.lookup_occ_maybe_chirho(rdr_chirho).map_or_else(
            || self.report_unbound_chirho(what_chirho, rdr_chirho),
            |gre_chirho| gre_chirho.gre_name_chirho,
        )
    }

    /// `lookupLocatedOccRn`.
    pub fn lookup_located_occ_chirho(
        self,
        what_chirho: WhatLookingChirho,
        located_chirho: &LChirho<RdrNameChirho>,
    ) -> LChirho<NameChirho> {
        self.wrap_loc_chirho(located_chirho, |tcm_chirho, rdr_chirho| {
            tcm_chirho.lookup_occ_chirho(what_chirho, *rdr_chirho)
        })
    }

    /// `lookupOccRnConstr`: a constructor; or a type of its name, for a better message.
    pub fn lookup_occ_constr_chirho(self, rdr_chirho: RdrNameChirho) -> NameChirho {
        self.lookup_occ_maybe_chirho(rdr_chirho)
            .or_else(|| self.lookup_promoted_chirho(rdr_chirho))
            .map_or_else(
                || self.report_unbound_chirho(WhatLookingChirho::ConLikeChirho, rdr_chirho),
                |gre_chirho| gre_chirho.gre_name_chirho,
            )
    }

    /// `lookupLocalOccRn`: only names bound in a scope around.
    pub fn lookup_local_occ_chirho(self, rdr_chirho: RdrNameChirho) -> NameChirho {
        self.lookup_local_chirho(rdr_chirho).unwrap_or_else(|| {
            self.unbound_name_chirho(
                WhatLookingChirho::TermVariableChirho,
                WhereLookingChirho::LocalOnlyChirho,
                rdr_chirho,
            )
        })
    }

    /// `lookupGlobalOccRn`, of the names a source can write.
    pub fn lookup_global_occ_chirho(
        self,
        what_chirho: WhatLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        if let Some(gre_chirho) = self.lookup_exact_or_orig_chirho(rdr_chirho) {
            return gre_chirho.gre_name_chirho;
        }
        self.lookup_gre_chirho(WANT_NORMAL_CHIRHO, rdr_chirho)
            .map_or_else(
                || {
                    self.unbound_name_chirho(
                        what_chirho,
                        WhereLookingChirho::GlobalChirho,
                        rdr_chirho,
                    )
                },
                |gre_chirho| gre_chirho.gre_name_chirho,
            )
    }

    /// `lookupExprOccRn`: nothing if the name is not in scope. The name may be a type's.
    pub fn lookup_expr_occ_chirho(self, rdr_chirho: RdrNameChirho) -> Option<GreChirho> {
        self.lookup_occ_maybe_chirho(rdr_chirho)
            .or_else(|| self.lookup_promoted_chirho(rdr_chirho))
    }

    /// `lookup_promoted`.
    fn lookup_promoted_chirho(self, rdr_chirho: RdrNameChirho) -> Option<GreChirho> {
        self.lookup_occ_maybe_chirho(rdr_chirho.promote_chirho()?)
    }

    /// `lookupTypeOccRn`.
    pub fn lookup_type_occ_chirho(self, rdr_chirho: RdrNameChirho) -> NameChirho {
        if let Some(gre_chirho) = self.lookup_occ_maybe_chirho(rdr_chirho) {
            return gre_chirho.gre_name_chirho;
        }
        if rdr_chirho.space_chirho() == NameSpaceChirho::TcClsNameChirho
            && rdr_chirho.text_chirho() == "~"
        {
            self.warn_chirho(
                WarningFlagChirho::TypeEqualityOutOfScopeChirho,
                RnMessageChirho::TypeEqualityOutOfScopeChirho,
            );
            return TyConKeyChirho::EqKeyChirho.name_chirho();
        }
        self.lookup_demoted_chirho(rdr_chirho)
    }

    /// `lookup_demoted`: a data constructor or a term where a type is written.
    fn lookup_demoted_chirho(self, rdr_chirho: RdrNameChirho) -> NameChirho {
        let what_chirho = WhatLookingChirho::TypeChirho;
        let anywhere_chirho = WhereLookingChirho::AnywhereChirho;
        if let Some(demoted_chirho) = rdr_chirho.demote_tc_cls_chirho() {
            if self.xopt_chirho(ExtensionChirho::DataKindsChirho)
                && let Some(gre_chirho) = self.lookup_occ_maybe_chirho(demoted_chirho)
            {
                return gre_chirho.gre_name_chirho;
            }
        } else if let Some(demoted_chirho) = rdr_chirho.demote_tv_chirho() {
            if rdr_chirho.is_qual_chirho() {
                // Type variables have no qualified names, so this must be a term.
                let is_term_chirho = self
                    .lookup_global_occ_maybe_chirho(WANT_NORMAL_CHIRHO, demoted_chirho)
                    .is_some();
                self.add_rn_err_chirho(if is_term_chirho {
                    RnMessageChirho::TermNameInTypeChirho(demoted_chirho)
                } else {
                    RnMessageChirho::NotInScopeChirho(demoted_chirho)
                });
                return NameChirho::unbound_chirho(rdr_chirho.occ_chirho());
            }
            if rdr_chirho.is_unqual_chirho()
                && self.xopt_chirho(ExtensionChirho::RequiredTypeArgumentsChirho)
            {
                if let Some(gre_chirho) = self.lookup_occ_maybe_chirho(demoted_chirho) {
                    return gre_chirho.gre_name_chirho;
                }
                return self.unbound_name_chirho(
                    WhatLookingChirho::AnythingChirho,
                    anywhere_chirho,
                    rdr_chirho,
                );
            }
        }
        self.unbound_name_chirho(what_chirho, anywhere_chirho, rdr_chirho)
    }

    /// `lookupGreAvailRn`: for exports and imports; several are an error and no answer.
    pub fn lookup_gre_avail_chirho(
        self,
        what_chirho: WhatLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> Option<GreChirho> {
        let mut gres_chirho = self
            .global_rdr_chirho()
            .lookup_rdr_chirho(rdr_chirho, WANT_NORMAL_CHIRHO);
        match gres_chirho.len() {
            0 => {
                self.unbound_name_chirho(what_chirho, WhereLookingChirho::GlobalChirho, rdr_chirho);
                None
            }
            1 => {
                let gre_chirho = gres_chirho.remove(0);
                self.add_used_gre_chirho(
                    DeprecationWarningsChirho::ExportDeprecationWarningsChirho,
                    &gre_chirho,
                );
                Some(gre_chirho)
            }
            _ => {
                self.add_name_clash_chirho(rdr_chirho, gres_chirho);
                None
            }
        }
    }

    /// `addNameClashErrRn`. A clash between declarations of this module is left out,
    /// because there is a message about the declarations themselves.
    pub fn add_name_clash_chirho(self, rdr_chirho: RdrNameChirho, gres_chirho: Vec<GreChirho>) {
        let (fields_chirho, others_chirho): (Vec<&GreChirho>, Vec<&GreChirho>) = gres_chirho
            .iter()
            .partition(|gre_chirho| gre_chirho.is_field_chirho());
        let can_skip_chirho = others_chirho.len() >= 2
            || fields_chirho.first().is_some_and(|field_chirho| {
                (fields_chirho.len() >= 2 && !field_chirho.is_duplicate_field_chirho())
                    || (!others_chirho.is_empty()
                        && !field_chirho.is_field_without_selector_chirho())
            });
        if can_skip_chirho
            && gres_chirho
                .iter()
                .all(|gre_chirho| gre_chirho.gre_lcl_chirho)
        {
            return;
        }
        self.add_rn_err_chirho(RnMessageChirho::AmbiguousNameChirho(
            rdr_chirho,
            gres_chirho,
        ));
    }
}
