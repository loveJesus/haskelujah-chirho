// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Making type constructors: `compiler/GHC/Tc/TyCl/Build.hs`, `mkAlgTyCon`,
//! `mkFamilyTyCon` and `buildSynTyCon`, and what `compiler/GHC/Core/Type.hs` says about a
//! type constructor's instances.
//!
//! What mentions the type constructor itself is given as a function of it, called when
//! somebody looks.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_syntax_chirho::hs_chirho::{CTypeChirho, NameChirho};

use super::axiom_chirho::CoAxiomChirho;
use super::builtin_chirho::{TyConKeyChirho, ty_con_ty_chirho};
use super::data_con_chirho::DataConChirho;
use super::names_chirho::{mk_new_ty_co_occ_chirho, new_implicit_binder_chirho};
use super::ty_con_chirho::{
    AlgTyConFlavChirho, AlgTyConRhsChirho, FamTyConFlavChirho, InjectivityChirho,
    NewTyConRepChirho, SynonymFactsChirho, TyConBinderChirho, TyConBndrVisChirho, TyConChirho,
    TyConDetailsChirho, TyConSignatureChirho, mk_anon_ty_con_binders_chirho,
    mk_named_ty_con_binders_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyFlagChirho, PredTypeChirho, SubstChirho, TyVarChirho, TyVarSetChirho, TypeChirho,
    TypeNodeChirho, eq_type_chirho, expand_type_synonyms_chirho, get_ty_var_maybe_chirho,
    is_concrete_type_with_chirho, is_fam_free_ty_chirho, is_tau_ty_chirho, mk_ty_con_app_chirho,
    mk_ty_var_tys_chirho, split_app_ty_maybe_chirho, split_pi_tys_chirho, subst_ty_with_chirho,
    ty_co_vars_of_type_chirho, ty_con_app_ty_con_maybe_chirho, type_kind_chirho,
};

/// What `mkAlgTyCon` takes besides the name and the parameters.
pub struct AlgTyConPartsChirho {
    pub c_type_chirho: Option<CTypeChirho>,
    /// Declared with `where` and the constructors' types.
    pub gadt_syntax_chirho: bool,
}

impl TyConChirho {
    /// `mkAlgTyCon`.
    pub fn new_alg_chirho(
        name_chirho: NameChirho,
        signature_chirho: LazyChirho<TyConSignatureChirho>,
        parts_chirho: AlgTyConPartsChirho,
        stupid_theta_chirho: impl FnOnce(Self) -> Vec<PredTypeChirho> + 'static,
        rhs_chirho: impl FnOnce(Self) -> AlgTyConRhsChirho + 'static,
        flavour_chirho: impl FnOnce(Self) -> AlgTyConFlavChirho + 'static,
    ) -> Self {
        let con_chirho = Self::new_chirho(
            name_chirho,
            signature_chirho,
            TyConDetailsChirho::AlgTyConChirho {
                c_type_chirho: parts_chirho.c_type_chirho,
                gadt_syntax_chirho: parts_chirho.gadt_syntax_chirho,
                stupid_theta_chirho: LazyChirho::hole_chirho(),
                rhs_chirho: LazyChirho::hole_chirho(),
                flavour_chirho: LazyChirho::hole_chirho(),
            },
        );
        if let TyConDetailsChirho::AlgTyConChirho {
            stupid_theta_chirho: theta_hole_chirho,
            rhs_chirho: rhs_hole_chirho,
            flavour_chirho: flavour_hole_chirho,
            ..
        } = con_chirho.details_chirho()
        {
            theta_hole_chirho.defer_chirho(move || stupid_theta_chirho(con_chirho));
            rhs_hole_chirho.defer_chirho(move || rhs_chirho(con_chirho));
            flavour_hole_chirho.defer_chirho(move || flavour_chirho(con_chirho));
        }
        con_chirho
    }

    /// `buildSynTyCon`.
    pub fn new_synonym_chirho(
        name_chirho: NameChirho,
        signature_chirho: LazyChirho<TyConSignatureChirho>,
        rhs_chirho: impl FnOnce(Self) -> TypeChirho + 'static,
    ) -> Self {
        let con_chirho = Self::new_chirho(
            name_chirho,
            signature_chirho,
            TyConDetailsChirho::SynonymTyConChirho {
                rhs_chirho: LazyChirho::hole_chirho(),
                facts_chirho: LazyChirho::hole_chirho(),
            },
        );
        if let TyConDetailsChirho::SynonymTyConChirho {
            rhs_chirho: rhs_hole_chirho,
            facts_chirho,
        } = con_chirho.details_chirho()
        {
            rhs_hole_chirho.defer_chirho(move || rhs_chirho(con_chirho));
            facts_chirho.defer_chirho(move || {
                synonym_facts_chirho(con_chirho.ty_con_ty_vars_chirho(), **rhs_hole_chirho)
            });
        }
        con_chirho
    }

    /// `mkFamilyTyCon`.
    pub fn new_family_chirho(
        name_chirho: NameChirho,
        signature_chirho: LazyChirho<TyConSignatureChirho>,
        res_var_chirho: Option<NameChirho>,
        flavour_chirho: FamTyConFlavChirho,
        parent_chirho: Option<Self>,
        injectivity_chirho: InjectivityChirho,
    ) -> Self {
        Self::new_chirho(
            name_chirho,
            signature_chirho,
            TyConDetailsChirho::FamilyTyConChirho {
                res_var_chirho,
                flavour_chirho,
                parent_chirho,
                injectivity_chirho,
            },
        )
    }
}

fn synonym_facts_chirho(vars_chirho: &[TyVarChirho], rhs_chirho: TypeChirho) -> SynonymFactsChirho {
    let vars_chirho = TyVarSetChirho::from(vars_chirho);
    SynonymFactsChirho {
        is_tau_chirho: is_tau_ty_chirho(rhs_chirho),
        is_fam_free_chirho: is_fam_free_ty_chirho(rhs_chirho),
        is_forgetful_chirho: !vars_chirho.is_subset_chirho(&ty_co_vars_of_type_chirho(
            expand_type_synonyms_chirho(rhs_chirho),
        )),
        is_concrete_chirho: is_concrete_type_with_chirho(&vars_chirho, rhs_chirho),
    }
}

/// `mkNewTyConRhs`.
pub fn mk_new_ty_con_rhs_chirho(
    con_chirho: TyConChirho,
    data_con_chirho: DataConChirho,
) -> AlgTyConRhsChirho {
    let axiom_name_chirho = new_implicit_binder_chirho(
        con_chirho.name_chirho(),
        mk_new_ty_co_occ_chirho(con_chirho.name_chirho().occ_chirho()),
    );
    AlgTyConRhsChirho::NewTyConChirho {
        data_con_chirho,
        rep_chirho: LazyChirho::new_chirho(move || {
            new_ty_con_rep_chirho(con_chirho, data_con_chirho)
        }),
        nt_co_chirho: CoAxiomChirho::new_type_chirho(axiom_name_chirho, con_chirho),
    }
}

fn new_ty_con_rep_chirho(
    con_chirho: TyConChirho,
    data_con_chirho: DataConChirho,
) -> NewTyConRepChirho {
    let vars_chirho = con_chirho.ty_con_ty_vars_chirho();
    let rhs_chirho = match data_con_chirho.rep_arg_tys_chirho()[..] {
        [arg_chirho] if data_con_chirho.ex_ty_vars_chirho().is_empty() => subst_ty_with_chirho(
            data_con_chirho.univ_ty_vars_chirho(),
            &mk_ty_var_tys_chirho(vars_chirho),
            arg_chirho.scaled_thing_chirho,
        ),
        // The declaration is wrong, and whoever checks it says so.
        _ => ty_con_ty_chirho(TyConKeyChirho::UnitKeyChirho),
    };
    let mut kept_chirho = vars_chirho.len();
    let mut etad_rhs_chirho = rhs_chirho;
    while let Some(last_chirho) = kept_chirho.checked_sub(1)
        && let Some((function_chirho, argument_chirho)) = split_app_ty_maybe_chirho(etad_rhs_chirho)
        && get_ty_var_maybe_chirho(argument_chirho) == Some(vars_chirho[last_chirho])
        && !ty_co_vars_of_type_chirho(function_chirho).contains_chirho(vars_chirho[last_chirho])
        && eq_type_chirho(
            type_kind_chirho(function_chirho),
            type_kind_chirho(mk_ty_con_app_chirho(
                con_chirho,
                &mk_ty_var_tys_chirho(&vars_chirho[..last_chirho]),
            )),
        )
    {
        kept_chirho = last_chirho;
        etad_rhs_chirho = function_chirho;
    }
    NewTyConRepChirho {
        nt_rhs_chirho: rhs_chirho,
        nt_etad_vars_chirho: vars_chirho[..kept_chirho].to_vec(),
        nt_etad_roles_chirho: con_chirho.ty_con_roles_chirho()[..kept_chirho].to_vec(),
        nt_etad_rhs_chirho: etad_rhs_chirho,
    }
}

/// `mkFamilyTyConApp`: a data instance's own type constructor as its family at the
/// instance's types; any other as it is.
///
/// # Panics
///
/// If a data instance's type constructor does not get exactly its arguments.
pub fn mk_family_ty_con_app_chirho(
    con_chirho: TyConChirho,
    args_chirho: &[TypeChirho],
) -> TypeChirho {
    match con_chirho.ty_con_fam_inst_sig_maybe_chirho() {
        Some((family_chirho, family_args_chirho, _)) => mk_ty_con_app_chirho(
            family_chirho,
            &SubstChirho::zip_chirho(con_chirho.ty_con_ty_vars_chirho(), args_chirho)
                .subst_tys_chirho(family_args_chirho),
        ),
        None => mk_ty_con_app_chirho(con_chirho, args_chirho),
    }
}

/// `isSatTyFamApp`: a type family at no more arguments than it takes.
pub fn is_sat_ty_fam_app_chirho(
    type_chirho: TypeChirho,
) -> Option<(TyConChirho, &'static [TypeChirho])> {
    match type_chirho.node_chirho() {
        TypeNodeChirho::TyConAppChirho(con_chirho, args_chirho)
            if con_chirho.is_type_family_ty_con_chirho()
                && args_chirho.len() <= con_chirho.ty_con_arity_chirho() =>
        {
            Some((con_chirho, args_chirho))
        }
        _ => None,
    }
}

/// `isDataFamilyApp`.
pub fn is_data_family_app_chirho(type_chirho: TypeChirho) -> bool {
    ty_con_app_ty_con_maybe_chirho(type_chirho)
        .is_some_and(TyConChirho::is_data_family_ty_con_chirho)
}

/// `isTerminatingType`: a dictionary, whose evaluation always ends. A dictionary that is
/// its only method is that method.
pub fn is_terminating_type_chirho(type_chirho: TypeChirho) -> bool {
    ty_con_app_ty_con_maybe_chirho(type_chirho).is_some_and(|con_chirho| {
        con_chirho.is_class_ty_con_chirho() && !con_chirho.is_unary_class_ty_con_chirho()
    })
}

/// `mkTyConBindersPreferAnon`: a parameter is named only if a later one's kind, or
/// something among `mentioned_chirho`, mentions it.
pub fn mk_ty_con_binders_prefer_anon_chirho(
    vars_chirho: &[TyVarChirho],
    mentioned_chirho: &TyVarSetChirho,
) -> Vec<TyConBinderChirho> {
    let mut mentioned_chirho = mentioned_chirho.clone();
    let mut binders_chirho = Vec::with_capacity(vars_chirho.len());
    for var_chirho in vars_chirho.iter().rev() {
        let one_chirho = std::slice::from_ref(var_chirho);
        binders_chirho.extend(if mentioned_chirho.remove_chirho(*var_chirho) {
            mk_named_ty_con_binders_chirho(ForAllTyFlagChirho::RequiredChirho, one_chirho)
        } else {
            mk_anon_ty_con_binders_chirho(one_chirho)
        });
        mentioned_chirho.union_chirho(&ty_co_vars_of_type_chirho(var_chirho.kind_chirho()));
    }
    binders_chirho.reverse();
    binders_chirho
}

/// `tyConVisibilities`: whether a program writes each argument; it writes all after the
/// last of these.
pub fn ty_con_visibilities_chirho(con_chirho: TyConChirho) -> Vec<bool> {
    let (after_chirho, _) = split_pi_tys_chirho(con_chirho.ty_con_res_kind_chirho());
    con_chirho
        .ty_con_binders_chirho()
        .iter()
        .map(|binder_chirho| match binder_chirho.flag_chirho {
            TyConBndrVisChirho::NamedTcbChirho(flag_chirho) => flag_chirho.is_visible_chirho(),
            TyConBndrVisChirho::AnonTcbChirho => true,
        })
        .chain(
            after_chirho
                .iter()
                .map(|binder_chirho| binder_chirho.is_visible_chirho()),
        )
        .collect()
}
