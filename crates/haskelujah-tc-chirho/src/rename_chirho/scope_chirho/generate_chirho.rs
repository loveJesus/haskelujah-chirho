// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Expressions and patterns the compiler writes, which have no place in the source:
//! `genHsVar` and its relatives in `compiler/GHC/Rename/Utils.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    BoxLChirho, GRHSChirho, GRHSsChirho, HsConDetailsChirho, HsDoFlavourChirho, HsExprChirho,
    HsLamVariantChirho, HsLocalBindsChirho, HsMatchContextChirho, HsStmtContextChirho,
    HsTypeChirho, HsWildCardBndrsChirho, LChirho, LHsExprChirho, LIdChirho, LMatchChirho,
    LPatChirho, MatchChirho, MatchGroupChirho, NameChirho, OriginChirho, PatChirho, SymbolChirho,
    WithUserRdrChirho,
};

use crate::rename_chirho::pass_chirho::RnChirho;

/// `wrapGenSpan`.
pub fn wrap_gen_chirho<T>(node_chirho: T) -> BoxLChirho<T> {
    Box::new(LChirho::no_place_chirho(node_chirho))
}

/// `genHsVar`.
pub fn gen_hs_var_chirho(name_chirho: NameChirho) -> HsExprChirho<RnChirho> {
    HsExprChirho::HsVarChirho(LChirho::no_place_chirho(
        WithUserRdrChirho::generated_chirho(name_chirho),
    ))
}

/// `genLHsVar`.
pub fn gen_l_hs_var_chirho(name_chirho: NameChirho) -> LHsExprChirho<RnChirho> {
    wrap_gen_chirho(gen_hs_var_chirho(name_chirho))
}

/// `genHsApp`.
pub fn gen_hs_app_chirho(
    function_chirho: HsExprChirho<RnChirho>,
    argument_chirho: LHsExprChirho<RnChirho>,
) -> HsExprChirho<RnChirho> {
    HsExprChirho::HsAppChirho(wrap_gen_chirho(function_chirho), argument_chirho)
}

/// `genHsExpApps`.
pub fn gen_hs_exp_apps_chirho(
    function_chirho: HsExprChirho<RnChirho>,
    arguments_chirho: impl IntoIterator<Item = LHsExprChirho<RnChirho>>,
) -> HsExprChirho<RnChirho> {
    arguments_chirho
        .into_iter()
        .fold(function_chirho, gen_hs_app_chirho)
}

/// `genHsApps`.
pub fn gen_hs_apps_chirho(
    function_chirho: NameChirho,
    arguments_chirho: impl IntoIterator<Item = LHsExprChirho<RnChirho>>,
) -> HsExprChirho<RnChirho> {
    gen_hs_exp_apps_chirho(gen_hs_var_chirho(function_chirho), arguments_chirho)
}

/// `genAppType`, of a string: `getField @"label"`.
pub fn gen_app_label_chirho(
    function_chirho: HsExprChirho<RnChirho>,
    label_chirho: SymbolChirho,
) -> HsExprChirho<RnChirho> {
    HsExprChirho::HsAppTypeChirho(
        wrap_gen_chirho(function_chirho),
        HsWildCardBndrsChirho {
            ext_chirho: Vec::new(),
            body_chirho: wrap_gen_chirho(gen_hs_ty_lit_chirho(label_chirho)),
        },
    )
}

/// `genHsTyLit`.
pub fn gen_hs_ty_lit_chirho(text_chirho: SymbolChirho) -> HsTypeChirho<RnChirho> {
    HsTypeChirho::HsTyLitChirho(
        haskelujah_syntax_chirho::hs_chirho::HsTyLitChirho::HsStrTyChirho(
            text_chirho.text_chirho().into(),
        ),
    )
}

/// `genSimpleConPat`.
pub fn gen_simple_con_pat_chirho(
    con_chirho: NameChirho,
    patterns_chirho: Vec<LPatChirho<RnChirho>>,
) -> LPatChirho<RnChirho> {
    wrap_gen_chirho(PatChirho::ConPatChirho {
        con_chirho: LChirho::no_place_chirho(WithUserRdrChirho::generated_chirho(con_chirho)),
        args_chirho: HsConDetailsChirho::PrefixConChirho(patterns_chirho),
    })
}

/// `genVarPat`.
pub fn gen_var_pat_chirho(name_chirho: NameChirho) -> LPatChirho<RnChirho> {
    wrap_gen_chirho(PatChirho::VarPatChirho(LChirho::no_place_chirho(
        name_chirho,
    )))
}

/// `genSimpleMatch`.
pub fn gen_simple_match_chirho<Body>(
    ctxt_chirho: HsMatchContextChirho<LIdChirho<RnChirho>>,
    patterns_chirho: Vec<LPatChirho<RnChirho>>,
    body_chirho: Body,
) -> LMatchChirho<RnChirho, Body> {
    LChirho::no_place_chirho(MatchChirho {
        context_chirho: ctxt_chirho,
        patterns_chirho: LChirho::no_place_chirho(patterns_chirho),
        grhss_chirho: GRHSsChirho {
            alternatives_chirho: vec![LChirho::no_place_chirho(GRHSChirho {
                guards_chirho: Vec::new(),
                body_chirho,
            })],
            locals_chirho: HsLocalBindsChirho::EmptyLocalBindsChirho,
        },
    })
}

/// `genHsLamDoExp`: `(\ patterns -> body)`, for what a `do` stands for.
pub fn gen_hs_lam_do_exp_chirho(
    flavour_chirho: HsDoFlavourChirho,
    patterns_chirho: Vec<LPatChirho<RnChirho>>,
    body_chirho: LHsExprChirho<RnChirho>,
) -> LHsExprChirho<RnChirho> {
    let match_chirho = gen_simple_match_chirho(
        HsMatchContextChirho::StmtCtxtChirho(Box::new(HsStmtContextChirho::HsDoStmtChirho(
            flavour_chirho,
        ))),
        patterns_chirho,
        body_chirho,
    );
    wrap_gen_chirho(HsExprChirho::HsParChirho(wrap_gen_chirho(
        HsExprChirho::HsLamChirho(
            HsLamVariantChirho::LamSingleChirho,
            MatchGroupChirho {
                origin_chirho: OriginChirho::GeneratedChirho,
                alternatives_chirho: LChirho::no_place_chirho(vec![match_chirho]),
            },
        ),
    )))
}
