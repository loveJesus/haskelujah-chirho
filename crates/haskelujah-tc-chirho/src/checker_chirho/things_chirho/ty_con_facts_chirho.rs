// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What can be asked of a type constructor: the predicates and selectors of
//! `compiler/GHC/Core/TyCon.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_syntax_chirho::hs_chirho::{BoxityChirho, CTypeChirho, NameChirho, RoleChirho};

use super::axiom_chirho::CoAxiomChirho;
use super::builtin_chirho::TyConKeyChirho;
use super::class_chirho::ClassChirho;
use super::data_con_chirho::DataConChirho;
use super::ty_con_chirho::*;
use crate::checker_chirho::lazy_chirho::LazyChirho;
use crate::checker_chirho::types_chirho::{
    KindChirho, PredTypeChirho, TyVarChirho, TypeChirho, is_fixed_runtime_rep_kind_chirho,
    is_lifted_type_kind_chirho, no_free_vars_of_type_chirho,
};

impl TyConChirho {
    pub fn ty_con_binders_chirho(self) -> &'static [TyConBinderChirho] {
        &self.signature_chirho().binders_chirho
    }

    pub fn ty_con_ty_vars_chirho(self) -> &'static [TyVarChirho] {
        &self.signature_chirho().ty_vars_chirho
    }

    /// `tyConVisibleTyVars`.
    pub fn ty_con_visible_ty_vars_chirho(self) -> Vec<TyVarChirho> {
        self.ty_con_binders_chirho()
            .iter()
            .filter(|binder_chirho| binder_chirho.flag_chirho.is_visible_chirho())
            .map(|binder_chirho| binder_chirho.var_chirho)
            .collect()
    }

    pub fn ty_con_res_kind_chirho(self) -> KindChirho {
        self.signature_chirho().res_kind_chirho
    }

    /// `tyConHasClosedResKind`: its result's kind does not depend on its arguments.
    pub fn ty_con_has_closed_res_kind_chirho(self) -> bool {
        no_free_vars_of_type_chirho(self.ty_con_res_kind_chirho())
    }

    pub fn ty_con_kind_chirho(self) -> KindChirho {
        let signature_chirho = self.signature_chirho();
        *signature_chirho.kind_chirho.get_or_init(|| {
            mk_ty_con_kind_chirho(
                &signature_chirho.binders_chirho,
                signature_chirho.res_kind_chirho,
            )
        })
    }

    pub fn ty_con_arity_chirho(self) -> usize {
        self.signature_chirho().binders_chirho.len()
    }

    pub fn ty_con_roles_chirho(self) -> &'static [RoleChirho] {
        &self.signature_chirho().roles_chirho
    }

    /// `tyConRolesX`: those of its parameters, then nominal for what comes after them.
    pub fn ty_con_roles_x_chirho(
        self,
        role_chirho: RoleChirho,
    ) -> Box<dyn Iterator<Item = RoleChirho>> {
        match role_chirho {
            RoleChirho::RepresentationalChirho => Box::new(
                self.ty_con_roles_chirho()
                    .iter()
                    .copied()
                    .chain(std::iter::repeat(RoleChirho::NominalChirho)),
            ),
            _ => Box::new(std::iter::repeat(role_chirho)),
        }
    }

    // The sorts of type constructor.

    pub fn is_abstract_ty_con_chirho(self) -> bool {
        matches!(
            self.alg_ty_con_rhs_maybe_chirho(),
            Some(AlgTyConRhsChirho::AbstractTyConChirho)
        )
    }

    pub fn is_prim_ty_con_chirho(self) -> bool {
        matches!(self.details_chirho(), TyConDetailsChirho::PrimTyConChirho)
    }

    pub fn is_alg_ty_con_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            TyConDetailsChirho::AlgTyConChirho { .. }
        )
    }

    pub fn is_vanilla_alg_ty_con_chirho(self) -> bool {
        matches!(
            self.alg_ty_con_flavour_chirho(),
            Some(AlgTyConFlavChirho::VanillaAlgTyConChirho)
        )
    }

    /// `isBoxedDataTyCon`: a value of it is a pointer to one of its constructors.
    pub fn is_boxed_data_ty_con_chirho(self) -> bool {
        match self.alg_ty_con_rhs_maybe_chirho() {
            Some(AlgTyConRhsChirho::TupleTyConChirho {
                tup_sort_chirho, ..
            }) => tup_sort_chirho.boxity_chirho() == BoxityChirho::BoxedChirho,
            Some(AlgTyConRhsChirho::DataTyConChirho {
                is_type_data_chirho,
                ..
            }) => !is_type_data_chirho,
            _ => false,
        }
    }

    pub fn is_type_data_ty_con_chirho(self) -> bool {
        matches!(
            self.alg_ty_con_rhs_maybe_chirho(),
            Some(AlgTyConRhsChirho::DataTyConChirho {
                is_type_data_chirho: true,
                ..
            })
        )
    }

    /// `isInjectiveTyCon`: from `T a ~ T b` at the role follows `a ~ b`.
    pub fn is_injective_ty_con_chirho(self, role_chirho: RoleChirho) -> bool {
        if role_chirho == RoleChirho::PhantomChirho {
            return true;
        }
        let nominal_chirho = role_chirho == RoleChirho::NominalChirho;
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { rhs_chirho, .. } => {
                nominal_chirho
                    || !matches!(
                        **rhs_chirho,
                        AlgTyConRhsChirho::AbstractTyConChirho
                            | AlgTyConRhsChirho::NewTyConChirho { .. }
                    )
            }
            TyConDetailsChirho::FamilyTyConChirho {
                flavour_chirho: FamTyConFlavChirho::DataFamilyTyConChirho,
                ..
            } => nominal_chirho,
            TyConDetailsChirho::FamilyTyConChirho {
                injectivity_chirho: InjectivityChirho::InjectiveChirho(flags_chirho),
                ..
            } => nominal_chirho && flags_chirho.iter().all(|flag_chirho| *flag_chirho),
            TyConDetailsChirho::FamilyTyConChirho { .. }
            | TyConDetailsChirho::SynonymTyConChirho { .. } => false,
            TyConDetailsChirho::PrimTyConChirho
            | TyConDetailsChirho::PromotedDataConChirho(_)
            | TyConDetailsChirho::TcTyConChirho { .. } => true,
        }
    }

    /// `isGenerativeTyCon`: from `T a ~ S b` at the role follows `T = S`.
    pub fn is_generative_ty_con_chirho(self, role_chirho: RoleChirho) -> bool {
        match self.details_chirho() {
            TyConDetailsChirho::FamilyTyConChirho { flavour_chirho, .. } => {
                role_chirho == RoleChirho::NominalChirho
                    && matches!(flavour_chirho, FamTyConFlavChirho::DataFamilyTyConChirho)
            }
            _ => self.is_injective_ty_con_chirho(role_chirho),
        }
    }

    pub fn is_new_ty_con_chirho(self) -> bool {
        self.new_ty_con_chirho().is_some()
    }

    // Type synonyms.

    pub fn is_type_synonym_ty_con_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            TyConDetailsChirho::SynonymTyConChirho { .. }
        )
    }

    fn synonym_facts_chirho(self) -> Option<SynonymFactsChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::SynonymTyConChirho { facts_chirho, .. } => Some(**facts_chirho),
            _ => None,
        }
    }

    pub fn is_tau_ty_con_chirho(self) -> bool {
        self.synonym_facts_chirho()
            .is_none_or(|facts_chirho| facts_chirho.is_tau_chirho)
    }

    /// `isFamFreeTyCon`: no type family is behind it.
    pub fn is_fam_free_ty_con_chirho(self) -> bool {
        match self.synonym_facts_chirho() {
            Some(facts_chirho) => facts_chirho.is_fam_free_chirho,
            None => !self.is_type_family_ty_con_chirho(),
        }
    }

    pub fn is_forgetful_syn_ty_con_chirho(self) -> bool {
        self.synonym_facts_chirho()
            .is_some_and(|facts_chirho| facts_chirho.is_forgetful_chirho)
    }

    /// `isConcreteTyCon`.
    ///
    /// # Panics
    ///
    /// For one whose declaration is being checked.
    pub fn is_concrete_ty_con_chirho(self) -> bool {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { .. }
            | TyConDetailsChirho::PrimTyConChirho
            | TyConDetailsChirho::PromotedDataConChirho(_) => true,
            TyConDetailsChirho::FamilyTyConChirho { .. } => false,
            TyConDetailsChirho::SynonymTyConChirho { facts_chirho, .. } => {
                facts_chirho.is_concrete_chirho
            }
            TyConDetailsChirho::TcTyConChirho { .. } => {
                panic!("whether {self:?} is concrete is not known yet")
            }
        }
    }

    /// `synTyConDefn_maybe`.
    pub fn syn_ty_con_defn_maybe_chirho(self) -> Option<(&'static [TyVarChirho], TypeChirho)> {
        let rhs_chirho = self.syn_ty_con_rhs_maybe_chirho()?;
        Some((self.ty_con_ty_vars_chirho(), rhs_chirho))
    }

    pub fn syn_ty_con_rhs_maybe_chirho(self) -> Option<TypeChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::SynonymTyConChirho { rhs_chirho, .. } => Some(**rhs_chirho),
            _ => None,
        }
    }

    // Families.

    pub fn is_family_ty_con_chirho(self) -> bool {
        self.fam_ty_con_flav_maybe_chirho().is_some()
    }

    pub fn fam_ty_con_flav_maybe_chirho(self) -> Option<&'static FamTyConFlavChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::FamilyTyConChirho { flavour_chirho, .. } => Some(flavour_chirho),
            _ => None,
        }
    }

    pub fn is_open_family_ty_con_chirho(self) -> bool {
        matches!(
            self.fam_ty_con_flav_maybe_chirho(),
            Some(
                FamTyConFlavChirho::OpenSynFamilyTyConChirho
                    | FamTyConFlavChirho::DataFamilyTyConChirho
            )
        )
    }

    pub fn is_type_family_ty_con_chirho(self) -> bool {
        self.fam_ty_con_flav_maybe_chirho()
            .is_some_and(|flavour_chirho| {
                !matches!(flavour_chirho, FamTyConFlavChirho::DataFamilyTyConChirho)
            })
    }

    pub fn is_data_family_ty_con_chirho(self) -> bool {
        matches!(
            self.fam_ty_con_flav_maybe_chirho(),
            Some(FamTyConFlavChirho::DataFamilyTyConChirho)
        )
    }

    pub fn is_open_type_family_ty_con_chirho(self) -> bool {
        matches!(
            self.fam_ty_con_flav_maybe_chirho(),
            Some(FamTyConFlavChirho::OpenSynFamilyTyConChirho)
        )
    }

    /// `isClosedSynFamilyTyConWithAxiom_maybe`.
    pub fn closed_syn_family_axiom_maybe_chirho(self) -> Option<CoAxiomChirho> {
        match self.fam_ty_con_flav_maybe_chirho() {
            Some(FamTyConFlavChirho::ClosedSynFamilyTyConChirho(axiom_chirho)) => **axiom_chirho,
            _ => None,
        }
    }

    /// `isBuiltInSynFamTyCon_maybe`, as a question.
    pub fn is_built_in_syn_fam_ty_con_chirho(self) -> bool {
        matches!(
            self.fam_ty_con_flav_maybe_chirho(),
            Some(FamTyConFlavChirho::BuiltInSynFamTyConChirho)
        )
    }

    pub fn ty_con_family_res_var_maybe_chirho(self) -> Option<NameChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::FamilyTyConChirho { res_var_chirho, .. } => *res_var_chirho,
            _ => None,
        }
    }

    /// `tyConInjectivityInfo`.
    pub fn ty_con_injectivity_info_chirho(self) -> InjectivityChirho {
        match self.details_chirho() {
            TyConDetailsChirho::FamilyTyConChirho {
                injectivity_chirho, ..
            } => injectivity_chirho.clone(),
            _ if self.is_injective_ty_con_chirho(RoleChirho::NominalChirho) => {
                InjectivityChirho::InjectiveChirho(vec![true; self.ty_con_arity_chirho()])
            }
            _ => InjectivityChirho::NotInjectiveChirho,
        }
    }

    /// `tyConAssoc_maybe`: the class a family is associated with.
    pub fn ty_con_assoc_maybe_chirho(self) -> Option<TyConChirho> {
        match self.ty_con_flavour_chirho() {
            TyConFlavourChirho::OpenFamilyFlavourChirho(_, parent_chirho) => parent_chirho,
            _ => None,
        }
    }

    // Tuples and sums.

    pub fn is_tuple_ty_con_chirho(self) -> bool {
        self.ty_con_tuple_maybe_chirho().is_some()
    }

    pub fn ty_con_tuple_maybe_chirho(self) -> Option<TupleSortChirho> {
        match self.alg_ty_con_rhs_maybe_chirho() {
            Some(AlgTyConRhsChirho::TupleTyConChirho {
                tup_sort_chirho, ..
            }) => Some(*tup_sort_chirho),
            _ => None,
        }
    }

    pub fn is_unboxed_tuple_ty_con_chirho(self) -> bool {
        self.ty_con_tuple_maybe_chirho() == Some(TupleSortChirho::UnboxedTupleChirho)
    }

    pub fn is_boxed_tuple_ty_con_chirho(self) -> bool {
        self.is_tuple_ty_con_chirho() && !self.is_unboxed_tuple_ty_con_chirho()
    }

    pub fn is_unboxed_sum_ty_con_chirho(self) -> bool {
        matches!(
            self.alg_ty_con_rhs_maybe_chirho(),
            Some(AlgTyConRhsChirho::SumTyConChirho { .. })
        )
    }

    pub fn is_lifted_alg_ty_con_chirho(self) -> bool {
        self.is_alg_ty_con_chirho() && is_lifted_type_kind_chirho(self.ty_con_res_kind_chirho())
    }

    // Promoted data constructors.

    pub fn is_promoted_data_con_chirho(self) -> bool {
        self.promoted_data_con_maybe_chirho().is_some()
    }

    /// `isPromotedDataCon_maybe`.
    pub fn promoted_data_con_maybe_chirho(self) -> Option<DataConChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::PromotedDataConChirho(con_chirho) => Some(*con_chirho),
            _ => None,
        }
    }

    pub fn is_promoted_tuple_ty_con_chirho(self) -> bool {
        self.promoted_data_con_maybe_chirho()
            .is_some_and(|con_chirho| con_chirho.ty_con_chirho().is_tuple_ty_con_chirho())
    }

    /// `isDataKindsPromotedDataCon`: `DataKinds` promoted it, `type data` did not declare it.
    pub fn is_data_kinds_promoted_data_con_chirho(self) -> bool {
        self.promoted_data_con_maybe_chirho()
            .is_some_and(|con_chirho| !con_chirho.is_type_data_con_chirho())
    }

    /// `isKindTyCon`: usable in a kind without `DataKinds`.
    pub fn is_kind_ty_con_chirho(self) -> bool {
        let type_chirho = self
            .promoted_data_con_maybe_chirho()
            .map_or(self, DataConChirho::ty_con_chirho);
        type_chirho
            .key_chirho()
            .is_some_and(TyConKeyChirho::is_kind_key_chirho)
    }

    /// `isImplicitTyCon`: it comes with something else and has no declaration of its own.
    pub fn is_implicit_ty_con_chirho(self) -> bool {
        match self.details_chirho() {
            TyConDetailsChirho::PrimTyConChirho | TyConDetailsChirho::PromotedDataConChirho(_) => {
                true
            }
            TyConDetailsChirho::SynonymTyConChirho { .. }
            | TyConDetailsChirho::TcTyConChirho { .. } => false,
            TyConDetailsChirho::FamilyTyConChirho { parent_chirho, .. } => parent_chirho.is_some(),
            TyConDetailsChirho::AlgTyConChirho { rhs_chirho, .. } => matches!(
                **rhs_chirho,
                AlgTyConRhsChirho::TupleTyConChirho { .. }
                    | AlgTyConRhsChirho::SumTyConChirho { .. }
            ),
        }
    }

    // Algebraic types and their constructors.

    pub fn is_gadt_syntax_ty_con_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            TyConDetailsChirho::AlgTyConChirho {
                gadt_syntax_chirho: true,
                ..
            }
        )
    }

    /// `isEnumerationTyCon`: every constructor is a constant, and there is at least one.
    pub fn is_enumeration_ty_con_chirho(self) -> bool {
        match self.alg_ty_con_rhs_maybe_chirho() {
            Some(AlgTyConRhsChirho::DataTyConChirho {
                data_cons_chirho, ..
            }) => {
                !data_cons_chirho.is_empty()
                    && data_cons_chirho.iter().all(|con_chirho| {
                        con_chirho.is_vanilla_chirho() && con_chirho.source_arity_chirho() == 0
                    })
            }
            Some(AlgTyConRhsChirho::TupleTyConChirho {
                tup_sort_chirho, ..
            }) => {
                self.ty_con_arity_chirho() == 0
                    && tup_sort_chirho.boxity_chirho() == BoxityChirho::BoxedChirho
            }
            _ => false,
        }
    }

    pub fn ty_con_c_type_maybe_chirho(self) -> Option<&'static CTypeChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { c_type_chirho, .. } => c_type_chirho.as_ref(),
            _ => None,
        }
    }

    /// `tcHasFixedRuntimeRep`: every type it makes has the same representation.
    ///
    /// # Panics
    ///
    /// For a promoted constructor, whose types have no values.
    pub fn tc_has_fixed_runtime_rep_chirho(self) -> bool {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { rhs_chirho, .. } => match &**rhs_chirho {
                AlgTyConRhsChirho::AbstractTyConChirho
                | AlgTyConRhsChirho::SumTyConChirho { .. } => false,
                AlgTyConRhsChirho::DataTyConChirho { .. }
                | AlgTyConRhsChirho::NewTyConChirho { .. } => {
                    is_fixed_runtime_rep_kind_chirho(self.ty_con_res_kind_chirho())
                }
                AlgTyConRhsChirho::TupleTyConChirho {
                    tup_sort_chirho, ..
                } => {
                    tup_sort_chirho.boxity_chirho() == BoxityChirho::BoxedChirho
                        || self.ty_con_arity_chirho() == 0
                }
                AlgTyConRhsChirho::UnaryClassTyConChirho { .. } => true,
            },
            TyConDetailsChirho::PrimTyConChirho => true,
            TyConDetailsChirho::SynonymTyConChirho { .. }
            | TyConDetailsChirho::FamilyTyConChirho { .. }
            | TyConDetailsChirho::TcTyConChirho { .. } => false,
            TyConDetailsChirho::PromotedDataConChirho(_) => {
                panic!("no value has the type '{self:?}")
            }
        }
    }

    /// `algTyConRhs`, nothing for another sort of type constructor.
    pub fn alg_ty_con_rhs_maybe_chirho(self) -> Option<&'static AlgTyConRhsChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { rhs_chirho, .. } => Some(rhs_chirho),
            _ => None,
        }
    }

    /// `algTcFlavour`.
    pub fn alg_ty_con_flavour_chirho(self) -> Option<&'static AlgTyConFlavChirho> {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho { flavour_chirho, .. } => Some(flavour_chirho),
            _ => None,
        }
    }

    /// `isTyConWithSrcDataCons`: a program can declare constructors for it.
    pub fn is_ty_con_with_src_data_cons_chirho(self) -> bool {
        self.is_data_family_ty_con_chirho()
            || self.is_vanilla_alg_ty_con_chirho()
                && matches!(
                    self.alg_ty_con_rhs_maybe_chirho(),
                    Some(
                        AlgTyConRhsChirho::DataTyConChirho { .. }
                            | AlgTyConRhsChirho::NewTyConChirho { .. }
                            | AlgTyConRhsChirho::TupleTyConChirho { .. }
                    )
                )
    }

    /// `tyConDataCons`.
    pub fn ty_con_data_cons_chirho(self) -> &'static [DataConChirho] {
        self.ty_con_data_cons_maybe_chirho().unwrap_or(&[])
    }

    pub fn ty_con_data_cons_maybe_chirho(self) -> Option<&'static [DataConChirho]> {
        match self.alg_ty_con_rhs_maybe_chirho()? {
            AlgTyConRhsChirho::AbstractTyConChirho => None,
            rhs_chirho => Some(rhs_chirho.visible_data_cons_chirho()),
        }
    }

    pub fn ty_con_single_data_con_maybe_chirho(self) -> Option<DataConChirho> {
        match self.alg_ty_con_rhs_maybe_chirho()? {
            AlgTyConRhsChirho::SumTyConChirho { .. } => None,
            rhs_chirho => match rhs_chirho.visible_data_cons_chirho() {
                [con_chirho] => Some(*con_chirho),
                _ => None,
            },
        }
    }

    /// `tyConSingleDataCon`.
    ///
    /// # Panics
    ///
    /// Unless it has one constructor.
    pub fn ty_con_single_data_con_chirho(self) -> DataConChirho {
        self.ty_con_single_data_con_maybe_chirho()
            .unwrap_or_else(|| panic!("{self:?} does not have one constructor"))
    }

    /// `tyConStupidTheta`.
    pub fn ty_con_stupid_theta_chirho(self) -> &'static [PredTypeChirho] {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho {
                stupid_theta_chirho,
                ..
            } => stupid_theta_chirho,
            _ => &[],
        }
    }

    // Newtypes.

    fn new_ty_con_chirho(
        self,
    ) -> Option<(
        DataConChirho,
        &'static LazyChirho<NewTyConRepChirho>,
        CoAxiomChirho,
    )> {
        match self.alg_ty_con_rhs_maybe_chirho()? {
            AlgTyConRhsChirho::NewTyConChirho {
                data_con_chirho,
                rep_chirho,
                nt_co_chirho,
            } => Some((*data_con_chirho, rep_chirho, *nt_co_chirho)),
            _ => None,
        }
    }

    /// What a newtype is made of.
    ///
    /// # Panics
    ///
    /// If it is not a newtype.
    pub fn new_ty_con_rep_chirho(self) -> &'static NewTyConRepChirho {
        self.new_ty_con_chirho()
            .unwrap_or_else(|| panic!("{self:?} is not a newtype"))
            .1
    }

    /// `newTyConRhs`.
    ///
    /// # Panics
    ///
    /// If it is not a newtype.
    pub fn new_ty_con_rhs_chirho(self) -> (&'static [TyVarChirho], TypeChirho) {
        (
            self.ty_con_ty_vars_chirho(),
            self.new_ty_con_rep_chirho().nt_rhs_chirho,
        )
    }

    /// `newTyConEtadRhs`.
    ///
    /// # Panics
    ///
    /// If it is not a newtype.
    pub fn new_ty_con_etad_rhs_chirho(self) -> (&'static [TyVarChirho], TypeChirho) {
        let rep_chirho = self.new_ty_con_rep_chirho();
        (
            &rep_chirho.nt_etad_vars_chirho,
            rep_chirho.nt_etad_rhs_chirho,
        )
    }

    /// `newTyConEtadArity`.
    ///
    /// # Panics
    ///
    /// If it is not a newtype.
    pub fn new_ty_con_etad_arity_chirho(self) -> usize {
        self.new_ty_con_etad_rhs_chirho().0.len()
    }

    pub fn new_ty_con_co_maybe_chirho(self) -> Option<CoAxiomChirho> {
        Some(self.new_ty_con_chirho()?.2)
    }

    pub fn new_ty_con_data_con_maybe_chirho(self) -> Option<DataConChirho> {
        Some(self.new_ty_con_chirho()?.0)
    }

    /// `unwrapNewTyConEtad_maybe`.
    pub fn unwrap_new_ty_con_etad_maybe_chirho(
        self,
    ) -> Option<(&'static [TyVarChirho], TypeChirho, CoAxiomChirho)> {
        let axiom_chirho = self.new_ty_con_co_maybe_chirho()?;
        let (vars_chirho, rhs_chirho) = self.new_ty_con_etad_rhs_chirho();
        Some((vars_chirho, rhs_chirho, axiom_chirho))
    }

    // Classes.

    pub fn is_unary_class_ty_con_chirho(self) -> bool {
        matches!(
            self.alg_ty_con_rhs_maybe_chirho(),
            Some(AlgTyConRhsChirho::UnaryClassTyConChirho { .. })
        )
    }

    pub fn is_class_ty_con_chirho(self) -> bool {
        self.ty_con_class_maybe_chirho().is_some()
    }

    pub fn ty_con_class_maybe_chirho(self) -> Option<ClassChirho> {
        match self.alg_ty_con_flavour_chirho()? {
            AlgTyConFlavChirho::ClassTyConChirho(class_chirho) => Some(*class_chirho),
            _ => None,
        }
    }

    /// `tyConATs`: the families associated with a class.
    pub fn ty_con_ats_chirho(self) -> Vec<TyConChirho> {
        self.ty_con_class_maybe_chirho()
            .map(ClassChirho::class_ats_chirho)
            .unwrap_or_default()
    }

    // Data family instances.

    pub fn is_fam_inst_ty_con_chirho(self) -> bool {
        self.ty_con_fam_inst_sig_maybe_chirho().is_some()
    }

    /// `tyConFamInstSig_maybe`: the family, the instance's arguments, and its axiom.
    pub fn ty_con_fam_inst_sig_maybe_chirho(
        self,
    ) -> Option<(TyConChirho, &'static [TypeChirho], CoAxiomChirho)> {
        match self.alg_ty_con_flavour_chirho()? {
            AlgTyConFlavChirho::DataFamInstTyConChirho {
                axiom_chirho,
                family_chirho,
                args_chirho,
            } => Some((*family_chirho, args_chirho, *axiom_chirho)),
            _ => None,
        }
    }

    // Type constructors whose declaration is being checked.

    pub fn is_tc_ty_con_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            TyConDetailsChirho::TcTyConChirho { .. }
        )
    }

    pub fn is_mono_tc_ty_con_chirho(self) -> bool {
        matches!(
            self.details_chirho(),
            TyConDetailsChirho::TcTyConChirho {
                is_poly_chirho: false,
                ..
            }
        )
    }

    /// `tcTyConScopedTyVars`.
    ///
    /// # Panics
    ///
    /// Unless its declaration is being checked.
    pub fn tc_ty_con_scoped_ty_vars_chirho(self) -> &'static [(NameChirho, TyVarChirho)] {
        match self.details_chirho() {
            TyConDetailsChirho::TcTyConChirho {
                scoped_tvs_chirho, ..
            } => scoped_tvs_chirho,
            _ => panic!("the declaration of {self:?} is checked"),
        }
    }

    // What it is called.

    /// `tyConFlavour`.
    pub fn ty_con_flavour_chirho(self) -> TyConFlavourChirho {
        match self.details_chirho() {
            TyConDetailsChirho::AlgTyConChirho {
                rhs_chirho,
                flavour_chirho,
                ..
            } => match (&**flavour_chirho, &**rhs_chirho) {
                (AlgTyConFlavChirho::ClassTyConChirho(_), _)
                | (_, AlgTyConRhsChirho::UnaryClassTyConChirho { .. }) => {
                    TyConFlavourChirho::ClassFlavourChirho
                }
                (
                    _,
                    AlgTyConRhsChirho::TupleTyConChirho {
                        tup_sort_chirho, ..
                    },
                ) => TyConFlavourChirho::TupleFlavourChirho(tup_sort_chirho.boxity_chirho()),
                (_, AlgTyConRhsChirho::SumTyConChirho { .. }) => {
                    TyConFlavourChirho::SumFlavourChirho
                }
                (_, AlgTyConRhsChirho::DataTyConChirho { .. }) => {
                    TyConFlavourChirho::DataTypeFlavourChirho
                }
                (_, AlgTyConRhsChirho::NewTyConChirho { .. }) => {
                    TyConFlavourChirho::NewtypeFlavourChirho
                }
                (_, AlgTyConRhsChirho::AbstractTyConChirho) => {
                    TyConFlavourChirho::AbstractTypeFlavourChirho
                }
            },
            TyConDetailsChirho::FamilyTyConChirho {
                flavour_chirho,
                parent_chirho,
                ..
            } => match flavour_chirho {
                FamTyConFlavChirho::DataFamilyTyConChirho => {
                    TyConFlavourChirho::OpenFamilyFlavourChirho(
                        TypeOrDataChirho::IAmDataChirho,
                        *parent_chirho,
                    )
                }
                FamTyConFlavChirho::OpenSynFamilyTyConChirho => {
                    TyConFlavourChirho::OpenFamilyFlavourChirho(
                        TypeOrDataChirho::IAmTypeChirho,
                        *parent_chirho,
                    )
                }
                FamTyConFlavChirho::ClosedSynFamilyTyConChirho(_)
                | FamTyConFlavChirho::AbstractClosedSynFamilyTyConChirho
                | FamTyConFlavChirho::BuiltInSynFamTyConChirho => {
                    TyConFlavourChirho::ClosedTypeFamilyFlavourChirho
                }
            },
            TyConDetailsChirho::SynonymTyConChirho { .. } => {
                TyConFlavourChirho::TypeSynonymFlavourChirho
            }
            TyConDetailsChirho::PrimTyConChirho => TyConFlavourChirho::BuiltInTypeFlavourChirho,
            TyConDetailsChirho::PromotedDataConChirho(_) => {
                TyConFlavourChirho::PromotedDataConFlavourChirho
            }
            TyConDetailsChirho::TcTyConChirho { flavour_chirho, .. } => *flavour_chirho,
        }
    }

    /// `tyConMustBeSaturated`, without looking at an algebraic type's constructors.
    pub fn ty_con_must_be_saturated_chirho(self) -> bool {
        match self.details_chirho() {
            TyConDetailsChirho::SynonymTyConChirho { .. } => true,
            TyConDetailsChirho::FamilyTyConChirho { flavour_chirho, .. } => {
                !matches!(flavour_chirho, FamTyConFlavChirho::DataFamilyTyConChirho)
            }
            TyConDetailsChirho::TcTyConChirho { flavour_chirho, .. } => {
                flavour_chirho.must_be_saturated_chirho()
            }
            _ => false,
        }
    }
}
