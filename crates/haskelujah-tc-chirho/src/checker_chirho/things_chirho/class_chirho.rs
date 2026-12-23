// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Classes: `compiler/GHC/Core/Class.hs`, and `buildClass` and `buildAbstractClass` of
//! `compiler/GHC/Tc/TyCl/Build.hs`, which make a class with its type constructor and the
//! data constructor of its dictionaries.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{
    BooleanFormulaChirho, NameChirho, NameSpaceChirho, OccNameChirho, RoleChirho,
    SrcStrictnessChirho, SrcUnpackednessChirho,
};

use super::builtin_chirho::{TyConKeyChirho, is_c_tuple_name_chirho};
use super::data_con_chirho::{
    DataConChirho, DataConPartsChirho, DataConSignatureChirho, HsImplBangChirho, HsSrcBangChirho,
};
use super::id_chirho::{IdChirho, IdDetailsChirho};
use super::names_chirho::{
    mk_class_data_con_occ_chirho, mk_default_method_occ_chirho, mk_super_dict_sel_occ_chirho,
    new_implicit_binder_chirho,
};
use super::predicate_chirho::mk_class_pred_chirho;
use super::ty_con_chirho::{
    AlgTyConFlavChirho, AlgTyConRhsChirho, TupleSortChirho, TyConBinderChirho, TyConChirho,
    ty_con_invis_tv_binders_chirho,
};
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    PredTypeChirho, ScaledChirho, TyVarChirho, TypeChirho, binder_vars_chirho,
    mk_for_all_tys_chirho, mk_invis_fun_ty_chirho, mk_ty_con_app_chirho, mk_ty_var_tys_chirho,
    ty_var_spec_to_binders_chirho,
};

/// `FunDep TyVar`: the left variables decide the right ones.
pub type FunDepChirho = (Vec<TyVarChirho>, Vec<TyVarChirho>);

/// `DefMethSpec`: the type of a method's default.
pub enum DefMethSpecChirho {
    /// The method's own.
    VanillaDmChirho,
    /// The one its `default` signature gives.
    GenericDmChirho(LazyChirho<TypeChirho>),
}

/// `ClassOpItem`: a method.
pub struct ClassOpItemChirho {
    /// The function from the class's dictionary.
    pub sel_id_chirho: IdChirho,
    /// Its type without the class's own variables and constraint, as the dictionary's
    /// constructor takes it.
    pub op_ty_chirho: LazyChirho<TypeChirho>,
    /// `DefMethInfo`: its default's name and type, if it has one.
    pub default_chirho: Option<(NameChirho, DefMethSpecChirho)>,
}

/// `ClassATItem`: an associated family and the right-hand side of its default instance, in
/// terms of the family's own variables.
pub struct ClassAtItemChirho {
    pub ty_con_chirho: TyConChirho,
    pub default_chirho: Option<LazyChirho<TypeChirho>>,
}

/// `ClassMinimalDef`: what a `MINIMAL` pragma asks for.
pub type ClassMinimalDefChirho = BooleanFormulaChirho<NameChirho>;

/// `ClassBody`.
pub enum ClassBodyChirho {
    /// From an `hs-boot` file.
    AbstractClassChirho,
    ConcreteClassChirho {
        cls_sc_theta_chirho: LazyChirho<Vec<PredTypeChirho>>,
        /// One for each superclass; how many there are is known before what they are.
        cls_sc_sel_ids_chirho: Vec<IdChirho>,
        cls_ats_chirho: Vec<ClassAtItemChirho>,
        cls_ops_chirho: Vec<ClassOpItemChirho>,
        cls_min_def_chirho: ClassMinimalDefChirho,
        /// Its dictionary is its only method or superclass.
        is_unary_chirho: bool,
    },
}

struct ClassDataChirho {
    ty_con_chirho: TyConChirho,
    fun_deps_chirho: LazyChirho<Vec<FunDepChirho>>,
    body_chirho: LazyChirho<ClassBodyChirho>,
}

/// `Class`: equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct ClassChirho(&'static ClassDataChirho);

impl ClassChirho {
    /// `buildClass` and `buildAbstractClass`: a class with its type constructor. What
    /// makes the dependencies and the body gets the class, which they mention.
    pub fn build_chirho(
        name_chirho: NameChirho,
        binders_chirho: LazyChirho<(Vec<TyConBinderChirho>, Vec<RoleChirho>)>,
        fun_deps_chirho: impl FnOnce(Self) -> Vec<FunDepChirho> + 'static,
        body_chirho: impl FnOnce(Self) -> ClassBodyChirho + 'static,
    ) -> Self {
        let ty_con_chirho = TyConChirho::new_class_chirho(name_chirho, binders_chirho);
        let class_chirho = Self(Box::leak(Box::new(ClassDataChirho {
            ty_con_chirho,
            fun_deps_chirho: LazyChirho::hole_chirho(),
            body_chirho: LazyChirho::hole_chirho(),
        })));
        class_chirho
            .0
            .fun_deps_chirho
            .defer_chirho(move || fun_deps_chirho(class_chirho));
        class_chirho
            .0
            .body_chirho
            .defer_chirho(move || body_chirho(class_chirho));
        let (rhs_chirho, flavour_chirho) = ty_con_chirho.class_holes_chirho();
        rhs_chirho.defer_chirho(move || class_chirho.make_rhs_chirho());
        flavour_chirho.fill_chirho(AlgTyConFlavChirho::ClassTyConChirho(class_chirho));
        class_chirho
    }

    /// What the constructor of the class's dictionaries is called: a few that GHC has built in
    /// have names of their own.
    fn data_con_occ_chirho(self) -> OccNameChirho {
        let occ_chirho = self.name_chirho().occ_chirho();
        if is_c_tuple_name_chirho(self.name_chirho()) {
            return occ_chirho.in_space_chirho(NameSpaceChirho::DataNameChirho);
        }
        [
            (TyConKeyChirho::EqKeyChirho, "Eq#"),
            (TyConKeyChirho::HeqKeyChirho, "HEq#"),
            (TyConKeyChirho::CoercibleKeyChirho, "MkCoercible"),
        ]
        .into_iter()
        .find(|(key_chirho, _)| key_chirho.name_chirho() == self.name_chirho())
        .map_or_else(
            || mk_class_data_con_occ_chirho(occ_chirho),
            |(_, text_chirho)| OccNameChirho::data_chirho(text_chirho),
        )
    }

    /// The constructor of the class's dictionaries, as its type constructor's right side.
    fn make_rhs_chirho(self) -> AlgTyConRhsChirho {
        let ClassBodyChirho::ConcreteClassChirho {
            cls_ops_chirho,
            is_unary_chirho,
            ..
        } = self.class_body_chirho()
        else {
            return AlgTyConRhsChirho::AbstractTyConChirho;
        };
        let ty_con_chirho = self.class_ty_con_chirho();
        let univ_bndrs_chirho = ty_var_spec_to_binders_chirho(&ty_con_invis_tv_binders_chirho(
            ty_con_chirho.ty_con_binders_chirho(),
        ));
        let univ_tvs_chirho = binder_vars_chirho(&univ_bndrs_chirho);
        let no_bang_chirho = HsSrcBangChirho {
            unpackedness_chirho: SrcUnpackednessChirho::NoSrcUnpackChirho,
            strictness_chirho: SrcStrictnessChirho::NoSrcStrictChirho,
        };
        let count_chirho = self.class_sc_sel_ids_chirho().len() + cls_ops_chirho.len();
        let data_con_chirho = DataConChirho::build_chirho(DataConPartsChirho {
            name_chirho: new_implicit_binder_chirho(self.name_chirho(), self.data_con_occ_chirho()),
            tag_chirho: 1,
            is_infix_chirho: false,
            rep_ty_con_chirho: ty_con_chirho,
            univ_ty_vars_chirho: univ_tvs_chirho.clone(),
            ex_ty_vars_chirho: Vec::new(),
            user_ty_var_binders_chirho: univ_bndrs_chirho,
            src_bangs_chirho: vec![no_bang_chirho; count_chirho],
            fields_chirho: Vec::new(),
            signature_chirho: LazyChirho::new_chirho(move || DataConSignatureChirho {
                eq_spec_chirho: Vec::new(),
                theta_chirho: self.class_sc_theta_chirho().to_vec(),
                impl_bangs_chirho: vec![HsImplBangChirho::HsLazyChirho; count_chirho],
            }),
            orig_arg_tys_chirho: LazyChirho::new_chirho(move || {
                self.class_op_items_chirho()
                    .iter()
                    .map(|item_chirho| ScaledChirho::unrestricted_chirho(*item_chirho.op_ty_chirho))
                    .collect()
            }),
            orig_res_ty_chirho: LazyChirho::new_chirho(move || {
                mk_ty_con_app_chirho(ty_con_chirho, &mk_ty_var_tys_chirho(&univ_tvs_chirho))
            }),
            has_wrapper_chirho: Some(false),
        });
        if *is_unary_chirho {
            AlgTyConRhsChirho::UnaryClassTyConChirho { data_con_chirho }
        } else if is_c_tuple_name_chirho(self.name_chirho()) {
            AlgTyConRhsChirho::TupleTyConChirho {
                data_con_chirho,
                tup_sort_chirho: TupleSortChirho::ConstraintTupleChirho,
            }
        } else {
            AlgTyConRhsChirho::data_chirho(vec![data_con_chirho])
        }
    }

    /// The selectors of `count_chirho` superclasses, for [`Self::build_chirho`]'s body.
    pub fn mk_super_dict_sel_ids_chirho(self, count_chirho: usize) -> Vec<IdChirho> {
        (0..count_chirho)
            .map(|index_chirho| {
                let name_chirho = new_implicit_binder_chirho(
                    self.name_chirho(),
                    mk_super_dict_sel_occ_chirho(index_chirho + 1, self.name_chirho().occ_chirho()),
                );
                self.mk_dict_sel_id_chirho(name_chirho, move || {
                    self.class_sc_theta_chirho()[index_chirho]
                })
            })
            .collect()
    }

    /// A method, for [`Self::build_chirho`]'s body.
    pub fn mk_op_item_chirho(
        self,
        name_chirho: NameChirho,
        op_ty_chirho: LazyChirho<TypeChirho>,
        default_chirho: Option<DefMethSpecChirho>,
    ) -> ClassOpItemChirho {
        ClassOpItemChirho {
            sel_id_chirho: self.mk_dict_sel_id_chirho(name_chirho, move || {
                self.class_op_items_chirho()
                    .iter()
                    .find(|item_chirho| item_chirho.sel_id_chirho.name_chirho() == name_chirho)
                    .map(|item_chirho| *item_chirho.op_ty_chirho)
                    .expect("a class has the methods it is made of")
            }),
            op_ty_chirho,
            default_chirho: default_chirho.map(|spec_chirho| {
                let dm_chirho = new_implicit_binder_chirho(
                    name_chirho,
                    mk_default_method_occ_chirho(name_chirho.occ_chirho()),
                );
                (dm_chirho, spec_chirho)
            }),
        }
    }

    /// `mkDictSelId`.
    fn mk_dict_sel_id_chirho(
        self,
        name_chirho: NameChirho,
        res_ty_chirho: impl FnOnce() -> TypeChirho + 'static,
    ) -> IdChirho {
        IdChirho::new_global_chirho(
            name_chirho,
            LazyChirho::ready_chirho(IdDetailsChirho::ClassOpIdChirho(self)),
            LazyChirho::new_chirho(move || {
                let binders_chirho =
                    ty_var_spec_to_binders_chirho(&ty_con_invis_tv_binders_chirho(
                        self.class_ty_con_chirho().ty_con_binders_chirho(),
                    ));
                let own_chirho = mk_class_pred_chirho(
                    self,
                    &mk_ty_var_tys_chirho(&binder_vars_chirho(&binders_chirho)),
                );
                mk_for_all_tys_chirho(
                    &binders_chirho,
                    mk_invis_fun_ty_chirho(own_chirho, res_ty_chirho()),
                )
            }),
        )
    }

    pub fn class_ty_con_chirho(self) -> TyConChirho {
        self.0.ty_con_chirho
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.ty_con_chirho.name_chirho()
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.ty_con_chirho.unique_chirho()
    }

    pub fn class_ty_vars_chirho(self) -> &'static [TyVarChirho] {
        self.0.ty_con_chirho.ty_con_ty_vars_chirho()
    }

    pub fn class_arity_chirho(self) -> usize {
        self.class_ty_vars_chirho().len()
    }

    pub fn class_fun_deps_chirho(self) -> &'static [FunDepChirho] {
        &self.0.fun_deps_chirho
    }

    pub fn class_body_chirho(self) -> &'static ClassBodyChirho {
        &self.0.body_chirho
    }

    pub fn is_abstract_class_chirho(self) -> bool {
        matches!(
            self.class_body_chirho(),
            ClassBodyChirho::AbstractClassChirho
        )
    }

    /// `classMinimalDef`; an abstract class asks for nothing.
    pub fn class_minimal_def_chirho(self) -> ClassMinimalDefChirho {
        match self.class_body_chirho() {
            ClassBodyChirho::ConcreteClassChirho {
                cls_min_def_chirho, ..
            } => cls_min_def_chirho.clone(),
            ClassBodyChirho::AbstractClassChirho => BooleanFormulaChirho::AndChirho(Vec::new()),
        }
    }

    pub fn class_sc_theta_chirho(self) -> &'static [PredTypeChirho] {
        match self.class_body_chirho() {
            ClassBodyChirho::ConcreteClassChirho {
                cls_sc_theta_chirho,
                ..
            } => cls_sc_theta_chirho,
            ClassBodyChirho::AbstractClassChirho => &[],
        }
    }

    pub fn class_has_scs_chirho(self) -> bool {
        !self.class_sc_sel_ids_chirho().is_empty()
    }

    pub fn class_sc_sel_ids_chirho(self) -> &'static [IdChirho] {
        match self.class_body_chirho() {
            ClassBodyChirho::ConcreteClassChirho {
                cls_sc_sel_ids_chirho,
                ..
            } => cls_sc_sel_ids_chirho,
            ClassBodyChirho::AbstractClassChirho => &[],
        }
    }

    pub fn class_op_items_chirho(self) -> &'static [ClassOpItemChirho] {
        match self.class_body_chirho() {
            ClassBodyChirho::ConcreteClassChirho { cls_ops_chirho, .. } => cls_ops_chirho,
            ClassBodyChirho::AbstractClassChirho => &[],
        }
    }

    /// `classMethods`: the methods' selectors.
    pub fn class_methods_chirho(self) -> impl Iterator<Item = IdChirho> {
        self.class_op_items_chirho()
            .iter()
            .map(|item_chirho| item_chirho.sel_id_chirho)
    }

    /// `classAllSelIds`: the superclasses' selectors, then the methods'.
    pub fn class_all_sel_ids_chirho(self) -> impl Iterator<Item = IdChirho> {
        self.class_sc_sel_ids_chirho()
            .iter()
            .copied()
            .chain(self.class_methods_chirho())
    }

    pub fn class_at_items_chirho(self) -> &'static [ClassAtItemChirho] {
        match self.class_body_chirho() {
            ClassBodyChirho::ConcreteClassChirho { cls_ats_chirho, .. } => cls_ats_chirho,
            ClassBodyChirho::AbstractClassChirho => &[],
        }
    }

    /// `classATs`.
    pub fn class_ats_chirho(self) -> Vec<TyConChirho> {
        self.class_at_items_chirho()
            .iter()
            .map(|item_chirho| item_chirho.ty_con_chirho)
            .collect()
    }

    /// `classDataCon`.
    ///
    /// # Panics
    ///
    /// For an abstract class.
    pub fn class_data_con_chirho(self) -> DataConChirho {
        self.class_ty_con_chirho().ty_con_single_data_con_chirho()
    }
}

impl PartialEq for ClassChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for ClassChirho {}

impl Hash for ClassChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for ClassChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
