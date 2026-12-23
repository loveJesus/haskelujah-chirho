// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names that are not in scope: `compiler/GHC/Rename/Unbound.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    NameChirho, OccNameChirho, RdrNameChirho, WithUserRdrChirho,
};

use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::checker_chirho::things_chirho::TyConFlavourChirho;
use crate::rename_chirho::message_chirho::{RnMessageChirho, TermLevelUseErrChirho};
use crate::rename_chirho::reader_chirho::{GreChirho, GreInfoChirho};

/// `WhatLooking`: what a name should have been, for the message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhatLookingChirho {
    AnythingChirho,
    ConstructorChirho,
    TyConChirho,
    TyConOrTermVarChirho,
    TyVarChirho,
    ConLikeChirho,
    RecFieldChirho,
    TermChirho,
    TermVariableChirho,
    TypeChirho,
    NoneChirho,
}

/// `WhereLooking`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhereLookingChirho {
    AnywhereChirho,
    GlobalChirho,
    /// Among the declarations of this module.
    LocalTopChirho,
    LocalOnlyChirho,
}

/// `mkUnboundGRE`.
pub fn unbound_gre_chirho(occ_chirho: OccNameChirho) -> GreChirho {
    GreChirho::local_chirho(
        GreInfoChirho::UnboundGreChirho,
        None,
        NameChirho::unbound_chirho(occ_chirho),
    )
}

impl TcMChirho<'_> {
    /// `reportUnboundName`.
    pub fn report_unbound_chirho(
        self,
        what_chirho: WhatLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        self.unbound_name_chirho(what_chirho, WhereLookingChirho::AnywhereChirho, rdr_chirho)
    }

    /// `unboundName`.
    pub fn unbound_name_chirho(
        self,
        _what_chirho: WhatLookingChirho,
        where_chirho: WhereLookingChirho,
        rdr_chirho: RdrNameChirho,
    ) -> NameChirho {
        self.add_rn_err_chirho(not_in_scope_chirho(where_chirho, rdr_chirho));
        NameChirho::unbound_chirho(rdr_chirho.occ_chirho())
    }

    /// `failIllegalTyCon`: a type constructor where a term stands.
    pub fn fail_illegal_ty_con_chirho<T>(
        self,
        used_chirho: WithUserRdrChirho,
    ) -> TcResultChirho<T> {
        let is_class_chirho = self
            .global_rdr_chirho()
            .lookup_name_chirho(used_chirho.name_chirho)
            .is_some_and(|gre_chirho| {
                matches!(
                    gre_chirho.info_chirho(),
                    GreInfoChirho::IAmTyConChirho(TyConFlavourChirho::ClassFlavourChirho)
                )
            });
        self.fail_rn_chirho(RnMessageChirho::IllegalTermLevelUseChirho(
            used_chirho.rdr_chirho,
            used_chirho.name_chirho,
            if is_class_chirho {
                TermLevelUseErrChirho::ClassChirho
            } else {
                TermLevelUseErrChirho::TyConChirho
            },
        ))
    }

    /// `failIllegalTyVar`: a type variable where a term stands.
    pub fn fail_illegal_ty_var_chirho<T>(
        self,
        used_chirho: WithUserRdrChirho,
    ) -> TcResultChirho<T> {
        self.fail_rn_chirho(RnMessageChirho::IllegalTermLevelUseChirho(
            used_chirho.rdr_chirho,
            used_chirho.name_chirho,
            TermLevelUseErrChirho::TyVarChirho,
        ))
    }
}

/// `notInScopeErr`.
pub fn not_in_scope_chirho(
    where_chirho: WhereLookingChirho,
    rdr_chirho: RdrNameChirho,
) -> RnMessageChirho {
    if let Some(name_chirho) = rdr_chirho.exact_chirho() {
        RnMessageChirho::NoExactNameChirho(name_chirho)
    } else if where_chirho == WhereLookingChirho::LocalTopChirho {
        RnMessageChirho::NoTopLevelBindingChirho(rdr_chirho)
    } else {
        RnMessageChirho::NotInScopeChirho(rdr_chirho)
    }
}
