// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What is to be solved: `WantedConstraints` and `Implication` of
//! `compiler/GHC/Tc/Types/Constraint.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::coercion_chirho::{CoercionChirho, RewriterSetChirho};
use super::ct_chirho::{
    CtChirho, CtEvidenceChirho, DelayedErrorChirho, HoleChirho, IrredCtChirho, TcEvDestChirho,
    WantedCtChirho,
};
use super::ct_loc_chirho::{CtLocChirho, CtLocEnvChirho};
use super::evidence_chirho::{EvBindsVarChirho, EvVarChirho, IdSetChirho};
use super::origin_chirho::FixedRuntimeRepOriginChirho;
use crate::checker_chirho::things_chirho::{
    EqRelChirho, PredChirho, TyConFlavourChirho, classify_pred_type_chirho,
    is_call_stack_pred_chirho, is_equality_class_chirho, is_ip_class_chirho,
};
use crate::checker_chirho::types_chirho::{
    FvChirho, PredTypeChirho, SkolemInfoAnonChirho, TcLevelChirho, TcTyVarDetailsChirho,
    TyVarChirho, TyVarSetChirho, TypeChirho, UserTypeCtxtChirho, eq_type_chirho,
    get_ty_var_maybe_chirho, is_concrete_type_chirho, mk_invis_fun_tys_chirho,
    mk_spec_for_all_tys_chirho, tc_split_ty_con_app_maybe_chirho, ty_co_vars_of_type_chirho,
};

/// `WantedConstraints`.
#[derive(Clone, Debug, Default)]
pub struct WantedConstraintsChirho {
    /// `Cts`: at this level.
    pub wc_simple_chirho: Vec<CtChirho>,
    pub wc_impl_chirho: Vec<ImplicationChirho>,
    pub wc_errors_chirho: Vec<DelayedErrorChirho>,
}

/// `ImplicStatus`.
#[derive(Clone, Debug)]
pub enum ImplicStatusChirho {
    /// Everything inside is solved; the givens that are not needed.
    IcSolvedChirho {
        ics_dead_chirho: Vec<EvVarChirho>,
    },
    /// At least one constraint inside can never be solved.
    IcInsolubleChirho,
    /// The skolems cannot be brought into an order.
    IcBadTelescopeChirho,
    IcUnsolvedChirho,
}

impl ImplicStatusChirho {
    /// `isSolvedStatus`.
    pub fn is_solved_chirho(&self) -> bool {
        matches!(self, Self::IcSolvedChirho { .. })
    }

    /// `isInsolubleStatus`.
    pub fn is_insoluble_chirho(&self) -> bool {
        matches!(self, Self::IcInsolubleChirho | Self::IcBadTelescopeChirho)
    }
}

/// `HasGivenEqs`: whether the givens of an implication hold equalities.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HasGivenEqsChirho {
    NoGivenEqsChirho,
    /// Only for skolems of the implication itself.
    LocalGivenEqsChirho,
    MaybeGivenEqsChirho,
}

impl HasGivenEqsChirho {
    /// `<>`.
    #[must_use]
    pub fn and_chirho(self, other_chirho: Self) -> Self {
        match (self, other_chirho) {
            (Self::NoGivenEqsChirho, eqs_chirho) | (eqs_chirho, Self::NoGivenEqsChirho) => {
                eqs_chirho
            }
            (Self::LocalGivenEqsChirho, Self::LocalGivenEqsChirho) => Self::LocalGivenEqsChirho,
            _ => Self::MaybeGivenEqsChirho,
        }
    }
}

/// `EvNeedSet`: the variables that evidence needs, those that only default methods need
/// apart.
#[derive(Clone, Debug, Default)]
pub struct EvNeedSetChirho {
    pub ens_dms_chirho: IdSetChirho,
    pub ens_fvs_chirho: IdSetChirho,
}

impl EvNeedSetChirho {
    /// `unionEvNeedSet`.
    pub fn union_chirho(&mut self, other_chirho: &Self) {
        self.ens_dms_chirho
            .union_chirho(&other_chirho.ens_dms_chirho);
        self.ens_fvs_chirho
            .union_chirho(&other_chirho.ens_fvs_chirho);
    }

    /// `delGivensFromEvNeedSet`.
    pub fn remove_givens_chirho(&mut self, givens_chirho: &[EvVarChirho]) {
        for given_chirho in givens_chirho {
            self.ens_dms_chirho.remove_chirho(*given_chirho);
            self.ens_fvs_chirho.remove_chirho(*given_chirho);
        }
    }
}

/// `Implication`: `forall skolems. givens => wanted`, one level deeper than what is around.
#[derive(Clone, Debug)]
pub struct ImplicationChirho {
    /// The level of the skolems and of the variables made inside.
    pub ic_tclvl_chirho: TcLevelChirho,
    pub ic_info_chirho: &'static SkolemInfoAnonChirho,
    pub ic_skols_chirho: Vec<TyVarChirho>,
    pub ic_given_chirho: Vec<EvVarChirho>,
    pub ic_given_eqs_chirho: HasGivenEqsChirho,
    /// Whether contradictory givens are worth a warning.
    pub ic_warn_inaccessible_chirho: bool,
    pub ic_env_chirho: CtLocEnvChirho,
    pub ic_wanted_chirho: WantedConstraintsChirho,
    pub ic_binds_chirho: EvBindsVarChirho,
    /// What the solved part needs.
    pub ic_need_chirho: EvNeedSetChirho,
    /// What the solved implications that were dropped need.
    pub ic_need_implic_chirho: EvNeedSetChirho,
    pub ic_status_chirho: ImplicStatusChirho,
}

impl ImplicationChirho {
    /// `implicationPrototype`.
    pub fn new_chirho(
        ic_tclvl_chirho: TcLevelChirho,
        ic_info_chirho: &'static SkolemInfoAnonChirho,
        ic_env_chirho: CtLocEnvChirho,
        ic_binds_chirho: EvBindsVarChirho,
    ) -> Self {
        Self {
            ic_tclvl_chirho,
            ic_info_chirho,
            ic_skols_chirho: Vec::new(),
            ic_given_chirho: Vec::new(),
            ic_given_eqs_chirho: HasGivenEqsChirho::MaybeGivenEqsChirho,
            ic_warn_inaccessible_chirho: false,
            ic_env_chirho,
            ic_wanted_chirho: WantedConstraintsChirho::default(),
            ic_binds_chirho,
            ic_need_chirho: EvNeedSetChirho::default(),
            ic_need_implic_chirho: EvNeedSetChirho::default(),
            ic_status_chirho: ImplicStatusChirho::IcUnsolvedChirho,
        }
    }

    /// `checkImplicationInvariants`: every skolem is of this level and for this reason.
    pub fn is_well_formed_chirho(&self) -> bool {
        self.ic_skols_chirho
            .iter()
            .all(|skolem_chirho| match skolem_chirho.details_chirho() {
                Some(TcTyVarDetailsChirho::SkolemTvChirho {
                    info_chirho,
                    level_chirho,
                    ..
                }) => {
                    level_chirho.same_depth_as_chirho(self.ic_tclvl_chirho)
                        && check_skol_info_anon_chirho(
                            self.ic_info_chirho,
                            info_chirho.anon_chirho(),
                        )
                }
                _ => false,
            })
    }

    fn add_vars_chirho(&self, found_chirho: &mut FvChirho) {
        if self.ic_wanted_chirho.is_empty_chirho() {
            return;
        }
        let mut inner_chirho = FvChirho::default();
        self.ic_wanted_chirho.add_vars_chirho(&mut inner_chirho);
        for given_chirho in self.ic_given_chirho.iter().rev() {
            inner_chirho.type_chirho(given_chirho.type_chirho());
        }
        for skolem_chirho in self.ic_skols_chirho.iter().rev() {
            inner_chirho.type_chirho(skolem_chirho.kind_chirho());
        }
        for var_chirho in inner_chirho.list_chirho().into_iter().rev() {
            if !self.ic_skols_chirho.contains(&var_chirho) {
                found_chirho.unit_chirho(var_chirho);
            }
        }
    }
}

/// `checkTelescopeSkol`.
pub fn check_telescope_skol_chirho(info_chirho: &SkolemInfoAnonChirho) -> bool {
    matches!(info_chirho, SkolemInfoAnonChirho::ForAllSkolChirho(_))
}

/// `checkSkolInfoAnon`: whether a skolem with the second reason may be in an implication with
/// the first.
fn check_skol_info_anon_chirho(
    implication_chirho: &SkolemInfoAnonChirho,
    skolem_chirho: &SkolemInfoAnonChirho,
) -> bool {
    use SkolemInfoAnonChirho as InfoChirho;
    let h98_data_decl_chirho = |flavour_chirho: &TyConFlavourChirho| {
        matches!(
            flavour_chirho,
            TyConFlavourChirho::DataTypeFlavourChirho | TyConFlavourChirho::NewtypeFlavourChirho
        )
    };
    match (implication_chirho, skolem_chirho) {
        (
            InfoChirho::SigSkolChirho(ctxt1_chirho, ty1_chirho, tvs1_chirho),
            InfoChirho::SigSkolChirho(ctxt2_chirho, ty2_chirho, tvs2_chirho),
        ) => {
            ctxt1_chirho == ctxt2_chirho
                && eq_type_chirho(*ty1_chirho, *ty2_chirho)
                && tvs1_chirho == tvs2_chirho
        }
        (
            InfoChirho::SigTypeSkolChirho(ctxt1_chirho),
            InfoChirho::SigTypeSkolChirho(ctxt2_chirho),
        ) => ctxt1_chirho == ctxt2_chirho,
        (InfoChirho::IpSkolChirho(names1_chirho), InfoChirho::IpSkolChirho(names2_chirho)) => {
            names1_chirho == names2_chirho
        }
        (InfoChirho::DerivSkolChirho(pred1_chirho), InfoChirho::DerivSkolChirho(pred2_chirho)) => {
            eq_type_chirho(*pred1_chirho, *pred2_chirho)
        }
        (
            InfoChirho::TyConSkolChirho(flavour1_chirho, name1_chirho),
            InfoChirho::TyConSkolChirho(flavour2_chirho, name2_chirho),
        ) => flavour1_chirho == flavour2_chirho && name1_chirho == name2_chirho,
        (
            InfoChirho::MethSkolChirho(name1_chirho, default1_chirho),
            InfoChirho::MethSkolChirho(name2_chirho, default2_chirho),
        ) => name1_chirho == name2_chirho && default1_chirho == default2_chirho,
        (InfoChirho::RuleSkolChirho(name1_chirho), InfoChirho::RuleSkolChirho(name2_chirho)) => {
            name1_chirho == name2_chirho
        }
        (
            InfoChirho::DataConSkolChirho(name1_chirho),
            InfoChirho::DataConSkolChirho(name2_chirho),
        )
        | (InfoChirho::SpecESkolChirho(name1_chirho), InfoChirho::SpecESkolChirho(name2_chirho)) => {
            name1_chirho == name2_chirho
        }
        (InfoChirho::PatSkolChirho(con1_chirho, _), InfoChirho::PatSkolChirho(con2_chirho, _)) => {
            con1_chirho.name_chirho() == con2_chirho.name_chirho()
        }
        (InfoChirho::InferSkolChirho(ids1_chirho), InfoChirho::InferSkolChirho(ids2_chirho)) => {
            ids1_chirho.len() == ids2_chirho.len()
                && ids1_chirho
                    .iter()
                    .zip(ids2_chirho)
                    .all(|((name1_chirho, _), (name2_chirho, _))| name1_chirho == name2_chirho)
        }
        (
            InfoChirho::UnifyForAllSkolChirho(ty1_chirho),
            InfoChirho::UnifyForAllSkolChirho(ty2_chirho),
        ) => eq_type_chirho(*ty1_chirho, *ty2_chirho),
        (
            InfoChirho::InstSkolChirho(..) | InfoChirho::FamInstSkolChirho,
            InfoChirho::InstSkolChirho(..),
        )
        | (
            InfoChirho::FamInstSkolChirho | InfoChirho::DataConSkolChirho(_),
            InfoChirho::FamInstSkolChirho,
        )
        | (InfoChirho::BracketSkolChirho, InfoChirho::BracketSkolChirho)
        | (InfoChirho::ReifySkolChirho, InfoChirho::ReifySkolChirho)
        | (InfoChirho::RuntimeUnkSkolChirho, InfoChirho::RuntimeUnkSkolChirho)
        | (InfoChirho::ArrowReboundIfSkolChirho, InfoChirho::ArrowReboundIfSkolChirho)
        | (InfoChirho::UnkSkolChirho, InfoChirho::UnkSkolChirho)
        | (InfoChirho::ForAllSkolChirho(_), _) => true,
        (
            InfoChirho::DataConSkolChirho(_)
            | InfoChirho::SigTypeSkolChirho(UserTypeCtxtChirho::DerivClauseCtxtChirho),
            InfoChirho::TyConSkolChirho(flavour_chirho, _),
        ) => h98_data_decl_chirho(flavour_chirho),
        _ => false,
    }
}

impl WantedConstraintsChirho {
    /// `mkSimpleWC`.
    pub fn simple_chirho(evidence_chirho: impl IntoIterator<Item = CtEvidenceChirho>) -> Self {
        Self {
            wc_simple_chirho: evidence_chirho
                .into_iter()
                .map(CtChirho::CNonCanonicalChirho)
                .collect(),
            ..Self::default()
        }
    }

    /// `mkImplicWC`.
    pub fn implications_chirho(wc_impl_chirho: Vec<ImplicationChirho>) -> Self {
        Self {
            wc_impl_chirho,
            ..Self::default()
        }
    }

    /// `isEmptyWC`.
    pub fn is_empty_chirho(&self) -> bool {
        self.wc_simple_chirho.is_empty()
            && self.wc_impl_chirho.is_empty()
            && self.wc_errors_chirho.is_empty()
    }

    /// `isSolvedWC`.
    pub fn is_solved_chirho(&self) -> bool {
        self.wc_simple_chirho.is_empty()
            && self.wc_errors_chirho.is_empty()
            && self
                .wc_impl_chirho
                .iter()
                .all(|implication_chirho| implication_chirho.ic_status_chirho.is_solved_chirho())
    }

    /// `andWC`.
    pub fn append_chirho(&mut self, mut other_chirho: Self) {
        self.wc_simple_chirho
            .append(&mut other_chirho.wc_simple_chirho);
        self.wc_impl_chirho.append(&mut other_chirho.wc_impl_chirho);
        self.wc_errors_chirho
            .append(&mut other_chirho.wc_errors_chirho);
    }

    /// `addInsols`.
    pub fn add_insols_chirho(&mut self, insols_chirho: impl IntoIterator<Item = IrredCtChirho>) {
        self.wc_simple_chirho
            .extend(insols_chirho.into_iter().map(CtChirho::CIrredCanChirho));
    }

    /// `addDelayedErrors`.
    pub fn add_delayed_errors_chirho(&mut self, errors_chirho: Vec<DelayedErrorChirho>) {
        self.wc_errors_chirho.splice(0..0, errors_chirho);
    }

    /// `addHoles`.
    pub fn add_holes_chirho(&mut self, holes_chirho: Vec<HoleChirho>) {
        self.add_delayed_errors_chirho(
            holes_chirho
                .into_iter()
                .map(DelayedErrorChirho::DeHoleChirho)
                .collect(),
        );
    }

    /// `addNotConcreteError`.
    pub fn add_not_concrete_error_chirho(
        &mut self,
        nce_loc_chirho: CtLocChirho,
        nce_frr_origin_chirho: &'static FixedRuntimeRepOriginChirho,
    ) {
        self.add_delayed_errors_chirho(vec![DelayedErrorChirho::DeNotConcreteChirho {
            nce_loc_chirho,
            nce_frr_origin_chirho,
        }]);
    }

    /// `addMultiplicityCoercionError`.
    pub fn add_multiplicity_error_chirho(
        &mut self,
        co_chirho: CoercionChirho,
        loc_chirho: CtLocChirho,
    ) {
        self.add_delayed_errors_chirho(vec![DelayedErrorChirho::DeMultiplicityChirho(
            co_chirho, loc_chirho,
        )]);
    }

    /// `dropMisleading`: after an error that stopped the checker in the middle, only the
    /// constraints that still mean something.
    pub fn drop_misleading_chirho(&mut self) {
        self.wc_simple_chirho
            .retain(CtChirho::is_insoluble_wanted_chirho);
        self.drop_misleading_below_chirho();
    }

    fn drop_misleading_below_chirho(&mut self) {
        self.wc_errors_chirho
            .retain(|error_chirho| match error_chirho {
                DelayedErrorChirho::DeHoleChirho(hole_chirho) => {
                    hole_chirho.is_out_of_scope_chirho()
                }
                DelayedErrorChirho::DeNotConcreteChirho { .. }
                | DelayedErrorChirho::DeMultiplicityChirho(..) => true,
            });
        for implication_chirho in &mut self.wc_impl_chirho {
            let wanted_chirho = &mut implication_chirho.ic_wanted_chirho;
            wanted_chirho.wc_simple_chirho.retain(|ct_chirho| {
                match classify_pred_type_chirho(ct_chirho.pred_chirho()) {
                    PredChirho::ClassPredChirho(class_chirho, _) => {
                        is_equality_class_chirho(class_chirho)
                    }
                    _ => true,
                }
            });
            wanted_chirho.drop_misleading_below_chirho();
        }
    }

    /// `insolubleWC`: whether an error is certain.
    pub fn is_insoluble_chirho(&self) -> bool {
        self.wc_simple_chirho
            .iter()
            .any(CtChirho::is_insoluble_wanted_chirho)
            || self
                .wc_impl_chirho
                .iter()
                .any(|implication_chirho| implication_chirho.ic_status_chirho.is_insoluble_chirho())
            || self
                .wc_errors_chirho
                .iter()
                .any(|error_chirho| match error_chirho {
                    DelayedErrorChirho::DeHoleChirho(hole_chirho) => {
                        hole_chirho.is_out_of_scope_chirho()
                    }
                    DelayedErrorChirho::DeNotConcreteChirho { .. } => true,
                    DelayedErrorChirho::DeMultiplicityChirho(..) => false,
                })
    }

    /// `superClassesMightHelp`: whether expanding superclasses could solve more. Not for
    /// implicit parameters, which are nobody's superclasses.
    pub fn super_classes_might_help_chirho(&self) -> bool {
        self.wc_simple_chirho
            .iter()
            .any(|ct_chirho| !matches!(ct_chirho, CtChirho::CDictCanChirho(dict_chirho) if is_ip_class_chirho(dict_chirho.di_cls_chirho)))
            || self.wc_impl_chirho.iter().any(|implication_chirho| {
                matches!(implication_chirho.ic_status_chirho, ImplicStatusChirho::IcUnsolvedChirho)
                    && implication_chirho.ic_wanted_chirho.super_classes_might_help_chirho()
            })
    }

    /// `boundOccNamesOfWC`, as the variables.
    pub fn bound_vars_chirho(&self) -> Vec<TyVarChirho> {
        let mut vars_chirho = Vec::new();
        for implication_chirho in &self.wc_impl_chirho {
            vars_chirho.extend(&implication_chirho.ic_skols_chirho);
            vars_chirho.extend(implication_chirho.ic_wanted_chirho.bound_vars_chirho());
        }
        vars_chirho
    }

    /// `tyCoVarsOfWCList`.
    pub fn vars_list_chirho(&self) -> Vec<TyVarChirho> {
        let mut found_chirho = FvChirho::default();
        self.add_vars_chirho(&mut found_chirho);
        found_chirho.list_chirho()
    }

    fn add_vars_chirho(&self, found_chirho: &mut FvChirho) {
        // GHC's sets of free variables gather from the right.
        for error_chirho in self.wc_errors_chirho.iter().rev() {
            if let DelayedErrorChirho::DeHoleChirho(hole_chirho) = error_chirho {
                found_chirho.type_chirho(hole_chirho.hole_ty_chirho);
            }
        }
        for implication_chirho in self.wc_impl_chirho.iter().rev() {
            implication_chirho.add_vars_chirho(found_chirho);
        }
        for ct_chirho in self.wc_simple_chirho.iter().rev() {
            found_chirho.type_chirho(ct_chirho.pred_chirho());
        }
    }

    /// `nonDefaultableTyVarsOfWC`: variables whose representation must become known, and
    /// which therefore may not be defaulted to `LiftedRep` in silence.
    pub fn non_defaultable_ty_vars_chirho(&self) -> TyVarSetChirho {
        let mut vars_chirho = TyVarSetChirho::default();
        for ct_chirho in &self.wc_simple_chirho {
            if let PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) =
                classify_pred_type_chirho(ct_chirho.pred_chirho())
            {
                let concrete_against_chirho = |var_chirho: TypeChirho, other_chirho: TypeChirho| {
                    get_ty_var_maybe_chirho(var_chirho).filter(|var_chirho| {
                        var_chirho.is_concrete_ty_var_chirho()
                            && !is_concrete_type_chirho(other_chirho)
                    })
                };
                if let Some(var_chirho) = concrete_against_chirho(left_chirho, right_chirho)
                    .or_else(|| concrete_against_chirho(right_chirho, left_chirho))
                {
                    vars_chirho.insert_chirho(var_chirho);
                }
            }
        }
        for implication_chirho in &self.wc_impl_chirho {
            vars_chirho.union_chirho(
                &implication_chirho
                    .ic_wanted_chirho
                    .non_defaultable_ty_vars_chirho(),
            );
        }
        for error_chirho in &self.wc_errors_chirho {
            if let DelayedErrorChirho::DeNotConcreteChirho {
                nce_frr_origin_chirho,
                ..
            } = error_chirho
            {
                vars_chirho.union_chirho(&ty_co_vars_of_type_chirho(
                    nce_frr_origin_chirho.frr_type_chirho(),
                ));
            }
        }
        vars_chirho
    }

    /// `approximateWCX`: the constraints that do not depend on the skolems and equalities of
    /// implications, in the order in which quantifying takes them; and the variables of those
    /// over which nothing may be quantified.
    pub fn approximate_chirho(
        &self,
        include_non_quantifiable_chirho: bool,
    ) -> (Vec<CtChirho>, TyVarSetChirho) {
        let mut floated_chirho = FloatedChirho {
            include_non_quantifiable_chirho,
            ..FloatedChirho::default()
        };
        floated_chirho.wanted_chirho(self, false, &mut Vec::new());
        floated_chirho.quantifiable_chirho.reverse();
        (
            floated_chirho.quantifiable_chirho,
            floated_chirho.other_vars_chirho,
        )
    }
}

/// The walk of `approximateWCX`.
#[derive(Default)]
struct FloatedChirho {
    include_non_quantifiable_chirho: bool,
    quantifiable_chirho: Vec<CtChirho>,
    other_vars_chirho: TyVarSetChirho,
}

impl FloatedChirho {
    fn wanted_chirho(
        &mut self,
        wanted_chirho: &WantedConstraintsChirho,
        under_eqs_chirho: bool,
        trapping_chirho: &mut Vec<TyVarChirho>,
    ) {
        for implication_chirho in wanted_chirho.wc_impl_chirho.iter().rev() {
            let outer_chirho = trapping_chirho.len();
            trapping_chirho.extend(&implication_chirho.ic_skols_chirho);
            let eqs_chirho = under_eqs_chirho
                || implication_chirho.ic_given_eqs_chirho == HasGivenEqsChirho::MaybeGivenEqsChirho;
            self.wanted_chirho(
                &implication_chirho.ic_wanted_chirho,
                eqs_chirho,
                trapping_chirho,
            );
            trapping_chirho.truncate(outer_chirho);
        }
        for ct_chirho in wanted_chirho.wc_simple_chirho.iter().rev() {
            self.ct_chirho(ct_chirho, under_eqs_chirho, trapping_chirho);
        }
    }

    fn ct_chirho(
        &mut self,
        ct_chirho: &CtChirho,
        under_eqs_chirho: bool,
        trapping_chirho: &[TyVarChirho],
    ) {
        if ct_chirho.is_given_chirho() || ct_chirho.is_insoluble_chirho() {
            return;
        }
        let vars_chirho = ty_co_vars_of_type_chirho(ct_chirho.pred_chirho());
        if trapping_chirho
            .iter()
            .any(|skolem_chirho| vars_chirho.contains_chirho(*skolem_chirho))
        {
            return;
        }
        if self.include_non_quantifiable_chirho
            || is_quantifiable_chirho(under_eqs_chirho, ct_chirho.pred_chirho())
        {
            self.quantifiable_chirho.push(ct_chirho.clone());
        } else {
            self.other_vars_chirho.union_chirho(&vars_chirho);
        }
    }
}

fn is_quantifiable_chirho(under_eqs_chirho: bool, pred_chirho: PredTypeChirho) -> bool {
    let is_family_app_chirho = |ty_chirho: TypeChirho| {
        tc_split_ty_con_app_maybe_chirho(ty_chirho)
            .is_some_and(|(con_chirho, _)| con_chirho.is_type_family_ty_con_chirho())
    };
    match classify_pred_type_chirho(pred_chirho) {
        PredChirho::EqPredChirho(_, _, _) if under_eqs_chirho => false,
        PredChirho::EqPredChirho(EqRelChirho::NomEqChirho, left_chirho, right_chirho) => {
            is_family_app_chirho(left_chirho) || is_family_app_chirho(right_chirho)
        }
        PredChirho::EqPredChirho(EqRelChirho::ReprEqChirho, _, _)
        | PredChirho::IrredPredChirho(_) => true,
        PredChirho::ClassPredChirho(class_chirho, types_chirho) => {
            is_call_stack_pred_chirho(class_chirho, types_chirho).is_none()
        }
        PredChirho::ForAllPredChirho(..) => false,
    }
}

/// `getPendingWantedScs`: takes the constraints whose superclasses are not yet expanded out
/// as they are, and leaves them marked as expanded.
pub fn take_pending_wanted_scs_chirho(simples_chirho: &mut [CtChirho]) -> Vec<CtChirho> {
    let mut pending_chirho: Vec<CtChirho> = Vec::new();
    for ct_chirho in simples_chirho {
        if ct_chirho.is_pending_sc_dict_chirho() {
            pending_chirho.push(ct_chirho.clone());
            if let CtChirho::CDictCanChirho(dict_chirho) = ct_chirho {
                dict_chirho.di_pend_sc_chirho = 0;
            }
        }
    }
    pending_chirho.reverse();
    pending_chirho
}

/// `rewriterSetFromCts`: the holes of the equalities among them.
pub fn rewriter_set_from_cts_chirho(cts_chirho: &[CtChirho]) -> RewriterSetChirho {
    let mut holes_chirho = RewriterSetChirho::default();
    for ct_chirho in cts_chirho {
        if let CtEvidenceChirho::CtWantedChirho(WantedCtChirho {
            ctev_dest_chirho: TcEvDestChirho::HoleDestChirho(hole_chirho),
            ..
        }) = ct_chirho.evidence_chirho()
        {
            holes_chirho.insert_chirho(*hole_chirho);
        }
    }
    holes_chirho
}

/// `wrapType`.
pub fn wrap_type_chirho(
    ty_chirho: TypeChirho,
    skolems_chirho: &[TyVarChirho],
    givens_chirho: &[PredTypeChirho],
) -> TypeChirho {
    mk_spec_for_all_tys_chirho(
        skolems_chirho,
        mk_invis_fun_tys_chirho(givens_chirho, ty_chirho),
    )
}

/// `getUserGivensFromImplics`: the implications that have givens, the outermost first.
pub fn user_givens_chirho<'a>(
    implications_chirho: &[&'a ImplicationChirho],
) -> Vec<&'a ImplicationChirho> {
    implications_chirho
        .iter()
        .rev()
        .copied()
        .filter(|outer_chirho| !outer_chirho.ic_given_chirho.is_empty())
        .collect()
}
