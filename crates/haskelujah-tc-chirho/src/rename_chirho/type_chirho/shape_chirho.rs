// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Taking a type apart as it is written: `compiler/GHC/Hs/Type.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    HsBndrVarChirho, HsForAllTelescopeChirho, HsOuterTyVarBndrsChirho, HsSigTypeChirho,
    HsTypeChirho, LHsContextChirho, LHsQTyVarsChirho, LHsSigWcTypeChirho, LHsTyVarBndrChirho,
    LHsTypeChirho, LIdChirho, LIdOccChirho, NameChirho, PassChirho, SpecificityChirho,
};

use crate::rename_chirho::pass_chirho::RnChirho;

/// `ignoreParens`.
pub fn ignore_type_parens_chirho<P: PassChirho>(
    type_chirho: &LHsTypeChirho<P>,
) -> &LHsTypeChirho<P> {
    let mut inner_chirho = type_chirho;
    while let HsTypeChirho::HsParTyChirho(next_chirho) = &inner_chirho.node_chirho {
        inner_chirho = next_chirho;
    }
    inner_chirho
}

/// `hsTyGetAppHead_maybe`: what is applied to everything else.
pub fn ty_app_head_chirho<P: PassChirho>(
    type_chirho: &LHsTypeChirho<P>,
) -> Option<&LIdOccChirho<P>> {
    let mut inner_chirho = type_chirho;
    loop {
        inner_chirho = match &inner_chirho.node_chirho {
            HsTypeChirho::HsTyVarChirho(_, name_chirho)
            | HsTypeChirho::HsOpTyChirho(_, _, name_chirho, _) => return Some(name_chirho),
            HsTypeChirho::HsAppTyChirho(function_chirho, _)
            | HsTypeChirho::HsAppKindTyChirho(function_chirho, _)
            | HsTypeChirho::HsKindSigChirho(function_chirho, _)
            | HsTypeChirho::HsParTyChirho(function_chirho) => function_chirho,
            _ => return None,
        };
    }
}

/// `splitLHsQualTy_KP`: the context, if there is one right here.
pub fn split_qual_ty_kp_chirho<P: PassChirho>(
    type_chirho: &LHsTypeChirho<P>,
) -> (Option<&LHsContextChirho<P>>, &LHsTypeChirho<P>) {
    match &type_chirho.node_chirho {
        HsTypeChirho::HsQualTyChirho {
            context_chirho,
            body_chirho,
        } => (Some(context_chirho), body_chirho),
        _ => (None, type_chirho),
    }
}

/// `splitLHsQualTy`: the same inside parentheses.
pub fn split_qual_ty_chirho<P: PassChirho>(
    type_chirho: &LHsTypeChirho<P>,
) -> (Option<&LHsContextChirho<P>>, &LHsTypeChirho<P>) {
    split_qual_ty_kp_chirho(ignore_type_parens_chirho(type_chirho))
}

/// `splitLHsForAllTyInvis`.
pub fn split_for_all_ty_invis_chirho<P: PassChirho>(
    type_chirho: &LHsTypeChirho<P>,
) -> (
    &[LHsTyVarBndrChirho<SpecificityChirho, P>],
    &LHsTypeChirho<P>,
) {
    let type_chirho = ignore_type_parens_chirho(type_chirho);
    match &type_chirho.node_chirho {
        HsTypeChirho::HsForAllTyChirho {
            telescope_chirho: HsForAllTelescopeChirho::HsForAllInvisChirho(binders_chirho),
            body_chirho,
        } => (binders_chirho, body_chirho),
        _ => (&[], type_chirho),
    }
}

/// `getLHsInstDeclHead`: the instance head, without its context.
pub fn inst_decl_head_chirho<P: PassChirho>(type_chirho: &HsSigTypeChirho<P>) -> &LHsTypeChirho<P> {
    split_qual_ty_kp_chirho(&type_chirho.body_chirho).1
}

/// `getLHsInstDeclClass_maybe`.
pub fn inst_decl_class_chirho<P: PassChirho>(
    type_chirho: &HsSigTypeChirho<P>,
) -> Option<&LIdOccChirho<P>> {
    ty_app_head_chirho(inst_decl_head_chirho(type_chirho))
}

/// `hsTyVarLName`: a wildcard has none.
pub fn bndr_name_chirho<Flag, P: PassChirho>(
    binder_chirho: &LHsTyVarBndrChirho<Flag, P>,
) -> Option<&LIdChirho<P>> {
    match &binder_chirho.node_chirho.var_chirho {
        HsBndrVarChirho::HsBndrVarChirho(name_chirho) => Some(name_chirho),
        HsBndrVarChirho::HsBndrWildCardChirho => None,
    }
}

/// `hsLTyVarNames`.
pub fn bndr_names_chirho<Flag, P: PassChirho>(
    binders_chirho: &[LHsTyVarBndrChirho<Flag, P>],
) -> Vec<P::IdChirho> {
    binders_chirho
        .iter()
        .filter_map(|binder_chirho| Some(bndr_name_chirho(binder_chirho)?.node_chirho.clone()))
        .collect()
}

/// `hsForAllTelescopeNames`.
pub fn telescope_names_chirho<P: PassChirho>(
    telescope_chirho: &HsForAllTelescopeChirho<P>,
) -> Vec<P::IdChirho> {
    match telescope_chirho {
        HsForAllTelescopeChirho::HsForAllVisChirho(binders_chirho) => {
            bndr_names_chirho(binders_chirho)
        }
        HsForAllTelescopeChirho::HsForAllInvisChirho(binders_chirho) => {
            bndr_names_chirho(binders_chirho)
        }
    }
}

/// `hsOuterTyVarNames`.
pub fn outer_names_chirho<Flag: Clone + std::fmt::Debug + 'static>(
    binders_chirho: &HsOuterTyVarBndrsChirho<Flag, RnChirho>,
) -> Vec<NameChirho> {
    match binders_chirho {
        HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(names_chirho) => names_chirho.clone(),
        HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho) => {
            bndr_names_chirho(binders_chirho)
        }
    }
}

/// `hsAllLTyVarNames`.
pub fn q_ty_var_names_chirho(binders_chirho: &LHsQTyVarsChirho<RnChirho>) -> Vec<NameChirho> {
    let mut names_chirho = binders_chirho.ext_chirho.clone();
    names_chirho.extend(bndr_names_chirho(&binders_chirho.explicit_chirho));
    names_chirho
}

/// `hsScopedTvs`: what a signature brings into scope of its bindings, which is only what it
/// binds with a `forall` of its own.
pub fn scoped_tvs_chirho(type_chirho: &HsSigTypeChirho<RnChirho>) -> Vec<NameChirho> {
    match &type_chirho.binders_chirho {
        HsOuterTyVarBndrsChirho::HsOuterImplicitChirho(_) => Vec::new(),
        HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho) => {
            bndr_names_chirho(binders_chirho)
        }
    }
}

/// `hsWcScopedTvs`: and the wildcards that have names.
pub fn wc_scoped_tvs_chirho(type_chirho: &LHsSigWcTypeChirho<RnChirho>) -> Vec<NameChirho> {
    let mut names_chirho = type_chirho.ext_chirho.clone();
    names_chirho.extend(scoped_tvs_chirho(&type_chirho.body_chirho.node_chirho));
    names_chirho
}

/// `splitLHsInstDeclTy`: the variables, the context and the head.
pub fn split_inst_decl_ty_chirho(
    type_chirho: &HsSigTypeChirho<RnChirho>,
) -> (
    Vec<NameChirho>,
    Option<&LHsContextChirho<RnChirho>>,
    &LHsTypeChirho<RnChirho>,
) {
    let (context_chirho, head_chirho) = split_qual_ty_kp_chirho(&type_chirho.body_chirho);
    (
        outer_names_chirho(&type_chirho.binders_chirho),
        context_chirho,
        head_chirho,
    )
}
