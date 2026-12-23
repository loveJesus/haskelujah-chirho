// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names that a signature, a pragma or a role annotation is about: they have to be bound
//! beside it. `HsSigCtxt` and `lookupBindGroupOcc` of `compiler/GHC/Rename/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;

use haskelujah_syntax_chirho::hs_chirho::{
    LChirho, NameChirho, NameSpaceChirho, NamespaceSpecifierChirho, OccNameChirho, RdrNameChirho,
    external_name_chirho,
};

use super::child_chirho::class_parent_chirho;
use super::used_chirho::DeprecationWarningsChirho;
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::message_chirho::{RnMessageChirho, SigLikeChirho, SubordinateChirho};
use crate::rename_chirho::reader_chirho::{
    FieldsOrSelectorsChirho, NameSetChirho, WhichGresChirho,
};

/// `HsSigCtxt`: where a signature stands, and the names it can be about.
#[derive(Clone, Debug)]
pub enum HsSigCtxtChirho {
    /// At the top; what the module binds.
    TopSigCtxtChirho(NameSetChirho),
    LocalBindCtxtChirho(NameSetChirho),
    /// In a class declaration.
    ClsDeclCtxtChirho(NameChirho),
    /// In an instance; the methods it defines.
    InstDeclCtxtChirho(HashMap<OccNameChirho, NameChirho>),
    /// In an `.hs-boot` file, where a signature needs no binding.
    HsBootCtxtChirho(NameSetChirho),
    RoleAnnotCtxtChirho(NameSetChirho),
}

/// `coveredByNamespaceSpecifier`.
pub fn covered_by_chirho(
    specifier_chirho: NamespaceSpecifierChirho,
    space_chirho: NameSpaceChirho,
) -> bool {
    match specifier_chirho {
        NamespaceSpecifierChirho::NoNamespaceSpecifierChirho => true,
        NamespaceSpecifierChirho::TypeNamespaceSpecifierChirho => {
            space_chirho.is_tc_cls_chirho() || space_chirho.is_tv_chirho()
        }
        NamespaceSpecifierChirho::DataNamespaceSpecifierChirho => {
            space_chirho.is_value_level_chirho()
        }
    }
}

impl TcMChirho<'_> {
    /// `lookupSigCtxtOccRn`, and `lookupSigOccRn`.
    pub fn lookup_sig_occ_chirho(
        self,
        ctxt_chirho: &HsSigCtxtChirho,
        what_chirho: SigLikeChirho,
        located_chirho: &LChirho<RdrNameChirho>,
    ) -> LChirho<NameChirho> {
        self.wrap_loc_chirho(located_chirho, |tcm_chirho, rdr_chirho| {
            let found_chirho = tcm_chirho.lookup_bind_group_occ_chirho(
                ctxt_chirho,
                what_chirho,
                *rdr_chirho,
                false,
                NamespaceSpecifierChirho::NoNamespaceSpecifierChirho,
            );
            match found_chirho {
                Ok(names_chirho) => names_chirho[0],
                Err(message_chirho) => {
                    tcm_chirho.add_rn_err_chirho(message_chirho);
                    NameChirho::unbound_chirho(rdr_chirho.occ_chirho())
                }
            }
        })
    }

    /// `lookupBindGroupOcc`: at least one name, or why there is none; the error is not
    /// reported.
    pub fn lookup_bind_group_occ_chirho(
        self,
        ctxt_chirho: &HsSigCtxtChirho,
        what_chirho: SigLikeChirho,
        rdr_chirho: RdrNameChirho,
        also_try_ty_cons_chirho: bool,
        specifier_chirho: NamespaceSpecifierChirho,
    ) -> Result<Vec<NameChirho>, RnMessageChirho> {
        let relevant_chirho = WhichGresChirho::RelevantGresChirho {
            include_field_selectors_chirho: FieldsOrSelectorsChirho::WantBothChirho,
            lookup_variables_for_fields_chirho: true,
            lookup_ty_cons_as_well_chirho: also_try_ty_cons_chirho,
        };
        let occ_chirho = rdr_chirho.occ_chirho();
        match rdr_chirho {
            RdrNameChirho::ExactChirho(name_chirho) => {
                let gre_chirho = self.lookup_exact_chirho(name_chirho)?;
                return if relevant_chirho.is_relevant_chirho(occ_chirho.space_chirho, &gre_chirho) {
                    Ok(vec![gre_chirho.gre_name_chirho])
                } else {
                    Err(RnMessageChirho::NoExactNameChirho(
                        gre_chirho.gre_name_chirho,
                    ))
                };
            }
            RdrNameChirho::OrigChirho(module_chirho, occ_chirho) => {
                return Ok(vec![external_name_chirho(module_chirho, occ_chirho)]);
            }
            RdrNameChirho::QualChirho(..) | RdrNameChirho::UnqualChirho(_) => {}
        }
        let missing_chirho = || RnMessageChirho::MissingBindingChirho(what_chirho, rdr_chirho);
        match ctxt_chirho {
            HsSigCtxtChirho::TopSigCtxtChirho(names_chirho)
            | HsSigCtxtChirho::HsBootCtxtChirho(names_chirho)
            | HsSigCtxtChirho::RoleAnnotCtxtChirho(names_chirho) => {
                let found_chirho: Vec<NameChirho> = self
                    .global_rdr_chirho()
                    .lookup_occ_chirho(occ_chirho, relevant_chirho)
                    .into_iter()
                    .map(|gre_chirho| gre_chirho.gre_name_chirho)
                    .filter(|name_chirho| {
                        covered_by_chirho(specifier_chirho, name_chirho.occ_chirho().space_chirho)
                            && names_chirho.contains_chirho(*name_chirho)
                    })
                    .collect();
                if found_chirho.is_empty() {
                    Err(missing_chirho())
                } else {
                    Ok(found_chirho)
                }
            }
            HsSigCtxtChirho::LocalBindCtxtChirho(names_chirho) => self
                .lookup_local_chirho(rdr_chirho)
                .filter(|name_chirho| names_chirho.contains_chirho(*name_chirho))
                .map(|name_chirho| vec![name_chirho])
                .ok_or_else(missing_chirho),
            HsSigCtxtChirho::ClsDeclCtxtChirho(class_chirho) => {
                Ok(vec![self.lookup_sub_bndr_chirho(
                    DeprecationWarningsChirho::AllDeprecationWarningsChirho,
                    &class_parent_chirho(*class_chirho),
                    SubordinateChirho::MethodOfClassChirho,
                    rdr_chirho,
                )?])
            }
            HsSigCtxtChirho::InstDeclCtxtChirho(methods_chirho) => methods_chirho
                .get(&occ_chirho)
                .map(|name_chirho| vec![*name_chirho])
                .ok_or_else(missing_chirho),
        }
    }

    /// `lookupLocalTcNames`: everything of this name that a fixity, a warning or an
    /// annotation can be about: a constructor and its type may have the same one.
    pub fn lookup_local_tc_names_chirho(
        self,
        ctxt_chirho: &HsSigCtxtChirho,
        what_chirho: SigLikeChirho,
        specifier_chirho: NamespaceSpecifierChirho,
        rdr_chirho: RdrNameChirho,
    ) -> Vec<(RdrNameChirho, NameChirho)> {
        let names_chirho = match self.lookup_bind_group_occ_chirho(
            ctxt_chirho,
            what_chirho,
            rdr_chirho,
            true,
            specifier_chirho,
        ) {
            Ok(names_chirho) => names_chirho,
            Err(message_chirho) => {
                self.add_rn_err_chirho(message_chirho);
                return Vec::new();
            }
        };
        let is_builtin_chirho = rdr_chirho
            .exact_chirho()
            .is_some_and(NameChirho::is_builtin_syntax_chirho);
        let own_chirho: Vec<(RdrNameChirho, NameChirho)> = names_chirho
            .into_iter()
            .filter(|name_chirho| {
                !is_builtin_chirho || name_chirho.module_chirho() == Some(self.module_chirho())
            })
            .map(|name_chirho| (rdr_chirho, name_chirho))
            .collect();
        if own_chirho.is_empty() {
            self.add_rn_err_chirho(RnMessageChirho::IllegalBuiltinSyntaxChirho(
                what_chirho,
                rdr_chirho,
            ));
        }
        own_chirho
    }
}
