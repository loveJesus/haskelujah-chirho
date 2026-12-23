// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Checks that representations are known at compile time: `compiler/GHC/Tc/Utils/Concrete.hs`,
//! with `makeTypeConcrete` from `Unify.hs`, of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::unify_check_chirho::{TyEqCheckerChirho, TyEqFlagsChirho};
use crate::checker_chirho::constraint_chirho::{
    CoercionChirho, CtChirho, CtOriginChirho, DelayedErrorChirho, FixedRuntimeRepContextChirho,
    FixedRuntimeRepOriginChirho, PositionChirho, RepPolyIdChirho, TypeOrKindChirho,
};
use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::checker_chirho::things_chirho::{IdChirho, TyConKeyChirho, mk_nom_eq_pred_chirho};
use crate::checker_chirho::types_chirho::{
    KindChirho, TypeChirho, is_concrete_type_chirho, mk_ty_var_ty_chirho, sort_kind_maybe_chirho,
    split_for_all_ty_vars_chirho, split_ty_con_app_no_view_maybe_chirho, type_kind_chirho,
};
use crate::checker_chirho::zonk_chirho::zonk_tc_type_chirho;

/// `ConcreteTyVars`: the variables of a function's type that have to become concrete.
pub type ConcreteTyVarsChirho = Vec<(NameChirho, &'static FixedRuntimeRepOriginChirho)>;

/// `idConcreteTvs`, for the ones with a type of their own; the representation-polymorphic
/// primitives have theirs in their details.
pub fn unsafe_coerce_concrete_tvs_chirho(id_chirho: IdChirho) -> ConcreteTyVarsChirho {
    let (vars_chirho, _) = split_for_all_ty_vars_chirho(id_chirho.type_chirho());
    let [rep_chirho, _, argument_chirho, ..] = vars_chirho[..] else {
        return Vec::new();
    };
    let context_chirho = FixedRuntimeRepContextChirho::FRRRepPolyIdChirho(
        id_chirho.name_chirho(),
        RepPolyIdChirho::RepPolyFunctionChirho,
        PositionChirho::TopChirho.arg_pos_chirho(1),
    );
    vec![(
        rep_chirho.name_chirho(),
        FixedRuntimeRepOriginChirho::new_chirho(
            mk_ty_var_ty_chirho(argument_chirho),
            context_chirho,
        ),
    )]
}

/// Whether the kind is `Type` or `UnliftedType` as they stand, so that nothing has to be shown.
fn has_constant_kind_chirho(kind_chirho: KindChirho) -> bool {
    split_ty_con_app_no_view_maybe_chirho(kind_chirho).is_some_and(|(con_chirho, args_chirho)| {
        args_chirho.is_empty()
            && (con_chirho.has_key_chirho(TyConKeyChirho::LiftedTypeKindKeyChirho)
                || con_chirho.has_key_chirho(TyConKeyChirho::UnliftedTypeKindKeyChirho))
    })
}

impl TcMChirho<'_> {
    /// Whether `hasFixedRuntimeRep` has anything to do.
    fn needs_frr_check_chirho(self, kind_chirho: KindChirho) -> bool {
        !has_constant_kind_chirho(kind_chirho) && !self.lcl_chirho.tcl_typed_bracket_chirho
    }

    /// `hasFixedRuntimeRep`: the type's representation is made equal to a concrete one. GHC
    /// casts the type along the coercion; here the type stays, for equal kinds are one kind.
    pub fn has_fixed_runtime_rep_chirho(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
        ty_chirho: TypeChirho,
    ) -> CoercionChirho {
        let kind_chirho = type_kind_chirho(ty_chirho);
        if !self.needs_frr_check_chirho(kind_chirho) {
            return CoercionChirho::ReflChirho;
        }
        let origin_chirho = FixedRuntimeRepOriginChirho::new_chirho(ty_chirho, context_chirho);
        // `unifyConcrete_kind`.
        let (_, rep_chirho) =
            sort_kind_maybe_chirho(kind_chirho).expect("a type of kind TYPE r or CONSTRAINT r");
        self.unify_concrete_chirho("cx", origin_chirho, rep_chirho)
    }

    /// `hasFixedRuntimeRep_syntactic`: only what is concrete already will do.
    pub fn has_fixed_runtime_rep_syntactic_chirho(
        self,
        context_chirho: FixedRuntimeRepContextChirho,
        ty_chirho: TypeChirho,
    ) {
        let kind_chirho = type_kind_chirho(ty_chirho);
        if self.needs_frr_check_chirho(kind_chirho) {
            self.ensure_concrete_chirho(
                FixedRuntimeRepOriginChirho::new_chirho(ty_chirho, context_chirho),
                kind_chirho,
            );
        }
    }

    /// `unifyConcrete`.
    pub fn unify_concrete_chirho(
        self,
        text_chirho: &str,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
        ty_chirho: TypeChirho,
    ) -> CoercionChirho {
        let (co_chirho, _, cts_chirho) =
            self.make_type_concrete_chirho(text_chirho, origin_chirho, ty_chirho);
        self.emit_simples_chirho(cts_chirho);
        co_chirho
    }

    /// `ensureConcrete`: gives the concrete type.
    pub fn ensure_concrete_chirho(
        self,
        nce_frr_origin_chirho: &'static FixedRuntimeRepOriginChirho,
        kind_chirho: KindChirho,
    ) -> KindChirho {
        let (_, concrete_chirho, cts_chirho) =
            self.make_type_concrete_chirho("cx", nce_frr_origin_chirho, kind_chirho);
        if !cts_chirho.is_empty() {
            let origin_chirho = CtOriginChirho::FRROriginChirho(nce_frr_origin_chirho);
            self.emit_delayed_error_chirho(DelayedErrorChirho::DeNotConcreteChirho {
                nce_loc_chirho: self
                    .ct_loc_chirho(origin_chirho, Some(TypeOrKindChirho::KindLevelChirho)),
                nce_frr_origin_chirho,
            });
        }
        concrete_chirho
    }

    /// `makeTypeConcrete`: a concrete type equal to this one, if the constraints hold.
    pub fn make_type_concrete_chirho(
        self,
        text_chirho: &str,
        origin_chirho: &'static FixedRuntimeRepOriginChirho,
        ty_chirho: TypeChirho,
    ) -> (CoercionChirho, TypeChirho, Vec<CtChirho>) {
        let ty_chirho = zonk_tc_type_chirho(ty_chirho);
        let mut checker_chirho = TyEqCheckerChirho::new_chirho(self);
        if let Ok(reduction_chirho) = checker_chirho
            .check_ty_eq_rhs_chirho(&TyEqFlagsChirho::concrete_chirho(origin_chirho), ty_chirho)
        {
            return (
                reduction_chirho.rd_co_chirho,
                reduction_chirho.rd_type_chirho,
                Vec::new(),
            );
        }
        let kind_chirho = type_kind_chirho(ty_chirho);
        let (concrete_kind_chirho, mut cts_chirho) = if is_concrete_type_chirho(kind_chirho) {
            (kind_chirho, Vec::new())
        } else {
            let (_, concrete_chirho, cts_chirho) =
                self.make_type_concrete_chirho(text_chirho, origin_chirho, kind_chirho);
            (concrete_chirho, cts_chirho)
        };
        let concrete_chirho = mk_ty_var_ty_chirho(self.new_concrete_ty_var_chirho(
            origin_chirho,
            text_chirho,
            concrete_kind_chirho,
        ));
        let evidence_chirho = self.new_wanted_chirho(
            CtOriginChirho::FRROriginChirho(origin_chirho),
            Some(TypeOrKindChirho::KindLevelChirho),
            mk_nom_eq_pred_chirho(ty_chirho, concrete_chirho),
        );
        let co_chirho = evidence_chirho.coercion_chirho();
        cts_chirho.push(CtChirho::CNonCanonicalChirho(evidence_chirho));
        (co_chirho, concrete_chirho, cts_chirho)
    }
}
