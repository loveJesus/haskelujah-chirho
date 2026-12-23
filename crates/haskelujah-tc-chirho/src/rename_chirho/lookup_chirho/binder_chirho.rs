// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names of declarations, and names that already say what they are (`Exact` and
//! `Orig`): the first part of `compiler/GHC/Rename/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    LChirho, MAX_TUPLE_SIZE_CHIRHO, NameChirho, NameSpaceChirho, RdrNameChirho, WiredThingChirho,
    WithUserRdrChirho, external_name_chirho, global_binder_chirho,
};

use super::unbound_chirho::{WhatLookingChirho, WhereLookingChirho, unbound_gre_chirho};
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::TyConFlavourChirho;
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::reader_chirho::{
    ConInfoChirho, ConLikeInfoChirho, FieldsOrSelectorsChirho, GreChirho, GreInfoChirho,
    WhichGresChirho, imported_info_chirho,
};

impl TcMChirho<'_> {
    /// `newTopSrcBinder`: the name of something this module declares.
    pub fn new_top_src_binder_chirho(self, binder_chirho: LChirho<RdrNameChirho>) -> NameChirho {
        let (rdr_chirho, span_chirho) = (binder_chirho.node_chirho, binder_chirho.span_chirho);
        let this_chirho = self.module_chirho();
        match rdr_chirho {
            RdrNameChirho::ExactChirho(name_chirho) => match name_chirho.module_chirho() {
                Some(module_chirho) => {
                    if module_chirho != this_chirho {
                        self.add_rn_err_at_chirho(
                            span_chirho,
                            RnMessageChirho::BindingOfExistingNameChirho(rdr_chirho),
                        );
                    }
                    name_chirho
                }
                None => name_chirho.externalise_chirho(this_chirho),
            },
            RdrNameChirho::OrigChirho(module_chirho, occ_chirho) => {
                if module_chirho != this_chirho {
                    self.add_rn_err_at_chirho(
                        span_chirho,
                        RnMessageChirho::BindingOfExistingNameChirho(rdr_chirho),
                    );
                }
                global_binder_chirho(module_chirho, occ_chirho, span_chirho)
            }
            RdrNameChirho::QualChirho(..) | RdrNameChirho::UnqualChirho(_) => {
                if rdr_chirho.is_qual_chirho() {
                    self.add_rn_err_at_chirho(
                        span_chirho,
                        RnMessageChirho::QualifiedBinderChirho(rdr_chirho),
                    );
                }
                let occ_chirho = rdr_chirho.occ_chirho();
                if self.th_level_chirho().is_brack_chirho() {
                    // A quoted declaration: its names are nobody else's.
                    NameChirho::internal_chirho(occ_chirho, span_chirho)
                } else {
                    global_binder_chirho(this_chirho, occ_chirho, span_chirho)
                }
            }
        }
    }

    /// `lookupTopBndrRn`: a name declared at the top of this module, which is already in
    /// the environment.
    pub fn lookup_top_bndr_chirho(
        self,
        what_chirho: WhatLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        if let Some(gre_chirho) = self.lookup_exact_or_orig_chirho(rdr_chirho) {
            return gre_chirho.gre_name_chirho;
        }
        if rdr_chirho.space_chirho() == NameSpaceChirho::TcClsNameChirho
            && rdr_chirho.is_symbol_chirho()
            && !self.xopt_chirho(ExtensionChirho::TypeOperatorsChirho)
        {
            self.add_rn_err_chirho(RnMessageChirho::IllegalTypeOperatorDeclChirho(rdr_chirho));
        }
        let locals_chirho: Vec<GreChirho> = self
            .global_rdr_chirho()
            .lookup_rdr_chirho(
                rdr_chirho,
                WhichGresChirho::relevant_chirho(FieldsOrSelectorsChirho::WantNormalChirho),
            )
            .into_iter()
            .filter(|gre_chirho| gre_chirho.gre_lcl_chirho)
            .collect();
        match locals_chirho.as_slice() {
            [gre_chirho] => gre_chirho.gre_name_chirho,
            _ => self.unbound_name_chirho(
                what_chirho,
                WhereLookingChirho::LocalTopChirho,
                rdr_chirho,
            ),
        }
    }

    /// `lookupLocatedTopBndrRnN`.
    pub fn lookup_located_top_bndr_chirho(
        self,
        what_chirho: WhatLookingChirho,
        located_chirho: &LChirho<RdrNameChirho>,
    ) -> LChirho<NameChirho> {
        self.wrap_loc_chirho(located_chirho, |tcm_chirho, rdr_chirho| {
            tcm_chirho.lookup_top_bndr_chirho(what_chirho, *rdr_chirho)
        })
    }

    /// `lookupExactOcc_either`; the error is not reported.
    pub(super) fn lookup_exact_chirho(
        self,
        name_chirho: NameChirho,
    ) -> Result<GreChirho, RnMessageChirho> {
        match name_chirho.wired_thing_chirho() {
            Some(WiredThingChirho::TupleTyConChirho(boxity_chirho, arity_chirho)) => {
                self.check_tup_size_chirho(arity_chirho);
                return Ok(GreChirho::exact_chirho(
                    name_chirho,
                    GreInfoChirho::IAmTyConChirho(TyConFlavourChirho::TupleFlavourChirho(
                        boxity_chirho,
                    )),
                ));
            }
            Some(WiredThingChirho::TupleDataConChirho(_, arity_chirho)) => {
                self.check_tup_size_chirho(arity_chirho);
                return Ok(GreChirho::exact_chirho(
                    name_chirho,
                    GreInfoChirho::IAmConLikeChirho(ConInfoChirho::new_chirho(
                        ConLikeInfoChirho::ConIsDataChirho(vec![name_chirho]),
                        arity_chirho,
                        Vec::new(),
                    )),
                ));
            }
            _ => {}
        }
        if name_chirho.is_external_chirho() {
            Ok(GreChirho::exact_imported_chirho(name_chirho))
        } else {
            self.lookup_local_exact_chirho(name_chirho)
        }
    }

    /// `lookupLocalExactGRE`: a name of this module, or of a scope in it.
    fn lookup_local_exact_chirho(
        self,
        name_chirho: NameChirho,
    ) -> Result<GreChirho, RnMessageChirho> {
        if let Some(gre_chirho) = self.global_rdr_chirho().lookup_name_chirho(name_chirho) {
            return Ok(gre_chirho.clone());
        }
        if self.local_rdr_chirho().has_name_chirho(name_chirho)
            || self
                .rn_gbl_chirho()
                .tcg_th_topnames_chirho
                .borrow()
                .contains_chirho(name_chirho)
        {
            return Ok(GreChirho::local_vanilla_chirho(None, name_chirho));
        }
        Err(RnMessageChirho::NoExactNameChirho(name_chirho))
    }

    /// `lookupExactOrOrig_base`: nothing for a name that has to be looked up.
    pub(super) fn exact_or_orig_chirho(
        self,
        rdr_chirho: RdrNameChirho,
    ) -> Option<Result<GreChirho, RnMessageChirho>> {
        match rdr_chirho {
            RdrNameChirho::ExactChirho(name_chirho) => Some(self.lookup_exact_chirho(name_chirho)),
            RdrNameChirho::OrigChirho(module_chirho, occ_chirho) => {
                let name_chirho = external_name_chirho(module_chirho, occ_chirho);
                Some(
                    if name_chirho.is_local_or_from_chirho(self.module_chirho()) {
                        self.lookup_local_exact_chirho(name_chirho)
                    } else {
                        Ok(GreChirho::exact_imported_chirho(name_chirho))
                    },
                )
            }
            RdrNameChirho::QualChirho(..) | RdrNameChirho::UnqualChirho(_) => None,
        }
    }

    /// `lookupExactOrOrig`: reports a name that is not in scope.
    pub fn lookup_exact_or_orig_chirho(self, rdr_chirho: RdrNameChirho) -> Option<GreChirho> {
        Some(
            self.exact_or_orig_chirho(rdr_chirho)?
                .unwrap_or_else(|message_chirho| {
                    self.add_rn_err_chirho(message_chirho);
                    unbound_gre_chirho(rdr_chirho.occ_chirho())
                }),
        )
    }

    /// `lookupGREInfo_GRE`.
    pub fn lookup_info_chirho(self, name_chirho: NameChirho) -> GreInfoChirho {
        self.global_rdr_chirho()
            .lookup_name_chirho(name_chirho)
            .map_or_else(
                || imported_info_chirho(name_chirho),
                |gre_chirho| gre_chirho.info_chirho().clone(),
            )
    }

    /// `lookupConstructorInfo`.
    pub fn lookup_constructor_info_chirho(
        self,
        con_chirho: WithUserRdrChirho,
    ) -> TcResultChirho<ConInfoChirho> {
        match self.lookup_info_chirho(con_chirho.name_chirho) {
            GreInfoChirho::IAmConLikeChirho(info_chirho) => Ok(info_chirho),
            GreInfoChirho::IAmTyConChirho(_) => self.fail_illegal_ty_con_chirho(con_chirho),
            GreInfoChirho::UnboundGreChirho
            | GreInfoChirho::VanillaChirho
            | GreInfoChirho::IAmRecFieldChirho(_) => Ok(ConInfoChirho::new_chirho(
                ConLikeInfoChirho::ConIsDataChirho(Vec::new()),
                1,
                Vec::new(),
            )),
        }
    }

    /// `checkTupSize`.
    pub fn check_tup_size_chirho(self, size_chirho: usize) {
        if size_chirho > MAX_TUPLE_SIZE_CHIRHO {
            self.add_rn_err_chirho(RnMessageChirho::TupleTooLargeChirho(size_chirho));
        }
    }

    /// `checkCTupSize`.
    pub fn check_c_tup_size_chirho(self, size_chirho: usize) {
        if size_chirho > MAX_TUPLE_SIZE_CHIRHO {
            self.add_rn_err_chirho(RnMessageChirho::CTupleTooLargeChirho(size_chirho));
        }
    }
}
