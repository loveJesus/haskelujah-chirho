// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Pattern synonyms: `compiler/GHC/Core/PatSyn.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, SymbolChirho};

use super::names_chirho::FieldLabelChirho;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    InvisTvBinderChirho, PredTypeChirho, ScaledChirho, TyVarChirho, TypeChirho, binder_vars_chirho,
    mk_invis_for_all_tys_chirho, mk_invis_fun_tys_chirho, mk_vis_fun_tys_many_chirho,
    subst_ty_with_chirho, subst_tys_with_chirho,
};

/// `PatSynMatcher`, and `PatSynBuilder` when there is one: a function that matches with the
/// synonym or builds with it.
pub struct PatSynFunctionChirho {
    pub name_chirho: NameChirho,
    pub type_chirho: LazyChirho<TypeChirho>,
    /// It takes an extra argument of no width, so that it is a function where its result is
    /// not a boxed value.
    pub dummy_argument_chirho: bool,
}

/// The synonym's type: `forall univ. req => forall ex. prov => args -> result`.
pub struct PatSynSignatureChirho {
    pub univ_ty_vars_chirho: Vec<InvisTvBinderChirho>,
    pub req_theta_chirho: Vec<PredTypeChirho>,
    pub ex_ty_vars_chirho: Vec<InvisTvBinderChirho>,
    pub prov_theta_chirho: Vec<PredTypeChirho>,
    pub args_chirho: Vec<TypeChirho>,
    pub result_ty_chirho: TypeChirho,
}

struct PatSynDataChirho {
    name_chirho: NameChirho,
    is_infix_chirho: bool,
    field_labels_chirho: Vec<FieldLabelChirho>,
    matcher_chirho: PatSynFunctionChirho,
    builder_chirho: Option<PatSynFunctionChirho>,
    signature_chirho: LazyChirho<PatSynSignatureChirho>,
}

/// `PatSyn`: equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct PatSynChirho(&'static PatSynDataChirho);

impl PatSynChirho {
    /// `mkPatSyn`.
    pub fn new_chirho(
        name_chirho: NameChirho,
        is_infix_chirho: bool,
        signature_chirho: LazyChirho<PatSynSignatureChirho>,
        matcher_chirho: PatSynFunctionChirho,
        builder_chirho: Option<PatSynFunctionChirho>,
        field_labels_chirho: Vec<FieldLabelChirho>,
    ) -> Self {
        Self(Box::leak(Box::new(PatSynDataChirho {
            name_chirho,
            is_infix_chirho,
            field_labels_chirho,
            matcher_chirho,
            builder_chirho,
            signature_chirho,
        })))
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.name_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.name_chirho.unique_chirho()
    }

    pub fn is_infix_chirho(self) -> bool {
        self.0.is_infix_chirho
    }

    pub fn signature_chirho(self) -> &'static PatSynSignatureChirho {
        &self.0.signature_chirho
    }

    pub fn arity_chirho(self) -> usize {
        self.signature_chirho().args_chirho.len()
    }

    /// `isVanillaPatSyn`.
    pub fn is_vanilla_chirho(self) -> bool {
        let signature_chirho = self.signature_chirho();
        signature_chirho.ex_ty_vars_chirho.is_empty()
            && signature_chirho.prov_theta_chirho.is_empty()
    }

    pub fn field_labels_chirho(self) -> &'static [FieldLabelChirho] {
        &self.0.field_labels_chirho
    }

    /// `patSynFieldType`, nothing if it has no such field.
    pub fn field_type_maybe_chirho(self, label_chirho: SymbolChirho) -> Option<TypeChirho> {
        self.field_labels_chirho()
            .iter()
            .zip(&self.signature_chirho().args_chirho)
            .find(|(field_chirho, _)| field_chirho.fl_label_chirho() == label_chirho)
            .map(|(_, type_chirho)| *type_chirho)
    }

    pub fn matcher_chirho(self) -> &'static PatSynFunctionChirho {
        &self.0.matcher_chirho
    }

    /// Nothing for a synonym that is only a pattern.
    pub fn builder_chirho(self) -> Option<&'static PatSynFunctionChirho> {
        self.0.builder_chirho.as_ref()
    }

    /// The variables of its type, universal and then existential.
    fn all_ty_vars_chirho(self) -> Vec<TyVarChirho> {
        let signature_chirho = self.signature_chirho();
        [
            binder_vars_chirho(&signature_chirho.univ_ty_vars_chirho),
            binder_vars_chirho(&signature_chirho.ex_ty_vars_chirho),
        ]
        .concat()
    }

    /// `patSynInstArgTys`: its arguments at the types of all its variables.
    pub fn inst_arg_tys_chirho(self, types_chirho: &[TypeChirho]) -> Vec<TypeChirho> {
        subst_tys_with_chirho(
            &self.all_ty_vars_chirho(),
            types_chirho,
            &self.signature_chirho().args_chirho,
        )
    }

    /// `patSynInstResTy`: what it matches at the types of its universal variables.
    pub fn inst_res_ty_chirho(self, types_chirho: &[TypeChirho]) -> TypeChirho {
        let signature_chirho = self.signature_chirho();
        subst_ty_with_chirho(
            &binder_vars_chirho(&signature_chirho.univ_ty_vars_chirho),
            types_chirho,
            signature_chirho.result_ty_chirho,
        )
    }

    /// The type a signature would give it, as `pprPatSynType` shows it.
    pub fn type_chirho(self) -> TypeChirho {
        let signature_chirho = self.signature_chirho();
        mk_invis_for_all_tys_chirho(
            &signature_chirho.univ_ty_vars_chirho,
            mk_invis_fun_tys_chirho(
                &signature_chirho.req_theta_chirho,
                mk_invis_for_all_tys_chirho(
                    &signature_chirho.ex_ty_vars_chirho,
                    mk_invis_fun_tys_chirho(
                        &signature_chirho.prov_theta_chirho,
                        mk_vis_fun_tys_many_chirho(
                            &signature_chirho.args_chirho,
                            signature_chirho.result_ty_chirho,
                        ),
                    ),
                ),
            ),
        )
    }

    /// Its arguments as a constructor's.
    pub fn scaled_args_chirho(self) -> Vec<ScaledChirho> {
        self.signature_chirho()
            .args_chirho
            .iter()
            .copied()
            .map(ScaledChirho::unrestricted_chirho)
            .collect()
    }
}

impl PartialEq for PatSynChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for PatSynChirho {}

impl Hash for PatSynChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for PatSynChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
