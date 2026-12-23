// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Type constructors: the types and the `mk…TyCon` functions of
//! `compiler/GHC/Core/TyCon.hs`. What can be asked of one is in
//! [`ty_con_facts_chirho`](super::ty_con_facts_chirho).
//!
//! A type constructor is known by its name and its kind of declaration from the start.
//! Its parameters, its kind and what it stands for are lazy: `Type`'s kind is `Type`, and a
//! data type's constructors mention it.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::OnceCell;
use std::fmt;
use std::hash::{Hash, Hasher};

use haskelujah_syntax_chirho::hs_chirho::{
    BoxityChirho, CTypeChirho, NameChirho, RoleChirho, SpecificityChirho,
};

use super::axiom_chirho::CoAxiomChirho;
use super::builtin_chirho::{TyConKeyChirho, constraint_kind_chirho, ty_con_key_chirho};
use super::class_chirho::ClassChirho;
use super::data_con_chirho::DataConChirho;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    ForAllTyFlagChirho, FunTyFlagChirho, InvisTvBinderChirho, KindChirho, PredTypeChirho,
    TyVarChirho, TyVarSetChirho, TypeChirho, VarBndrChirho, binder_vars_chirho,
    mk_for_all_ty_chirho, mk_fun_ty_chirho,
};

/// `TyConBndrVis`: how a type constructor takes a parameter.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TyConBndrVisChirho {
    /// The kind mentions the parameter: `forall k.` or `forall k ->`.
    NamedTcbChirho(ForAllTyFlagChirho),
    /// `k ->`.
    AnonTcbChirho,
}

pub type TyConBinderChirho = VarBndrChirho<TyConBndrVisChirho>;

impl TyConBndrVisChirho {
    /// `tyConBndrVisForAllTyFlag`.
    pub fn flag_chirho(self) -> ForAllTyFlagChirho {
        match self {
            Self::NamedTcbChirho(flag_chirho) => flag_chirho,
            Self::AnonTcbChirho => ForAllTyFlagChirho::RequiredChirho,
        }
    }

    /// `isVisibleTcbVis`.
    pub fn is_visible_chirho(self) -> bool {
        self.flag_chirho().is_visible_chirho()
    }

    /// `isNamedTyConBinder`.
    pub fn is_named_chirho(self) -> bool {
        matches!(self, Self::NamedTcbChirho(_))
    }

    /// `isInvisInferTcbVis`.
    pub fn is_inferred_chirho(self) -> bool {
        self == Self::NamedTcbChirho(ForAllTyFlagChirho::INFERRED_CHIRHO)
    }

    /// `isInvisSpecTcbVis`.
    pub fn is_specified_chirho(self) -> bool {
        self == Self::NamedTcbChirho(ForAllTyFlagChirho::SPECIFIED_CHIRHO)
    }
}

/// `mkAnonTyConBinders`.
pub fn mk_anon_ty_con_binders_chirho(vars_chirho: &[TyVarChirho]) -> Vec<TyConBinderChirho> {
    vars_chirho
        .iter()
        .map(|var_chirho| VarBndrChirho::new_chirho(*var_chirho, TyConBndrVisChirho::AnonTcbChirho))
        .collect()
}

/// `mkNamedTyConBinders`.
pub fn mk_named_ty_con_binders_chirho(
    flag_chirho: ForAllTyFlagChirho,
    vars_chirho: &[TyVarChirho],
) -> Vec<TyConBinderChirho> {
    vars_chirho
        .iter()
        .map(|var_chirho| {
            VarBndrChirho::new_chirho(*var_chirho, TyConBndrVisChirho::NamedTcbChirho(flag_chirho))
        })
        .collect()
}

/// `mkRequiredTyConBinder`: named only if something after it mentions the variable.
pub fn mk_required_ty_con_binder_chirho(
    mentioned_chirho: &TyVarSetChirho,
    var_chirho: TyVarChirho,
) -> TyConBinderChirho {
    let visibility_chirho = if mentioned_chirho.contains_chirho(var_chirho) {
        TyConBndrVisChirho::NamedTcbChirho(ForAllTyFlagChirho::RequiredChirho)
    } else {
        TyConBndrVisChirho::AnonTcbChirho
    };
    VarBndrChirho::new_chirho(var_chirho, visibility_chirho)
}

/// `tyConInvisTVBinders`: the parameters as the variables of a constructor's type.
pub fn ty_con_invis_tv_binders_chirho(
    binders_chirho: &[TyConBinderChirho],
) -> Vec<InvisTvBinderChirho> {
    binders_chirho
        .iter()
        .map(|binder_chirho| {
            let specificity_chirho = match binder_chirho.flag_chirho.flag_chirho() {
                ForAllTyFlagChirho::InvisibleChirho(specificity_chirho) => specificity_chirho,
                ForAllTyFlagChirho::RequiredChirho => SpecificityChirho::SpecifiedChirho,
            };
            VarBndrChirho::new_chirho(binder_chirho.var_chirho, specificity_chirho)
        })
        .collect()
}

/// `mkTyConKind`.
pub fn mk_ty_con_kind_chirho(
    binders_chirho: &[TyConBinderChirho],
    res_kind_chirho: KindChirho,
) -> KindChirho {
    binders_chirho.iter().rfold(
        res_kind_chirho,
        |kind_chirho, binder_chirho| match binder_chirho.flag_chirho {
            TyConBndrVisChirho::NamedTcbChirho(flag_chirho) => mk_for_all_ty_chirho(
                VarBndrChirho::new_chirho(binder_chirho.var_chirho, flag_chirho),
                kind_chirho,
            ),
            TyConBndrVisChirho::AnonTcbChirho => mk_fun_ty_chirho(
                FunTyFlagChirho::FtfTTChirho,
                super::builtin_chirho::many_ty_chirho(),
                binder_chirho.kind_chirho(),
                kind_chirho,
            ),
        },
    )
}

/// `constRoles`.
pub fn const_roles_chirho(
    binders_chirho: &[TyConBinderChirho],
    role_chirho: RoleChirho,
) -> Vec<RoleChirho> {
    vec![role_chirho; binders_chirho.len()]
}

/// `TupleSort`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TupleSortChirho {
    BoxedTupleChirho,
    UnboxedTupleChirho,
    ConstraintTupleChirho,
}

impl TupleSortChirho {
    /// `tupleSortBoxity`.
    pub fn boxity_chirho(self) -> BoxityChirho {
        match self {
            Self::BoxedTupleChirho | Self::ConstraintTupleChirho => BoxityChirho::BoxedChirho,
            Self::UnboxedTupleChirho => BoxityChirho::UnboxedChirho,
        }
    }

    /// `boxityTupleSort`: the sort of a tuple that is no constraint.
    pub fn of_boxity_chirho(boxity_chirho: BoxityChirho) -> Self {
        match boxity_chirho {
            BoxityChirho::BoxedChirho => Self::BoxedTupleChirho,
            BoxityChirho::UnboxedChirho => Self::UnboxedTupleChirho,
        }
    }
}

/// `Injectivity`: from equal results of a type family, which of its arguments are equal.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InjectivityChirho {
    NotInjectiveChirho,
    /// One flag for each parameter, kind parameters included.
    InjectiveChirho(Vec<bool>),
}

/// `TypeOrData`: which sort of open family.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TypeOrDataChirho {
    IAmDataChirho,
    IAmTypeChirho,
}

/// `TyConFlavour`: what a type constructor is called in a message. `P` is what stands for
/// the class of an associated family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TyConFlavourChirho<P = TyConChirho> {
    ClassFlavourChirho,
    TupleFlavourChirho(BoxityChirho),
    SumFlavourChirho,
    DataTypeFlavourChirho,
    NewtypeFlavourChirho,
    AbstractTypeFlavourChirho,
    OpenFamilyFlavourChirho(TypeOrDataChirho, Option<P>),
    ClosedTypeFamilyFlavourChirho,
    TypeSynonymFlavourChirho,
    BuiltInTypeFlavourChirho,
    PromotedDataConFlavourChirho,
}

impl<P> TyConFlavourChirho<P> {
    /// `tcFlavourMustBeSaturated`.
    pub fn must_be_saturated_chirho(&self) -> bool {
        matches!(
            self,
            Self::OpenFamilyFlavourChirho(TypeOrDataChirho::IAmTypeChirho, _)
                | Self::TypeSynonymFlavourChirho
                | Self::ClosedTypeFamilyFlavourChirho
        )
    }

    /// `tcFlavourIsOpen`.
    pub fn is_open_chirho(&self) -> bool {
        matches!(self, Self::OpenFamilyFlavourChirho(..))
    }
}

/// `AlgTyConRhs`: the constructors of an algebraic type.
pub enum AlgTyConRhsChirho {
    /// From an `hs-boot` file: nothing is known of them.
    AbstractTyConChirho,
    DataTyConChirho {
        data_cons_chirho: Vec<DataConChirho>,
        /// Declared with `type data`: its constructors are types only.
        is_type_data_chirho: bool,
    },
    TupleTyConChirho {
        data_con_chirho: DataConChirho,
        tup_sort_chirho: TupleSortChirho,
    },
    /// An unboxed sum.
    SumTyConChirho {
        data_cons_chirho: Vec<DataConChirho>,
    },
    NewTyConChirho {
        data_con_chirho: DataConChirho,
        rep_chirho: LazyChirho<NewTyConRepChirho>,
        /// `N:T`, between the newtype and what it is made of.
        nt_co_chirho: CoAxiomChirho,
    },
    /// A class whose dictionary is its only method or superclass.
    UnaryClassTyConChirho { data_con_chirho: DataConChirho },
}

/// What a newtype is made of: `nt_rhs` and `nt_etad_rhs`.
#[derive(Clone, Debug)]
pub struct NewTyConRepChirho {
    /// In terms of the type constructor's own variables.
    pub nt_rhs_chirho: TypeChirho,
    /// The same with as many of the last variables dropped as can be:
    /// `newtype T a = MkT [a]` is `T ~ []`.
    pub nt_etad_vars_chirho: Vec<TyVarChirho>,
    pub nt_etad_roles_chirho: Vec<RoleChirho>,
    pub nt_etad_rhs_chirho: TypeChirho,
}

impl AlgTyConRhsChirho {
    /// `mkDataTyConRhs`.
    pub fn data_chirho(data_cons_chirho: Vec<DataConChirho>) -> Self {
        Self::DataTyConChirho {
            data_cons_chirho,
            is_type_data_chirho: false,
        }
    }

    /// `visibleDataCons`.
    pub fn visible_data_cons_chirho(&self) -> &[DataConChirho] {
        match self {
            Self::AbstractTyConChirho => &[],
            Self::DataTyConChirho {
                data_cons_chirho, ..
            }
            | Self::SumTyConChirho { data_cons_chirho } => data_cons_chirho,
            Self::TupleTyConChirho {
                data_con_chirho, ..
            }
            | Self::NewTyConChirho {
                data_con_chirho, ..
            }
            | Self::UnaryClassTyConChirho { data_con_chirho } => {
                std::slice::from_ref(data_con_chirho)
            }
        }
    }
}

/// `AlgTyConFlav`: which declaration an algebraic type comes from.
pub enum AlgTyConFlavChirho {
    VanillaAlgTyConChirho,
    UnboxedSumTyConChirho,
    ClassTyConChirho(ClassChirho),
    /// `data instance`: `family_chirho args_chirho` is this type, by the axiom.
    DataFamInstTyConChirho {
        axiom_chirho: CoAxiomChirho,
        family_chirho: TyConChirho,
        args_chirho: Vec<TypeChirho>,
    },
}

/// `FamTyConFlav`.
pub enum FamTyConFlavChirho {
    DataFamilyTyConChirho,
    OpenSynFamilyTyConChirho,
    /// Nothing for a family declared without equations.
    ClosedSynFamilyTyConChirho(LazyChirho<Option<CoAxiomChirho>>),
    /// From an `hs-boot` file.
    AbstractClosedSynFamilyTyConChirho,
    /// The type constructor's name says which it is.
    BuiltInSynFamTyConChirho,
}

/// What GHC keeps beside a type synonym to answer questions about it without expanding it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SynonymFactsChirho {
    /// `synIsTau`: no `forall` in it.
    pub is_tau_chirho: bool,
    /// `synIsFamFree`: no type family in it.
    pub is_fam_free_chirho: bool,
    /// `synIsForgetful`: it drops an argument.
    pub is_forgetful_chirho: bool,
    /// `synIsConcrete`: concrete at concrete arguments.
    pub is_concrete_chirho: bool,
}

/// `TyConDetails`.
pub enum TyConDetailsChirho {
    AlgTyConChirho {
        c_type_chirho: Option<CTypeChirho>,
        gadt_syntax_chirho: bool,
        /// The context before the type, which `DatatypeContexts` allows.
        stupid_theta_chirho: LazyChirho<Vec<PredTypeChirho>>,
        rhs_chirho: LazyChirho<AlgTyConRhsChirho>,
        flavour_chirho: LazyChirho<AlgTyConFlavChirho>,
    },
    SynonymTyConChirho {
        rhs_chirho: LazyChirho<TypeChirho>,
        facts_chirho: LazyChirho<SynonymFactsChirho>,
    },
    FamilyTyConChirho {
        /// The name an injectivity annotation gives the result.
        res_var_chirho: Option<NameChirho>,
        flavour_chirho: FamTyConFlavChirho,
        /// The class the family is associated with.
        parent_chirho: Option<TyConChirho>,
        injectivity_chirho: InjectivityChirho,
    },
    PrimTyConChirho,
    PromotedDataConChirho(DataConChirho),
    /// One whose declaration is being checked.
    TcTyConChirho {
        /// The names its body is checked under, with their variables.
        scoped_tvs_chirho: Vec<(NameChirho, TyVarChirho)>,
        /// Its kind is generalised already.
        is_poly_chirho: bool,
        flavour_chirho: TyConFlavourChirho,
    },
}

/// A type constructor's parameters and result.
pub struct TyConSignatureChirho {
    pub binders_chirho: Vec<TyConBinderChirho>,
    pub ty_vars_chirho: Vec<TyVarChirho>,
    pub res_kind_chirho: KindChirho,
    pub roles_chirho: Vec<RoleChirho>,
    pub(super) kind_chirho: OnceCell<KindChirho>,
}

impl TyConSignatureChirho {
    pub fn new_chirho(
        binders_chirho: Vec<TyConBinderChirho>,
        res_kind_chirho: KindChirho,
        roles_chirho: Vec<RoleChirho>,
    ) -> Self {
        Self {
            ty_vars_chirho: binder_vars_chirho(&binders_chirho),
            binders_chirho,
            res_kind_chirho,
            roles_chirho,
            kind_chirho: OnceCell::new(),
        }
    }
}

pub struct TyConDataChirho {
    name_chirho: NameChirho,
    key_chirho: Option<TyConKeyChirho>,
    nullary_ty_chirho: OnceCell<TypeChirho>,
    signature_chirho: LazyChirho<TyConSignatureChirho>,
    details_chirho: TyConDetailsChirho,
}

/// `TyCon`: one of them, equal by the unique of its name.
#[derive(Clone, Copy)]
pub struct TyConChirho(&'static TyConDataChirho);

impl TyConChirho {
    /// `mkTyCon`.
    pub fn new_chirho(
        name_chirho: NameChirho,
        signature_chirho: LazyChirho<TyConSignatureChirho>,
        details_chirho: TyConDetailsChirho,
    ) -> Self {
        Self(Box::leak(Box::new(TyConDataChirho {
            name_chirho,
            key_chirho: ty_con_key_chirho(name_chirho),
            nullary_ty_chirho: OnceCell::new(),
            signature_chirho,
            details_chirho,
        })))
    }

    /// `mkTcTyCon`.
    pub fn new_tc_chirho(
        name_chirho: NameChirho,
        binders_chirho: Vec<TyConBinderChirho>,
        res_kind_chirho: KindChirho,
        scoped_tvs_chirho: Vec<(NameChirho, TyVarChirho)>,
        is_poly_chirho: bool,
        flavour_chirho: TyConFlavourChirho,
    ) -> Self {
        let roles_chirho = const_roles_chirho(&binders_chirho, RoleChirho::NominalChirho);
        Self::new_chirho(
            name_chirho,
            LazyChirho::ready_chirho(TyConSignatureChirho::new_chirho(
                binders_chirho,
                res_kind_chirho,
                roles_chirho,
            )),
            TyConDetailsChirho::TcTyConChirho {
                scoped_tvs_chirho,
                is_poly_chirho,
                flavour_chirho,
            },
        )
    }

    /// `mkClassTyCon`. The class and its dictionary constructor both mention the type
    /// constructor, so whoever makes it fills `class_holes_chirho` afterwards.
    pub fn new_class_chirho(
        name_chirho: NameChirho,
        binders_chirho: LazyChirho<(Vec<TyConBinderChirho>, Vec<RoleChirho>)>,
    ) -> Self {
        Self::new_chirho(
            name_chirho,
            LazyChirho::new_chirho(move || {
                let (binders_chirho, roles_chirho) = &*binders_chirho;
                TyConSignatureChirho::new_chirho(
                    binders_chirho.clone(),
                    constraint_kind_chirho(),
                    roles_chirho.clone(),
                )
            }),
            TyConDetailsChirho::AlgTyConChirho {
                c_type_chirho: None,
                gadt_syntax_chirho: false,
                stupid_theta_chirho: LazyChirho::ready_chirho(Vec::new()),
                rhs_chirho: LazyChirho::hole_chirho(),
                flavour_chirho: LazyChirho::hole_chirho(),
            },
        )
    }

    /// The constructors and the flavour of a class's type constructor, for the one who makes it.
    ///
    /// # Panics
    ///
    /// For any other type constructor.
    pub(super) fn class_holes_chirho(
        self,
    ) -> (
        &'static LazyChirho<AlgTyConRhsChirho>,
        &'static LazyChirho<AlgTyConFlavChirho>,
    ) {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho {
                rhs_chirho,
                flavour_chirho,
                ..
            } => (rhs_chirho, flavour_chirho),
            _ => panic!("{self:?} is not an algebraic type"),
        }
    }

    /// `setTcTyConKind`.
    ///
    /// # Panics
    ///
    /// Unless the declaration is being checked and its kind is not generalised.
    pub fn set_tc_ty_con_kind_chirho(self, kind_chirho: KindChirho) -> Self {
        let TyConDetailsChirho::TcTyConChirho {
            scoped_tvs_chirho,
            is_poly_chirho: false,
            flavour_chirho,
        } = self.details_chirho()
        else {
            panic!("the kind of {self:?} is settled");
        };
        let changed_chirho = Self::new_tc_chirho(
            self.name_chirho(),
            self.ty_con_binders_chirho().to_vec(),
            self.ty_con_res_kind_chirho(),
            scoped_tvs_chirho.clone(),
            false,
            *flavour_chirho,
        );
        // Nobody has asked the new one for its kind.
        let _ = changed_chirho
            .signature_chirho()
            .kind_chirho
            .set(kind_chirho);
        changed_chirho
    }

    pub fn name_chirho(self) -> NameChirho {
        self.0.name_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.name_chirho.unique_chirho()
    }

    /// Whether it is the very same one, not only one of the same name. The two differ while
    /// a declaration is being checked.
    pub fn same_chirho(self, other_chirho: Self) -> bool {
        std::ptr::eq(self.0, other_chirho.0)
    }

    /// Which one it is, if the compiler has to know it.
    pub fn key_chirho(self) -> Option<TyConKeyChirho> {
        self.0.key_chirho
    }

    /// `hasKey`.
    pub fn has_key_chirho(self, key_chirho: TyConKeyChirho) -> bool {
        self.0.key_chirho == Some(key_chirho)
    }

    /// `tyConNullaryTy`, made by the caller the first time.
    pub(in crate::checker_chirho) fn nullary_ty_chirho(
        self,
        make_chirho: impl FnOnce() -> TypeChirho,
    ) -> TypeChirho {
        *self.0.nullary_ty_chirho.get_or_init(make_chirho)
    }

    pub fn signature_chirho(self) -> &'static TyConSignatureChirho {
        &self.0.signature_chirho
    }

    pub fn details_chirho(self) -> &'static TyConDetailsChirho {
        &self.0.details_chirho
    }
}

impl PartialEq for TyConChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.unique_chirho() == other_chirho.unique_chirho()
    }
}

impl Eq for TyConChirho {}

impl Hash for TyConChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.unique_chirho().hash(state_chirho);
    }
}

impl fmt::Debug for TyConChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.name_chirho().text_chirho())
    }
}
