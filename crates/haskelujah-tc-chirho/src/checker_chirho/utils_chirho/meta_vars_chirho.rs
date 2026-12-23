// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! New type variables for the checker to solve, and promotion of the ones there are. The
//! first half of `compiler/GHC/Tc/Utils/TcMType.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::Cell;

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho};

use crate::checker_chirho::constraint_chirho::{
    FixedRuntimeRepContextChirho, FixedRuntimeRepOriginChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{
    TyConKeyChirho, lifted_type_kind_chirho, ty_con_chirho, ty_con_ty_chirho,
};
use crate::checker_chirho::types_chirho::{
    KindChirho, MetaDetailsChirho, MetaInfoChirho, MetaTvChirho, SkolemInfoChirho, SubstChirho,
    TcLevelChirho, TcTyVarDetailsChirho, TyVarChirho, TyVarSetChirho, TypeChirho, VarBndrChirho,
    mk_ty_con_app_chirho, mk_ty_var_ty_chirho, mk_type_app_chirho,
};
use crate::checker_chirho::zonk_chirho::write_meta_ty_var_chirho;

/// `metaInfoToTyVarName`.
fn meta_info_name_chirho(info_chirho: MetaInfoChirho) -> &'static str {
    match info_chirho {
        MetaInfoChirho::TauTvChirho => "t",
        MetaInfoChirho::TyVarTvChirho => "a",
        MetaInfoChirho::RuntimeUnkTvChirho => "r",
        MetaInfoChirho::CycleBreakerTvChirho => "b",
        MetaInfoChirho::ConcreteTvChirho(_) => "c",
    }
}

/// The details of an open variable of the level.
fn meta_details_at_chirho(
    info_chirho: MetaInfoChirho,
    level_chirho: TcLevelChirho,
) -> &'static TcTyVarDetailsChirho {
    TcTyVarDetailsChirho::MetaTvChirho(MetaTvChirho {
        mtv_info_chirho: info_chirho,
        mtv_ref_chirho: Cell::new(MetaDetailsChirho::FlexiChirho),
        mtv_tclvl_chirho: level_chirho,
    })
    .leak_chirho()
}

/// `setNameUnique` with a new unique, of a name bound inside a declaration.
pub(super) fn refreshed_chirho(name_chirho: NameChirho) -> NameChirho {
    NameChirho::internal_chirho(name_chirho.occ_chirho(), name_chirho.span_chirho())
}

impl TcMChirho<'_> {
    /// `newMetaTyVarName`.
    fn new_meta_ty_var_name_chirho(self, text_chirho: &str) -> NameChirho {
        self.new_sys_name_chirho(OccNameChirho::tv_chirho(text_chirho))
    }

    /// `newNamedAnonMetaTyVar`.
    pub fn new_named_meta_ty_var_chirho(
        self,
        text_chirho: &str,
        info_chirho: MetaInfoChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        TyVarChirho::new_tc_chirho(
            self.new_meta_ty_var_name_chirho(text_chirho),
            kind_chirho,
            meta_details_at_chirho(info_chirho, self.level_chirho()),
        )
    }

    /// `newAnonMetaTyVar`.
    pub fn new_anon_meta_ty_var_chirho(
        self,
        info_chirho: MetaInfoChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        self.new_named_meta_ty_var_chirho(
            meta_info_name_chirho(info_chirho),
            info_chirho,
            kind_chirho,
        )
    }

    /// `newMetaKindVar`.
    pub fn new_meta_kind_var_chirho(self) -> KindChirho {
        mk_ty_var_ty_chirho(self.new_named_meta_ty_var_chirho(
            "k",
            MetaInfoChirho::TauTvChirho,
            lifted_type_kind_chirho(),
        ))
    }

    /// `newFlexiTyVar`.
    pub fn new_flexi_ty_var_chirho(self, kind_chirho: KindChirho) -> TyVarChirho {
        self.new_anon_meta_ty_var_chirho(MetaInfoChirho::TauTvChirho, kind_chirho)
    }

    /// `newFlexiTyVarTy`.
    pub fn new_flexi_ty_var_ty_chirho(self, kind_chirho: KindChirho) -> TypeChirho {
        mk_ty_var_ty_chirho(self.new_flexi_ty_var_chirho(kind_chirho))
    }

    /// `newMultiplicityVar`.
    pub fn new_multiplicity_var_chirho(self) -> TypeChirho {
        self.new_flexi_ty_var_ty_chirho(ty_con_ty_chirho(TyConKeyChirho::MultiplicityKeyChirho))
    }

    /// `newOpenTypeKind`: `TYPE r` for an unknown `r`.
    pub fn new_open_type_kind_chirho(self) -> KindChirho {
        mk_type_app_chirho(
            self.new_flexi_ty_var_ty_chirho(ty_con_ty_chirho(TyConKeyChirho::RuntimeRepKeyChirho)),
        )
    }

    /// `newOpenFlexiTyVar`.
    pub fn new_open_flexi_ty_var_chirho(self) -> TyVarChirho {
        self.new_flexi_ty_var_chirho(self.new_open_type_kind_chirho())
    }

    /// `newOpenFlexiTyVarTy`.
    pub fn new_open_flexi_ty_var_ty_chirho(self) -> TypeChirho {
        mk_ty_var_ty_chirho(self.new_open_flexi_ty_var_chirho())
    }

    /// `newOpenBoxedTypeKind`.
    pub fn new_open_boxed_type_kind_chirho(self) -> KindChirho {
        let levity_chirho =
            self.new_flexi_ty_var_ty_chirho(ty_con_ty_chirho(TyConKeyChirho::LevityKeyChirho));
        mk_type_app_chirho(mk_ty_con_app_chirho(
            ty_con_chirho(TyConKeyChirho::BoxedRepKeyChirho),
            &[levity_chirho],
        ))
    }

    /// `newOpenFlexiFRRTyVar`: a type whose representation has to turn out concrete.
    pub fn new_open_flexi_frr_ty_var_chirho(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
    ) -> TyVarChirho {
        if self.lcl_chirho.tcl_typed_bracket_chirho {
            return self.new_open_flexi_ty_var_chirho();
        }
        let origin_chirho = FixedRuntimeRepOriginChirho::without_type_chirho(context_chirho);
        let rep_chirho = self.new_concrete_ty_var_chirho(
            origin_chirho,
            "cx",
            ty_con_ty_chirho(TyConKeyChirho::RuntimeRepKeyChirho),
        );
        let var_chirho =
            self.new_flexi_ty_var_chirho(mk_type_app_chirho(mk_ty_var_ty_chirho(rep_chirho)));
        origin_chirho.set_type_chirho(mk_ty_var_ty_chirho(var_chirho));
        var_chirho
    }

    /// `newOpenFlexiFRRTyVarTy`.
    pub fn new_open_flexi_frr_ty_var_ty_chirho(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
    ) -> TypeChirho {
        mk_ty_var_ty_chirho(self.new_open_flexi_frr_ty_var_chirho(context_chirho))
    }

    /// `newConcreteTyVar`.
    pub fn new_concrete_ty_var_chirho(
        self,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
        text_chirho: &str,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        self.new_named_meta_ty_var_chirho(
            text_chirho,
            self.concrete_info_chirho(origin_chirho),
            kind_chirho,
        )
    }

    /// In a typed quotation nothing has to be concrete.
    fn concrete_info_chirho(
        self,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
    ) -> MetaInfoChirho {
        if self.lcl_chirho.tcl_typed_bracket_chirho {
            MetaInfoChirho::TauTvChirho
        } else {
            MetaInfoChirho::ConcreteTvChirho(origin_chirho)
        }
    }

    /// `newMetaTyVarTyAtLevel`.
    pub fn new_meta_ty_var_ty_at_chirho(
        self,
        level_chirho: TcLevelChirho,
        kind_chirho: KindChirho,
    ) -> TypeChirho {
        self.meta_at_chirho("p", MetaInfoChirho::TauTvChirho, level_chirho, kind_chirho)
    }

    /// `newConcreteTyVarTyAtLevel`.
    pub fn new_concrete_ty_var_ty_at_chirho(
        self,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
        level_chirho: TcLevelChirho,
        kind_chirho: KindChirho,
    ) -> TypeChirho {
        self.meta_at_chirho(
            "c",
            MetaInfoChirho::ConcreteTvChirho(origin_chirho),
            level_chirho,
            kind_chirho,
        )
    }

    fn meta_at_chirho(
        self,
        text_chirho: &str,
        info_chirho: MetaInfoChirho,
        level_chirho: TcLevelChirho,
        kind_chirho: KindChirho,
    ) -> TypeChirho {
        mk_ty_var_ty_chirho(TyVarChirho::new_tc_chirho(
            self.new_meta_ty_var_name_chirho(text_chirho),
            kind_chirho,
            meta_details_at_chirho(info_chirho, level_chirho),
        ))
    }

    /// `newCycleBreakerTyVar`.
    pub fn new_cycle_breaker_ty_var_chirho(self, kind_chirho: KindChirho) -> TyVarChirho {
        self.new_named_meta_ty_var_chirho("cbv", MetaInfoChirho::CycleBreakerTvChirho, kind_chirho)
    }

    /// `newSkolemTyVar`.
    pub fn new_skolem_ty_var_chirho(
        self,
        info_chirho: SkolemInfoChirho,
        name_chirho: NameChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        TyVarChirho::new_tc_chirho(
            name_chirho,
            kind_chirho,
            skolem_details_chirho(info_chirho, self.level_chirho(), false),
        )
    }

    /// `newTyVarTyVar`: a variable that may only stand for another one, under its own name.
    pub fn new_ty_var_ty_var_chirho(
        self,
        name_chirho: NameChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        TyVarChirho::new_tc_chirho(
            name_chirho,
            kind_chirho,
            meta_details_at_chirho(MetaInfoChirho::TyVarTvChirho, self.level_chirho()),
        )
    }

    /// `cloneTyVarTyVar`.
    pub fn clone_ty_var_ty_var_chirho(
        self,
        name_chirho: NameChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        self.new_ty_var_ty_var_chirho(refreshed_chirho(name_chirho), kind_chirho)
    }

    /// `newPatTyVar`.
    pub fn new_pat_ty_var_chirho(
        self,
        name_chirho: NameChirho,
        kind_chirho: KindChirho,
    ) -> TyVarChirho {
        TyVarChirho::new_tc_chirho(
            refreshed_chirho(name_chirho),
            kind_chirho,
            meta_details_at_chirho(MetaInfoChirho::TauTvChirho, self.level_chirho()),
        )
    }

    /// `cloneMetaTyVarWithInfo`.
    pub fn clone_meta_ty_var_with_info_chirho(
        self,
        info_chirho: MetaInfoChirho,
        level_chirho: TcLevelChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        TyVarChirho::new_tc_chirho(
            self.new_sys_name_chirho(var_chirho.name_chirho().occ_chirho()),
            var_chirho.kind_chirho(),
            meta_details_at_chirho(info_chirho, level_chirho),
        )
    }

    // Instantiation of bound variables, one after the other.

    /// `new_meta_tv_x`.
    fn new_meta_tv_x_chirho(
        self,
        info_chirho: MetaInfoChirho,
        subst_chirho: &mut SubstChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        let new_chirho = TyVarChirho::new_tc_chirho(
            self.new_sys_name_chirho(var_chirho.name_chirho().occ_chirho()),
            subst_chirho.subst_ty_chirho(var_chirho.kind_chirho()),
            meta_details_at_chirho(info_chirho, self.level_chirho()),
        );
        subst_chirho.extend_with_clone_chirho(var_chirho, new_chirho);
        new_chirho
    }

    /// `newMetaTyVarX`.
    pub fn new_meta_ty_var_x_chirho(
        self,
        subst_chirho: &mut SubstChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        self.new_meta_tv_x_chirho(MetaInfoChirho::TauTvChirho, subst_chirho, var_chirho)
    }

    /// `newMetaTyVarsX`.
    pub fn new_meta_ty_vars_x_chirho(
        self,
        subst_chirho: &mut SubstChirho,
        vars_chirho: &[TyVarChirho],
    ) -> Vec<TyVarChirho> {
        vars_chirho
            .iter()
            .map(|var_chirho| self.new_meta_ty_var_x_chirho(subst_chirho, *var_chirho))
            .collect()
    }

    /// `newMetaTyVars`.
    pub fn new_meta_ty_vars_chirho(
        self,
        vars_chirho: &[TyVarChirho],
    ) -> (SubstChirho, Vec<TyVarChirho>) {
        let mut subst_chirho = SubstChirho::default();
        let new_chirho = self.new_meta_ty_vars_x_chirho(&mut subst_chirho, vars_chirho);
        (subst_chirho, new_chirho)
    }

    /// `newConcreteTyVarX`.
    pub fn new_concrete_ty_var_x_chirho(
        self,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
        subst_chirho: &mut SubstChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        self.new_meta_tv_x_chirho(
            self.concrete_info_chirho(origin_chirho),
            subst_chirho,
            var_chirho,
        )
    }

    /// `newMetaTyVarTyVarX`.
    pub fn new_meta_ty_var_ty_var_x_chirho(
        self,
        subst_chirho: &mut SubstChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        self.new_meta_tv_x_chirho(MetaInfoChirho::TyVarTvChirho, subst_chirho, var_chirho)
    }

    /// `newWildCardX`.
    pub fn new_wild_card_x_chirho(
        self,
        subst_chirho: &mut SubstChirho,
        var_chirho: TyVarChirho,
    ) -> TyVarChirho {
        let new_chirho =
            self.new_flexi_ty_var_chirho(subst_chirho.subst_ty_chirho(var_chirho.kind_chirho()));
        subst_chirho.extend_with_clone_chirho(var_chirho, new_chirho);
        new_chirho
    }

    // Promotion.

    /// `promoteMetaTyVarTo`: solves a variable that is deeper than the level with one of the
    /// level; tells whether it did.
    pub fn promote_meta_ty_var_to_chirho(
        self,
        level_chirho: TcLevelChirho,
        var_chirho: TyVarChirho,
    ) -> bool {
        let Some(meta_chirho) = var_chirho.meta_chirho() else {
            return false;
        };
        if !var_chirho
            .level_chirho()
            .strictly_deeper_than_chirho(level_chirho)
        {
            return false;
        }
        let promoted_chirho = self.clone_meta_ty_var_with_info_chirho(
            meta_chirho.mtv_info_chirho,
            level_chirho,
            var_chirho,
        );
        write_meta_ty_var_chirho(var_chirho, mk_ty_var_ty_chirho(promoted_chirho));
        true
    }

    /// `promoteTyVarSet`.
    pub fn promote_ty_var_set_chirho(self, vars_chirho: &TyVarSetChirho) -> bool {
        let level_chirho = self.level_chirho();
        vars_chirho
            .iter_chirho()
            .filter(|var_chirho| var_chirho.is_promotable_meta_ty_var_chirho())
            .fold(false, |any_chirho, var_chirho| {
                self.promote_meta_ty_var_to_chirho(level_chirho, var_chirho) || any_chirho
            })
    }
}

/// The details of a skolem.
pub(super) fn skolem_details_chirho(
    info_chirho: SkolemInfoChirho,
    level_chirho: TcLevelChirho,
    overlappable_chirho: bool,
) -> &'static TcTyVarDetailsChirho {
    TcTyVarDetailsChirho::SkolemTvChirho {
        info_chirho,
        level_chirho,
        overlappable_chirho,
    }
    .leak_chirho()
}

/// `mkForAllTyBinder` over the variables of others.
pub(super) fn same_flags_chirho<F: Copy>(
    binders_chirho: &[VarBndrChirho<F>],
    vars_chirho: &[TyVarChirho],
) -> Vec<VarBndrChirho<F>> {
    binders_chirho
        .iter()
        .zip(vars_chirho)
        .map(|(binder_chirho, var_chirho)| binder_chirho.with_var_chirho(*var_chirho))
        .collect()
}
