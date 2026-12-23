// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Data constructors: `compiler/GHC/Core/DataCon.hs`, with `buildDataCon` of
//! `compiler/GHC/Tc/TyCl/Build.hs` and the ids `compiler/GHC/Types/Id/Make.hs` makes for
//! one.
//!
//! GHC's optimiser may store a strict field's own fields in place of a pointer to it. We
//! do not, so a constructor's stored arguments are its arguments, after its context.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    NameChirho, OccNameChirho, RoleChirho, SrcStrictnessChirho, SrcUnpackednessChirho, SymbolChirho,
};

use super::id_chirho::{IdChirho, IdDetailsChirho};
use super::names_chirho::{
    FieldLabelChirho, mk_data_con_worker_occ_chirho, mk_data_con_wrapper_occ_chirho,
    new_implicit_binder_chirho,
};
use super::predicate_chirho::mk_nom_eq_pred_chirho;
use super::ty_con_chirho::{
    TyConBndrVisChirho, TyConChirho, TyConDetailsChirho, TyConSignatureChirho,
    mk_anon_ty_con_binders_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyBinderChirho, PredTypeChirho, ScaledChirho, SubstChirho, TyVarChirho, TypeChirho,
    VarBndrChirho, binder_vars_chirho, is_one_ty_chirho, is_ty_var_ty_chirho,
    mk_for_all_tys_chirho, mk_inf_for_all_tys_chirho, mk_invis_fun_tys_chirho,
    mk_scaled_fun_tys_chirho, mk_scaled_function_tys_chirho, mk_ty_con_app_chirho,
    mk_ty_var_ty_chirho, mk_ty_var_tys_chirho, subst_theta_with_chirho, ty_co_vars_of_type_chirho,
    ty_co_vars_of_types_chirho,
};

/// `HsSrcBang`: what the program wrote on a field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HsSrcBangChirho {
    pub unpackedness_chirho: SrcUnpackednessChirho,
    pub strictness_chirho: SrcStrictnessChirho,
}

/// `HsImplBang`: how GHC stores the field. For a library's constructor this is what GHC
/// decided when it compiled the library.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HsImplBangChirho {
    HsLazyChirho,
    HsStrictChirho,
    HsUnpackChirho,
}

impl HsImplBangChirho {
    /// `isBanged`: the constructor evaluates the field.
    pub fn is_banged_chirho(self) -> bool {
        self != Self::HsLazyChirho
    }
}

/// `EqSpec`: a universal variable and what a GADT constructor says it is.
#[derive(Clone, Copy, Debug)]
pub struct EqSpecChirho {
    pub var_chirho: TyVarChirho,
    pub type_chirho: TypeChirho,
}

impl EqSpecChirho {
    /// `eqSpecPreds`, for one of them.
    pub fn pred_chirho(self) -> PredTypeChirho {
        mk_nom_eq_pred_chirho(mk_ty_var_ty_chirho(self.var_chirho), self.type_chirho)
    }
}

/// The part of a constructor's type that is made when somebody looks at it.
pub struct DataConSignatureChirho {
    pub eq_spec_chirho: Vec<EqSpecChirho>,
    /// `dcOtherTheta`: its context, without the equalities of `eq_spec_chirho`.
    pub theta_chirho: Vec<PredTypeChirho>,
    /// One for each argument, or none.
    pub impl_bangs_chirho: Vec<HsImplBangChirho>,
}

/// What `mkDataCon` takes.
pub struct DataConPartsChirho {
    pub name_chirho: NameChirho,
    /// `ConTag`: its place among the type's constructors, counted from one.
    pub tag_chirho: usize,
    pub is_infix_chirho: bool,
    pub rep_ty_con_chirho: TyConChirho,
    /// The type constructor's parameters.
    pub univ_ty_vars_chirho: Vec<TyVarChirho>,
    pub ex_ty_vars_chirho: Vec<TyVarChirho>,
    /// All its variables, in the order the program gives them.
    pub user_ty_var_binders_chirho: Vec<ForAllTyBinderChirho>,
    pub src_bangs_chirho: Vec<HsSrcBangChirho>,
    pub fields_chirho: Vec<FieldLabelChirho>,
    pub signature_chirho: LazyChirho<DataConSignatureChirho>,
    pub orig_arg_tys_chirho: LazyChirho<Vec<ScaledChirho>>,
    pub orig_res_ty_chirho: LazyChirho<TypeChirho>,
    /// Whether it has a wrapper, if GHC decided that when it compiled the constructor's
    /// module.
    pub has_wrapper_chirho: Option<bool>,
}

struct DataConDataChirho {
    parts_chirho: DataConPartsChirho,
    /// `dcStupidTheta`: the part of the type's old-style context that is about variables of
    /// its arguments.
    stupid_theta_chirho: LazyChirho<Vec<PredTypeChirho>>,
    work_id_chirho: LazyChirho<IdChirho>,
    wrap_id_chirho: LazyChirho<Option<IdChirho>>,
    promoted_chirho: LazyChirho<TyConChirho>,
}

/// `DataCon`: equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct DataConChirho(&'static DataConDataChirho);

impl DataConChirho {
    /// `buildDataCon`.
    pub fn build_chirho(parts_chirho: DataConPartsChirho) -> Self {
        let con_chirho = Self(Box::leak(Box::new(DataConDataChirho {
            parts_chirho,
            stupid_theta_chirho: LazyChirho::hole_chirho(),
            work_id_chirho: LazyChirho::hole_chirho(),
            wrap_id_chirho: LazyChirho::hole_chirho(),
            promoted_chirho: LazyChirho::hole_chirho(),
        })));
        let data_chirho = con_chirho.0;
        data_chirho
            .stupid_theta_chirho
            .defer_chirho(move || con_chirho.make_stupid_theta_chirho());
        data_chirho.work_id_chirho.defer_chirho(move || {
            con_chirho.make_id_chirho(
                mk_data_con_worker_occ_chirho,
                // A newtype's constructor is only its wrapper: it does nothing.
                if con_chirho.is_new_data_con_chirho() {
                    IdDetailsChirho::DataConWrapIdChirho(con_chirho)
                } else {
                    IdDetailsChirho::DataConWorkIdChirho(con_chirho)
                },
                Self::rep_type_chirho,
            )
        });
        data_chirho.wrap_id_chirho.defer_chirho(move || {
            con_chirho.has_wrapper_chirho().then(|| {
                con_chirho.make_id_chirho(
                    mk_data_con_wrapper_occ_chirho,
                    IdDetailsChirho::DataConWrapIdChirho(con_chirho),
                    Self::wrapper_type_chirho,
                )
            })
        });
        data_chirho
            .promoted_chirho
            .defer_chirho(move || con_chirho.make_promoted_chirho());
        con_chirho
    }

    fn make_id_chirho(
        self,
        occ_chirho: fn(OccNameChirho) -> OccNameChirho,
        details_chirho: IdDetailsChirho,
        type_chirho: fn(Self) -> TypeChirho,
    ) -> IdChirho {
        let name_chirho = self.name_chirho();
        IdChirho::new_global_chirho(
            new_implicit_binder_chirho(name_chirho, occ_chirho(name_chirho.occ_chirho())),
            LazyChirho::ready_chirho(details_chirho),
            LazyChirho::new_chirho(move || type_chirho(self)),
        )
    }

    /// `mkDataConStupidTheta`.
    fn make_stupid_theta_chirho(self) -> Vec<PredTypeChirho> {
        let con_chirho = self.ty_con_chirho();
        let theta_chirho = con_chirho.ty_con_stupid_theta_chirho();
        if theta_chirho.is_empty() {
            return Vec::new();
        }
        let args_chirho: Vec<_> = self
            .orig_arg_tys_chirho()
            .iter()
            .map(|arg_chirho| arg_chirho.scaled_thing_chirho)
            .collect();
        let mentioned_chirho = ty_co_vars_of_types_chirho(&args_chirho);
        subst_theta_with_chirho(
            con_chirho.ty_con_ty_vars_chirho(),
            &mk_ty_var_tys_chirho(self.univ_ty_vars_chirho()),
            theta_chirho,
        )
        .into_iter()
        .filter(|pred_chirho| {
            ty_co_vars_of_type_chirho(*pred_chirho).intersects_chirho(&mentioned_chirho)
        })
        .collect()
    }

    /// `mkPromotedDataCon`: the constructor as a type. Its context is no part of its kind.
    fn make_promoted_chirho(self) -> TyConChirho {
        let signature_chirho = LazyChirho::new_chirho(move || {
            let mut binders_chirho: Vec<_> = self
                .user_ty_var_binders_chirho()
                .iter()
                .map(|binder_chirho| {
                    VarBndrChirho::new_chirho(
                        binder_chirho.var_chirho,
                        TyConBndrVisChirho::NamedTcbChirho(binder_chirho.flag_chirho),
                    )
                })
                .collect();
            let args_chirho = self.orig_arg_tys_chirho();
            let theta_chirho = self.other_theta_chirho();
            let vars_chirho: Vec<_> = fresh_names_chirho(self.user_ty_var_binders_chirho())
                .skip(theta_chirho.len())
                .zip(args_chirho)
                .map(|(name_chirho, arg_chirho)| {
                    TyVarChirho::new_chirho(name_chirho, arg_chirho.scaled_thing_chirho)
                })
                .collect();
            binders_chirho.extend(mk_anon_ty_con_binders_chirho(&vars_chirho));
            let named_chirho = self.univ_ty_vars_chirho().len() + self.ex_ty_vars_chirho().len();
            let mut roles_chirho = vec![RoleChirho::NominalChirho; named_chirho];
            roles_chirho.resize(
                named_chirho + theta_chirho.len() + args_chirho.len(),
                RoleChirho::RepresentationalChirho,
            );
            TyConSignatureChirho::new_chirho(
                binders_chirho,
                self.orig_res_ty_chirho(),
                roles_chirho,
            )
        });
        TyConChirho::new_chirho(
            self.name_chirho(),
            signature_chirho,
            TyConDetailsChirho::PromotedDataConChirho(self),
        )
    }

    fn parts_chirho(self) -> &'static DataConPartsChirho {
        &self.0.parts_chirho
    }

    pub fn name_chirho(self) -> NameChirho {
        self.parts_chirho().name_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.name_chirho().unique_chirho()
    }

    /// `dataConTag`, counted from one.
    pub fn tag_chirho(self) -> usize {
        self.parts_chirho().tag_chirho
    }

    /// `dataConTyCon`: for a data family's instance, the instance's own type constructor.
    pub fn ty_con_chirho(self) -> TyConChirho {
        self.parts_chirho().rep_ty_con_chirho
    }

    /// `dataConOrigTyCon`: for a data family's instance, the family.
    pub fn orig_ty_con_chirho(self) -> TyConChirho {
        let con_chirho = self.ty_con_chirho();
        con_chirho
            .ty_con_fam_inst_sig_maybe_chirho()
            .map_or(con_chirho, |(family_chirho, ..)| family_chirho)
    }

    pub fn is_infix_chirho(self) -> bool {
        self.parts_chirho().is_infix_chirho
    }

    pub fn univ_ty_vars_chirho(self) -> &'static [TyVarChirho] {
        &self.parts_chirho().univ_ty_vars_chirho
    }

    pub fn ex_ty_vars_chirho(self) -> &'static [TyVarChirho] {
        &self.parts_chirho().ex_ty_vars_chirho
    }

    /// `dataConUnivAndExTyCoVars`.
    pub fn univ_and_ex_ty_vars_chirho(self) -> Vec<TyVarChirho> {
        [self.univ_ty_vars_chirho(), self.ex_ty_vars_chirho()].concat()
    }

    pub fn user_ty_var_binders_chirho(self) -> &'static [ForAllTyBinderChirho] {
        &self.parts_chirho().user_ty_var_binders_chirho
    }

    pub fn user_ty_vars_chirho(self) -> Vec<TyVarChirho> {
        binder_vars_chirho(self.user_ty_var_binders_chirho())
    }

    pub fn eq_spec_chirho(self) -> &'static [EqSpecChirho] {
        &self.parts_chirho().signature_chirho.eq_spec_chirho
    }

    /// `dataConTheta`: its context with the equalities of its result type.
    pub fn theta_chirho(self) -> Vec<PredTypeChirho> {
        self.eq_spec_chirho()
            .iter()
            .map(|spec_chirho| spec_chirho.pred_chirho())
            .chain(self.other_theta_chirho().iter().copied())
            .collect()
    }

    /// `dataConOtherTheta`: its context as written.
    pub fn other_theta_chirho(self) -> &'static [PredTypeChirho] {
        &self.parts_chirho().signature_chirho.theta_chirho
    }

    pub fn stupid_theta_chirho(self) -> &'static [PredTypeChirho] {
        &self.0.stupid_theta_chirho
    }

    pub fn orig_arg_tys_chirho(self) -> &'static [ScaledChirho] {
        &self.parts_chirho().orig_arg_tys_chirho
    }

    /// `dataConOrigResTy`: for a data family's instance, the family at the instance's types.
    pub fn orig_res_ty_chirho(self) -> TypeChirho {
        *self.parts_chirho().orig_res_ty_chirho
    }

    pub fn field_labels_chirho(self) -> &'static [FieldLabelChirho] {
        &self.parts_chirho().fields_chirho
    }

    /// `dataConFieldType_maybe`.
    pub fn field_type_maybe_chirho(
        self,
        label_chirho: SymbolChirho,
    ) -> Option<(FieldLabelChirho, TypeChirho)> {
        self.field_labels_chirho()
            .iter()
            .zip(self.orig_arg_tys_chirho())
            .find(|(field_chirho, _)| field_chirho.fl_label_chirho() == label_chirho)
            .map(|(field_chirho, arg_chirho)| (*field_chirho, arg_chirho.scaled_thing_chirho))
    }

    pub fn src_bangs_chirho(self) -> &'static [HsSrcBangChirho] {
        &self.parts_chirho().src_bangs_chirho
    }

    pub fn impl_bangs_chirho(self) -> &'static [HsImplBangChirho] {
        &self.parts_chirho().signature_chirho.impl_bangs_chirho
    }

    pub fn source_arity_chirho(self) -> usize {
        self.orig_arg_tys_chirho().len()
    }

    /// `dataConVisArity`: how many arguments a use of it must give, `forall a ->` included.
    pub fn vis_arity_chirho(self) -> usize {
        self.source_arity_chirho()
            + self
                .user_ty_var_binders_chirho()
                .iter()
                .filter(|binder_chirho| binder_chirho.flag_chirho.is_visible_chirho())
                .count()
    }

    /// `dataConRepArgTys`: what the constructor holds.
    pub fn rep_arg_tys_chirho(self) -> Vec<ScaledChirho> {
        let args_chirho = self.orig_arg_tys_chirho();
        if self.is_type_data_con_chirho() {
            return args_chirho.to_vec();
        }
        self.theta_chirho()
            .into_iter()
            .map(ScaledChirho::unrestricted_chirho)
            .chain(args_chirho.iter().copied())
            .collect()
    }

    /// `dataConRepType`: the worker's type.
    pub fn rep_type_chirho(self) -> TypeChirho {
        if !self.has_wrapper_chirho() {
            return self.wrapper_type_chirho();
        }
        let result_chirho = mk_ty_con_app_chirho(
            self.ty_con_chirho(),
            &mk_ty_var_tys_chirho(self.univ_ty_vars_chirho()),
        );
        mk_inf_for_all_tys_chirho(
            &self.univ_and_ex_ty_vars_chirho(),
            mk_scaled_function_tys_chirho(&self.rep_arg_tys_chirho(), result_chirho),
        )
    }

    /// `dataConWrapperType`: the type a program sees.
    pub fn wrapper_type_chirho(self) -> TypeChirho {
        self.type_at_chirho(self.orig_arg_tys_chirho())
    }

    /// `dataConNonlinearType`: the same with `->` where the program can read `%1 ->`.
    pub fn nonlinear_type_chirho(self) -> TypeChirho {
        let args_chirho: Vec<_> = self
            .orig_arg_tys_chirho()
            .iter()
            .map(|arg_chirho| {
                if is_one_ty_chirho(arg_chirho.scaled_mult_chirho) {
                    ScaledChirho::unrestricted_chirho(arg_chirho.scaled_thing_chirho)
                } else {
                    *arg_chirho
                }
            })
            .collect();
        self.type_at_chirho(&args_chirho)
    }

    fn type_at_chirho(self, args_chirho: &[ScaledChirho]) -> TypeChirho {
        let theta_chirho = [self.stupid_theta_chirho(), self.other_theta_chirho()].concat();
        mk_for_all_tys_chirho(
            self.user_ty_var_binders_chirho(),
            mk_invis_fun_tys_chirho(
                &theta_chirho,
                mk_scaled_fun_tys_chirho(args_chirho, self.orig_res_ty_chirho()),
            ),
        )
    }

    /// `dataConInstSig`: at the universal variables' types, its existential variables, its
    /// whole context and its arguments.
    pub fn inst_sig_chirho(
        self,
        univ_tys_chirho: &[TypeChirho],
    ) -> (Vec<TyVarChirho>, Vec<PredTypeChirho>, Vec<TypeChirho>) {
        let mut subst_chirho = SubstChirho::zip_chirho(self.univ_ty_vars_chirho(), univ_tys_chirho);
        let ex_chirho = subst_chirho.subst_ty_var_bndrs_chirho(self.ex_ty_vars_chirho());
        let args_chirho = self
            .orig_arg_tys_chirho()
            .iter()
            .map(|arg_chirho| subst_chirho.subst_ty_chirho(arg_chirho.scaled_thing_chirho))
            .collect();
        (
            ex_chirho,
            subst_chirho.subst_tys_chirho(&self.theta_chirho()),
            args_chirho,
        )
    }

    /// `dataConInstArgTys`: what it holds at the type constructor's arguments.
    ///
    /// # Panics
    ///
    /// If it has existential variables.
    pub fn inst_arg_tys_chirho(self, args_chirho: &[TypeChirho]) -> Vec<ScaledChirho> {
        assert!(
            self.ex_ty_vars_chirho().is_empty(),
            "{self:?} has existential variables"
        );
        SubstChirho::zip_chirho(self.univ_ty_vars_chirho(), args_chirho)
            .subst_scaled_tys_chirho(&self.rep_arg_tys_chirho())
    }

    /// `dataConInstOrigArgTys`: its arguments at the types of all its variables, universal
    /// and then existential.
    pub fn inst_orig_arg_tys_chirho(self, args_chirho: &[TypeChirho]) -> Vec<ScaledChirho> {
        SubstChirho::zip_chirho(&self.univ_and_ex_ty_vars_chirho(), args_chirho)
            .subst_scaled_tys_chirho(self.orig_arg_tys_chirho())
    }

    pub fn work_id_chirho(self) -> IdChirho {
        *self.0.work_id_chirho
    }

    pub fn wrap_id_maybe_chirho(self) -> Option<IdChirho> {
        *self.0.wrap_id_chirho
    }

    /// `dataConWrapId`: what a program's use of the constructor calls.
    pub fn wrap_id_chirho(self) -> IdChirho {
        self.wrap_id_maybe_chirho()
            .unwrap_or_else(|| self.work_id_chirho())
    }

    /// `promoteDataCon`.
    pub fn promoted_chirho(self) -> TyConChirho {
        *self.0.promoted_chirho
    }

    /// `isVanillaDataCon`: no existential variables, no equalities, no context.
    pub fn is_vanilla_chirho(self) -> bool {
        self.ex_ty_vars_chirho().is_empty()
            && self.eq_spec_chirho().is_empty()
            && self.other_theta_chirho().is_empty()
    }

    pub fn is_new_data_con_chirho(self) -> bool {
        self.ty_con_chirho().is_new_ty_con_chirho()
    }

    /// `isTypeDataCon`.
    pub fn is_type_data_con_chirho(self) -> bool {
        self.ty_con_chirho().is_type_data_ty_con_chirho()
    }

    /// `isCovertGadtDataCon`: its equalities are only about invisible parameters, so its
    /// type does not look like a GADT constructor's.
    pub fn is_covert_gadt_data_con_chirho(self) -> bool {
        let visible_chirho = self.ty_con_chirho().ty_con_binders_chirho();
        !self.eq_spec_chirho().is_empty()
            && !self.eq_spec_chirho().iter().any(|spec_chirho| {
                !is_ty_var_ty_chirho(spec_chirho.type_chirho)
                    && self.univ_ty_vars_chirho().iter().zip(visible_chirho).any(
                        |(var_chirho, binder_chirho)| {
                            *var_chirho == spec_chirho.var_chirho
                                && binder_chirho.flag_chirho.is_visible_chirho()
                        },
                    )
            })
    }

    /// `dataConUserTyVarBindersNeedWrapper`: the program's order of variables is not the
    /// order the constructor holds them in, or one of them is given with `forall a ->`.
    pub fn user_ty_var_binders_need_wrapper_chirho(self) -> bool {
        self.user_ty_vars_chirho() != self.univ_and_ex_ty_vars_chirho()
            || self
                .user_ty_var_binders_chirho()
                .iter()
                .any(|binder_chirho| binder_chirho.flag_chirho.is_visible_chirho())
    }

    /// Whether `$WCon` stands between the program and the constructor. For a library's, GHC
    /// says.
    pub fn has_wrapper_chirho(self) -> bool {
        self.parts_chirho()
            .has_wrapper_chirho
            .unwrap_or_else(|| self.wrapper_required_chirho())
    }

    /// `wrapper_reqd` of `mkDataConRep`. A strict field alone needs none: the constructor
    /// itself evaluates it.
    pub fn wrapper_required_chirho(self) -> bool {
        let con_chirho = self.ty_con_chirho();
        !con_chirho.is_type_data_ty_con_chirho()
            && !con_chirho.is_unary_class_ty_con_chirho()
            && (self
                .impl_bangs_chirho()
                .contains(&HsImplBangChirho::HsUnpackChirho)
                || con_chirho.is_fam_inst_ty_con_chirho()
                || self.user_ty_var_binders_need_wrapper_chirho()
                || !self.stupid_theta_chirho().is_empty())
    }
}

/// `freshNames`: `x0`, `x1`, … without the ones among the variables.
fn fresh_names_chirho(
    avoid_chirho: &'static [ForAllTyBinderChirho],
) -> impl Iterator<Item = NameChirho> {
    (0..)
        .map(|index_chirho: usize| OccNameChirho::tv_chirho(&*format!("x{index_chirho}")))
        .filter(move |occ_chirho| {
            avoid_chirho.iter().all(|binder_chirho| {
                binder_chirho.var_chirho.name_chirho().occ_chirho() != *occ_chirho
            })
        })
        .map(|occ_chirho| NameChirho::system_chirho(occ_chirho, SpanChirho::DUMMY_CHIRHO))
}

impl PartialEq for DataConChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for DataConChirho {}

impl Hash for DataConChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for DataConChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
