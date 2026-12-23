// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Constraints with solved variables replaced: the second half of
//! `compiler/GHC/Tc/Zonk/TcType.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use super::type_chirho::{zonk_id_chirho, zonk_tc_type_chirho, zonk_ty_var_kind_chirho};
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtOriginChirho, DelayedErrorChirho, FixedRuntimeRepOriginChirho,
    HoleChirho, ImplicationChirho, InteractingCtChirho, RewriterSetChirho, WantedConstraintsChirho,
};
use crate::checker_chirho::things_chirho::{PredChirho, classify_pred_type_chirho};
use crate::checker_chirho::types_chirho::{
    ClsInstOrQcChirho, SkolemInfoAnonChirho, SkolemInfoChirho, TidyEnvChirho, TyVarChirho,
    TypeChirho, mk_ty_var_ty_chirho,
};

/// `zonkWC`.
pub fn zonk_wc_chirho(wanted_chirho: &mut WantedConstraintsChirho) {
    zonk_simples_chirho(&mut wanted_chirho.wc_simple_chirho);
    wanted_chirho
        .wc_impl_chirho
        .iter_mut()
        .for_each(zonk_implication_chirho);
    for error_chirho in &mut wanted_chirho.wc_errors_chirho {
        match error_chirho {
            DelayedErrorChirho::DeHoleChirho(hole_chirho) => zonk_hole_chirho(hole_chirho),
            DelayedErrorChirho::DeNotConcreteChirho {
                nce_frr_origin_chirho,
                ..
            } => {
                *nce_frr_origin_chirho = zonk_frr_origin_chirho(nce_frr_origin_chirho);
            }
            DelayedErrorChirho::DeMultiplicityChirho(co_chirho, _) => {
                *co_chirho = co_chirho.zonk_chirho()
            }
        }
    }
}

/// `zonkHole`.
pub fn zonk_hole_chirho(hole_chirho: &mut HoleChirho) {
    hole_chirho.hole_ty_chirho = zonk_tc_type_chirho(hole_chirho.hole_ty_chirho);
}

/// `zonkFRROrigin`.
pub fn zonk_frr_origin_chirho(
    origin_chirho: &'static FixedRuntimeRepOriginChirho,
) -> &'static FixedRuntimeRepOriginChirho {
    let ty_chirho = origin_chirho.frr_type_chirho();
    let zonked_chirho = zonk_tc_type_chirho(ty_chirho);
    if zonked_chirho.same_chirho(ty_chirho) {
        origin_chirho
    } else {
        origin_chirho.with_type_chirho(zonked_chirho)
    }
}

/// `zonkImplication`.
pub fn zonk_implication_chirho(implication_chirho: &mut ImplicationChirho) {
    for skolem_chirho in &mut implication_chirho.ic_skols_chirho {
        *skolem_chirho = zonk_ty_var_kind_chirho(*skolem_chirho);
    }
    for given_chirho in &mut implication_chirho.ic_given_chirho {
        *given_chirho = zonk_id_chirho(*given_chirho);
    }
    implication_chirho.ic_info_chirho =
        zonk_skolem_info_anon_chirho(implication_chirho.ic_info_chirho);
    zonk_wc_chirho(&mut implication_chirho.ic_wanted_chirho);
}

/// `zonkSimples`.
pub fn zonk_simples_chirho(cts_chirho: &mut [CtChirho]) {
    cts_chirho.iter_mut().for_each(zonk_ct_chirho);
}

/// `zonkCt`: a class constraint stays canonical, for its superclasses may be expanded, and an
/// unsolvable one stays what it is; an equality may no longer be in the form it was.
pub fn zonk_ct_chirho(ct_chirho: &mut CtChirho) {
    match ct_chirho {
        CtChirho::CDictCanChirho(dict_chirho) => {
            zonk_ct_evidence_chirho(&mut dict_chirho.di_ev_chirho);
            if let PredChirho::ClassPredChirho(_, types_chirho) =
                classify_pred_type_chirho(dict_chirho.di_ev_chirho.pred_chirho())
            {
                dict_chirho.di_tys_chirho = types_chirho;
            }
        }
        CtChirho::CIrredCanChirho(irred_chirho) => {
            zonk_ct_evidence_chirho(&mut irred_chirho.ir_ev_chirho)
        }
        _ => {
            let mut evidence_chirho = ct_chirho.evidence_chirho().clone();
            zonk_ct_evidence_chirho(&mut evidence_chirho);
            *ct_chirho = CtChirho::CNonCanonicalChirho(evidence_chirho);
        }
    }
}

/// `zonkCtEvidence`.
pub fn zonk_ct_evidence_chirho(evidence_chirho: &mut CtEvidenceChirho) {
    match evidence_chirho {
        CtEvidenceChirho::CtGivenChirho(given_chirho) => {
            given_chirho.ctev_pred_chirho = zonk_tc_type_chirho(given_chirho.ctev_pred_chirho)
        }
        CtEvidenceChirho::CtWantedChirho(wanted_chirho) => {
            wanted_chirho.ctev_pred_chirho = zonk_tc_type_chirho(wanted_chirho.ctev_pred_chirho);
            wanted_chirho.ctev_rewriters_chirho =
                zonk_rewriter_set_chirho(&wanted_chirho.ctev_rewriters_chirho);
        }
    }
}

/// `zonkCtRewriterSet`.
pub fn zonk_ct_rewriter_set_chirho(ct_chirho: &mut CtChirho) {
    if let CtEvidenceChirho::CtWantedChirho(wanted_chirho) = ct_chirho.evidence_mut_chirho() {
        wanted_chirho.ctev_rewriters_chirho =
            zonk_rewriter_set_chirho(&wanted_chirho.ctev_rewriters_chirho);
    }
}

/// `zonkRewriterSet`: the holes that are still open, those that the filled ones used among
/// them.
pub fn zonk_rewriter_set_chirho(rewriters_chirho: &RewriterSetChirho) -> RewriterSetChirho {
    if !rewriters_chirho
        .iter_chirho()
        .any(|hole_chirho| hole_chirho.is_filled_chirho())
    {
        return rewriters_chirho.clone();
    }
    rewriters_chirho
        .iter_chirho()
        .fold(
            RewriterSetChirho::default(),
            |open_chirho, hole_chirho| match hole_chirho.filled_chirho() {
                None => open_chirho.union_chirho(&RewriterSetChirho::unit_chirho(hole_chirho)),
                Some(co_chirho) => open_chirho
                    .union_chirho(&zonk_rewriter_set_chirho(&co_chirho.rewriters_chirho())),
            },
        )
}

/// `zonkSkolemInfoAnon`.
pub fn zonk_skolem_info_anon_chirho(
    info_chirho: &'static SkolemInfoAnonChirho,
) -> &'static SkolemInfoAnonChirho {
    match info_chirho {
        SkolemInfoAnonChirho::SigSkolChirho(ctxt_chirho, ty_chirho, vars_chirho) => {
            let zonked_chirho = zonk_tc_type_chirho(*ty_chirho);
            if zonked_chirho.same_chirho(*ty_chirho) {
                return info_chirho;
            }
            SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::SigSkolChirho(
                *ctxt_chirho,
                zonked_chirho,
                vars_chirho.clone(),
            ))
            .anon_chirho()
        }
        SkolemInfoAnonChirho::InferSkolChirho(ids_chirho) => {
            let zonked_chirho = ids_chirho
                .iter()
                .map(|(name_chirho, ty_chirho)| (*name_chirho, zonk_tc_type_chirho(*ty_chirho)))
                .collect();
            SkolemInfoChirho::new_chirho(SkolemInfoAnonChirho::InferSkolChirho(zonked_chirho))
                .anon_chirho()
        }
        _ => info_chirho,
    }
}

/// `zonkTidyTcType`.
pub fn zonk_tidy_tc_type_chirho(
    env_chirho: &mut TidyEnvChirho,
    ty_chirho: TypeChirho,
) -> TypeChirho {
    env_chirho.open_type_chirho(zonk_tc_type_chirho(ty_chirho))
}

/// `zonkTidyTcTypes`.
pub fn zonk_tidy_tc_types_chirho(
    env_chirho: &mut TidyEnvChirho,
    types_chirho: &[TypeChirho],
) -> Vec<TypeChirho> {
    types_chirho
        .iter()
        .map(|ty_chirho| zonk_tidy_tc_type_chirho(env_chirho, *ty_chirho))
        .collect()
}

/// `zonkTidyTcTyVar`.
pub fn zonk_tidy_ty_var_chirho(
    env_chirho: &mut TidyEnvChirho,
    var_chirho: TyVarChirho,
) -> TypeChirho {
    zonk_tidy_tc_type_chirho(env_chirho, mk_ty_var_ty_chirho(var_chirho))
}

fn zonk_tidy_interacting_chirho(
    env_chirho: &mut TidyEnvChirho,
    cts_chirho: &[InteractingCtChirho; 2],
) -> Box<[InteractingCtChirho; 2]> {
    Box::new(cts_chirho.clone().map(|ct_chirho| InteractingCtChirho {
        pred_chirho: zonk_tidy_tc_type_chirho(env_chirho, ct_chirho.pred_chirho),
        origin_chirho: zonk_tidy_origin_chirho(env_chirho, &ct_chirho.origin_chirho),
        span_chirho: ct_chirho.span_chirho,
    }))
}

/// `zonkTidyOrigin`.
pub fn zonk_tidy_origin_chirho(
    env_chirho: &mut TidyEnvChirho,
    origin_chirho: &Rc<CtOriginChirho>,
) -> Rc<CtOriginChirho> {
    Rc::new(match &**origin_chirho {
        CtOriginChirho::GivenOriginChirho(info_chirho) => {
            CtOriginChirho::GivenOriginChirho(zonk_skolem_info_anon_chirho(info_chirho))
        }
        CtOriginChirho::GivenSCOriginChirho(info_chirho, depth_chirho, blocked_chirho) => {
            CtOriginChirho::GivenSCOriginChirho(
                zonk_skolem_info_anon_chirho(info_chirho),
                *depth_chirho,
                *blocked_chirho,
            )
        }
        CtOriginChirho::FunDepOrigin1Chirho(cts_chirho) => CtOriginChirho::FunDepOrigin1Chirho(
            zonk_tidy_interacting_chirho(env_chirho, cts_chirho),
        ),
        CtOriginChirho::InjTFOrigin1Chirho(cts_chirho) => {
            CtOriginChirho::InjTFOrigin1Chirho(zonk_tidy_interacting_chirho(env_chirho, cts_chirho))
        }
        CtOriginChirho::ScOriginChirho(
            ClsInstOrQcChirho::IsQcChirho(pred_chirho, inner_chirho),
            naked_chirho,
        ) => {
            let pred_chirho = zonk_tidy_tc_type_chirho(env_chirho, *pred_chirho);
            CtOriginChirho::ScOriginChirho(
                ClsInstOrQcChirho::IsQcChirho(pred_chirho, Rc::clone(inner_chirho)),
                *naked_chirho,
            )
        }
        CtOriginChirho::TypeEqOriginChirho {
            uo_actual_chirho,
            uo_expected_chirho,
            uo_thing_chirho,
            uo_visible_chirho,
        } => CtOriginChirho::TypeEqOriginChirho {
            uo_actual_chirho: zonk_tidy_tc_type_chirho(env_chirho, *uo_actual_chirho),
            uo_expected_chirho: zonk_tidy_tc_type_chirho(env_chirho, *uo_expected_chirho),
            uo_thing_chirho: *uo_thing_chirho,
            uo_visible_chirho: *uo_visible_chirho,
        },
        CtOriginChirho::KindEqOriginChirho(
            left_chirho,
            right_chirho,
            inner_chirho,
            t_or_k_chirho,
        ) => CtOriginChirho::KindEqOriginChirho(
            zonk_tidy_tc_type_chirho(env_chirho, *left_chirho),
            zonk_tidy_tc_type_chirho(env_chirho, *right_chirho),
            zonk_tidy_origin_chirho(env_chirho, inner_chirho),
            *t_or_k_chirho,
        ),
        CtOriginChirho::FunDepOrigin2Chirho(
            pred_chirho,
            inner_chirho,
            instance_chirho,
            span_chirho,
        ) => CtOriginChirho::FunDepOrigin2Chirho(
            zonk_tidy_tc_type_chirho(env_chirho, *pred_chirho),
            zonk_tidy_origin_chirho(env_chirho, inner_chirho),
            zonk_tidy_tc_type_chirho(env_chirho, *instance_chirho),
            *span_chirho,
        ),
        CtOriginChirho::CycleBreakerOriginChirho(inner_chirho) => {
            CtOriginChirho::CycleBreakerOriginChirho(zonk_tidy_origin_chirho(
                env_chirho,
                inner_chirho,
            ))
        }
        CtOriginChirho::WantedSuperclassOriginChirho(pred_chirho, inner_chirho) => {
            CtOriginChirho::WantedSuperclassOriginChirho(
                zonk_tidy_tc_type_chirho(env_chirho, *pred_chirho),
                zonk_tidy_origin_chirho(env_chirho, inner_chirho),
            )
        }
        _ => return Rc::clone(origin_chirho),
    })
}
