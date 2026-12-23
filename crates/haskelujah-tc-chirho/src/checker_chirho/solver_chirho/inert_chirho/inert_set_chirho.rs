// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The constraints that have been worked on and cannot rewrite each other any further:
//! `InertSet` of `compiler/GHC/Tc/Solver/InertSet.hs`. Which of them a new equality makes
//! work again is in `kick_out_chirho`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::rc::Rc;

use haskelujah_span_chirho::{ByteOffsetChirho, FileIdChirho};

use super::app_map_chirho::{DictMapChirho, FunEqMapChirho, OrderChirho};
use crate::checker_chirho::constraint_chirho::{
    CtChirho, CtEvidenceChirho, CtFlavourChirho, CtLocChirho, CtOriginChirho, DictCtChirho,
    EqCtChirho, IrredCtChirho, QcInstChirho, ReductionChirho, SwapFlagChirho,
};
use crate::checker_chirho::things_chirho::{
    CanEqLhsChirho, ClassChirho, EqRelChirho, PredChirho, TyConChirho, TyConKeyChirho,
    classify_pred_type_chirho, could_be_ip_like_chirho, is_class_pred_chirho,
    is_eq_class_pred_chirho,
};
use crate::checker_chirho::types_chirho::{
    TcLevelChirho, TyVarChirho, TyVarEnvChirho, TypeChirho, eq_type_chirho,
    get_ty_var_maybe_chirho, tc_split_ty_con_app_maybe_chirho,
};

/// `InertEqs`: the equalities of each variable on the left, in the order of `DVarEnv`.
#[derive(Clone, Default)]
pub struct InertEqsChirho {
    by_var_chirho: Rc<TyVarEnvChirho<(i32, Vec<EqCtChirho>)>>,
    order_chirho: OrderChirho,
}

impl InertEqsChirho {
    /// `findTyEqs`.
    fn get_chirho(&self, var_chirho: TyVarChirho) -> Option<&Vec<EqCtChirho>> {
        self.by_var_chirho
            .get_chirho(var_chirho)
            .map(|(_, own_chirho)| own_chirho)
    }

    /// `foldTyEqs` with a list.
    fn iter_chirho(&self) -> impl Iterator<Item = &EqCtChirho> {
        let mut own_chirho: Vec<_> = self.by_var_chirho.values_chirho().collect();
        own_chirho.sort_by_key(|(place_chirho, _)| self.order_chirho.rank_chirho(*place_chirho));
        own_chirho
            .into_iter()
            .flat_map(|(_, own_chirho)| own_chirho)
    }

    /// `addTyEq`: the variable keeps its place.
    fn add_chirho(&mut self, var_chirho: TyVarChirho, eq_chirho: EqCtChirho) {
        let by_var_chirho = Rc::make_mut(&mut self.by_var_chirho);
        let (place_chirho, mut own_chirho) = by_var_chirho
            .remove_chirho(var_chirho)
            .unwrap_or_else(|| (self.order_chirho.newest_chirho(), Vec::new()));
        own_chirho.insert(0, eq_chirho);
        by_var_chirho.insert_chirho(var_chirho, (place_chirho, own_chirho));
    }

    /// Changes the equalities of a variable, which comes last after that.
    fn change_chirho(
        &mut self,
        var_chirho: TyVarChirho,
        change_chirho: impl FnOnce(Vec<EqCtChirho>) -> Option<Vec<EqCtChirho>>,
    ) {
        let by_var_chirho = Rc::make_mut(&mut self.by_var_chirho);
        let own_chirho = by_var_chirho.remove_chirho(var_chirho);
        if let Some(own_chirho) = own_chirho.and_then(|(_, own_chirho)| change_chirho(own_chirho)) {
            by_var_chirho
                .insert_chirho(var_chirho, (self.order_chirho.newest_chirho(), own_chirho));
        }
    }

    /// `partitionInertEqs`, which turns the order around.
    pub fn partition_chirho(
        &mut self,
        wanted_chirho: impl Fn(&EqCtChirho) -> bool,
    ) -> Vec<EqCtChirho> {
        let taken_chirho: Vec<EqCtChirho> = self
            .iter_chirho()
            .filter(|eq_chirho| wanted_chirho(eq_chirho))
            .cloned()
            .collect();
        self.order_chirho.turn_chirho();
        if taken_chirho.is_empty() {
            return taken_chirho;
        }
        let by_var_chirho = Rc::make_mut(&mut self.by_var_chirho);
        let vars_chirho: Vec<TyVarChirho> = by_var_chirho
            .iter_chirho()
            .filter(|(_, (_, own_chirho))| own_chirho.iter().any(&wanted_chirho))
            .map(|(var_chirho, _)| var_chirho)
            .collect();
        for var_chirho in vars_chirho {
            let Some((place_chirho, mut own_chirho)) = by_var_chirho.remove_chirho(var_chirho)
            else {
                continue;
            };
            own_chirho.retain(|eq_chirho| !wanted_chirho(eq_chirho));
            if !own_chirho.is_empty() {
                by_var_chirho.insert_chirho(var_chirho, (place_chirho, own_chirho));
            }
        }
        taken_chirho
    }
}

/// `InertSet`. A copy shares its parts with the original until one of them changes.
#[derive(Clone)]
pub struct InertSetChirho {
    pub inert_cans_chirho: InertCansChirho,
    /// The givens alone, as they were when the solver got to the wanteds: what an
    /// implication inside starts from.
    pub inert_givens_chirho: InertCansChirho,
    /// `CycleBreakerVarStack`: for each implication from the outside in, the cycle breakers
    /// made there and what they stand for.
    pub inert_cycle_breakers_chirho: Vec<Rc<Vec<(TyVarChirho, TypeChirho)>>>,
    /// What type family applications have reduced to.
    pub inert_famapp_cache_chirho: FunEqMapChirho<ReductionChirho>,
    /// Dictionaries solved with an instance, for use in solving their own superclasses and
    /// arguments.
    pub inert_solved_dicts_chirho: DictMapChirho<DictCtChirho>,
    /// Dictionaries solved with an instance that overlaps in a way that Safe Haskell does
    /// not allow.
    pub inert_safehask_chirho: DictMapChirho<DictCtChirho>,
}

/// `InertCans`: the canonical constraints.
#[derive(Clone)]
pub struct InertCansChirho {
    pub inert_eqs_chirho: InertEqsChirho,
    pub inert_funeqs_chirho: FunEqMapChirho<Vec<EqCtChirho>>,
    pub inert_dicts_chirho: DictMapChirho<DictCtChirho>,
    pub inert_qcis_chirho: Rc<Vec<QcInstChirho>>,
    pub inert_irreds_chirho: Rc<Vec<IrredCtChirho>>,
    /// The level of the innermost given equality, other than those that only bind a skolem
    /// of their own implication. No variable from outside of it is touchable.
    pub inert_given_eq_lvl_chirho: TcLevelChirho,
    /// Whether this level has a given equality at all.
    pub inert_given_eqs_chirho: bool,
}

impl InertCansChirho {
    /// `emptyInertCans`.
    pub fn new_chirho(inert_given_eq_lvl_chirho: TcLevelChirho) -> Self {
        Self {
            inert_eqs_chirho: InertEqsChirho::default(),
            inert_funeqs_chirho: FunEqMapChirho::default(),
            inert_dicts_chirho: DictMapChirho::default(),
            inert_qcis_chirho: Rc::default(),
            inert_irreds_chirho: Rc::default(),
            inert_given_eq_lvl_chirho,
            inert_given_eqs_chirho: false,
        }
    }

    /// `addEqToCans`.
    pub fn add_eq_chirho(&mut self, level_chirho: TcLevelChirho, eq_chirho: EqCtChirho) {
        self.upd_given_eqs_chirho(
            level_chirho,
            &eq_chirho.eq_ev_chirho,
            Some((eq_chirho.eq_lhs_chirho, eq_chirho.eq_rhs_chirho)),
        );
        match eq_chirho.eq_lhs_chirho {
            CanEqLhsChirho::TyVarLhsChirho(var_chirho) => {
                self.inert_eqs_chirho.add_chirho(var_chirho, eq_chirho);
            }
            CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
                self.inert_funeqs_chirho
                    .alter_chirho(con_chirho, args_chirho, |own_chirho| {
                        let mut own_chirho = own_chirho.unwrap_or_default();
                        own_chirho.insert(0, eq_chirho);
                        Some(own_chirho)
                    });
            }
        }
    }

    /// `findEq`: the equalities with the left side.
    pub fn find_eq_chirho(&self, lhs_chirho: CanEqLhsChirho) -> &[EqCtChirho] {
        match lhs_chirho {
            CanEqLhsChirho::TyVarLhsChirho(var_chirho) => {
                self.inert_eqs_chirho.get_chirho(var_chirho)
            }
            CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
                self.inert_funeqs_chirho.get_chirho(con_chirho, args_chirho)
            }
        }
        .map_or(&[], Vec::as_slice)
    }

    /// `foldTyEqs` with a list.
    pub fn ty_eqs_chirho(&self) -> impl Iterator<Item = &EqCtChirho> {
        self.inert_eqs_chirho.iter_chirho()
    }

    /// `foldFunEqs` with a list.
    pub fn fun_eqs_chirho(&self) -> impl Iterator<Item = &EqCtChirho> {
        self.inert_funeqs_chirho.iter_chirho().flatten()
    }

    /// `delEq`.
    fn del_eq_chirho(&mut self, eq_chirho: &EqCtChirho) {
        let others_chirho = |mut own_chirho: Vec<EqCtChirho>| {
            own_chirho.retain(|other_chirho| {
                !eq_type_chirho(eq_chirho.eq_rhs_chirho, other_chirho.eq_rhs_chirho)
            });
            (!own_chirho.is_empty()).then_some(own_chirho)
        };
        match eq_chirho.eq_lhs_chirho {
            CanEqLhsChirho::TyVarLhsChirho(var_chirho) => {
                self.inert_eqs_chirho
                    .change_chirho(var_chirho, others_chirho);
            }
            CanEqLhsChirho::TyFamLhsChirho(con_chirho, args_chirho) => {
                self.inert_funeqs_chirho
                    .alter_chirho(con_chirho, args_chirho, |own_chirho| {
                        own_chirho.and_then(others_chirho)
                    });
            }
        }
    }

    /// `addDict`.
    pub fn add_dict_chirho(&mut self, dict_chirho: DictCtChirho) {
        self.inert_dicts_chirho.insert_dict_chirho(
            dict_chirho.di_cls_chirho,
            dict_chirho.di_tys_chirho,
            dict_chirho,
        );
    }

    /// `delDict`.
    pub fn del_dict_chirho(&mut self, dict_chirho: &DictCtChirho) {
        self.inert_dicts_chirho.remove_chirho(
            dict_chirho.di_cls_chirho.class_ty_con_chirho(),
            dict_chirho.di_tys_chirho,
        );
    }

    /// `addIrredToCans`.
    pub fn add_irred_chirho(&mut self, level_chirho: TcLevelChirho, irred_chirho: IrredCtChirho) {
        self.upd_given_eqs_chirho(level_chirho, &irred_chirho.ir_ev_chirho, None);
        Rc::make_mut(&mut self.inert_irreds_chirho).push(irred_chirho);
    }

    /// `delIrred`.
    pub fn del_irred_chirho(&mut self, irred_chirho: &IrredCtChirho) {
        let unique_chirho = irred_chirho.ir_ev_chirho.unique_chirho();
        Rc::make_mut(&mut self.inert_irreds_chirho)
            .retain(|other_chirho| other_chirho.ir_ev_chirho.unique_chirho() != unique_chirho);
    }

    /// `findMatchingIrreds`: the constraints of the same type, where an equality is the same
    /// the other way around.
    pub fn find_matching_irreds_chirho(
        &self,
        evidence_chirho: &CtEvidenceChirho,
    ) -> Vec<(IrredCtChirho, SwapFlagChirho)> {
        let pred_chirho = evidence_chirho.pred_chirho();
        let wanted_chirho = classify_pred_type_chirho(pred_chirho);
        self.inert_irreds_chirho
            .iter()
            .filter_map(|irred_chirho| {
                let other_chirho = irred_chirho.ir_ev_chirho.pred_chirho();
                let PredChirho::EqPredChirho(rel_chirho, left_chirho, right_chirho) =
                    &wanted_chirho
                else {
                    return eq_type_chirho(other_chirho, pred_chirho)
                        .then(|| (irred_chirho.clone(), SwapFlagChirho::NotSwappedChirho));
                };
                let PredChirho::EqPredChirho(
                    other_rel_chirho,
                    other_left_chirho,
                    other_right_chirho,
                ) = classify_pred_type_chirho(other_chirho)
                else {
                    return None;
                };
                if *rel_chirho != other_rel_chirho {
                    return None;
                }
                if eq_type_chirho(*left_chirho, other_left_chirho)
                    && eq_type_chirho(*right_chirho, other_right_chirho)
                {
                    Some((irred_chirho.clone(), SwapFlagChirho::NotSwappedChirho))
                } else if eq_type_chirho(*left_chirho, other_right_chirho)
                    && eq_type_chirho(*right_chirho, other_left_chirho)
                {
                    Some((irred_chirho.clone(), SwapFlagChirho::IsSwappedChirho))
                } else {
                    None
                }
            })
            .collect()
    }

    /// `addInertQCI` once the constraint is known to be new.
    pub fn add_qci_chirho(&mut self, level_chirho: TcLevelChirho, instance_chirho: QcInstChirho) {
        let body_chirho = instance_chirho.qci_body_chirho;
        if !is_class_pred_chirho(body_chirho) || is_eq_class_pred_chirho(body_chirho) {
            self.inert_given_eq_lvl_chirho = level_chirho;
            self.inert_given_eqs_chirho = true;
        }
        Rc::make_mut(&mut self.inert_qcis_chirho).insert(0, instance_chirho);
    }

    /// `updGivenEqs`.
    fn upd_given_eqs_chirho(
        &mut self,
        level_chirho: TcLevelChirho,
        evidence_chirho: &CtEvidenceChirho,
        sides_chirho: Option<(CanEqLhsChirho, TypeChirho)>,
    ) {
        if !evidence_chirho.is_given_chirho() {
            return;
        }
        self.inert_given_eqs_chirho = true;
        if !sides_chirho.is_some_and(|(lhs_chirho, rhs_chirho)| {
            is_let_bound_skolem_chirho(level_chirho, lhs_chirho, rhs_chirho)
        }) {
            self.inert_given_eq_lvl_chirho = level_chirho;
        }
    }

    /// `removeInertCt`.
    pub fn remove_ct_chirho(&mut self, ct_chirho: &CtChirho) {
        match ct_chirho {
            CtChirho::CDictCanChirho(dict_chirho) => self.del_dict_chirho(dict_chirho),
            CtChirho::CEqCanChirho(eq_chirho) => self.del_eq_chirho(eq_chirho),
            CtChirho::CIrredCanChirho(irred_chirho) => self.del_irred_chirho(irred_chirho),
            CtChirho::CQuantCanChirho(_) | CtChirho::CNonCanonicalChirho(_) => {
                unreachable!("not among the constraints that are removed: {ct_chirho:?}")
            }
        }
    }

    /// `not . noGivenNewtypeReprEqs`: whether a given `Coercible` or `~R#` constraint is
    /// about the newtype on both sides.
    pub fn given_newtype_repr_eq_chirho(&self, con_chirho: TyConChirho) -> bool {
        let headed_chirho = |left_chirho, right_chirho| {
            [left_chirho, right_chirho].into_iter().all(|side_chirho| {
                tc_split_ty_con_app_maybe_chirho(side_chirho)
                    .is_some_and(|(head_chirho, _)| head_chirho == con_chirho)
            })
        };
        let irred_chirho = self.inert_irreds_chirho.iter().any(|irred_chirho| {
            matches!(
                classify_pred_type_chirho(irred_chirho.ir_ev_chirho.pred_chirho()),
                PredChirho::EqPredChirho(EqRelChirho::ReprEqChirho, left_chirho, right_chirho) if headed_chirho(left_chirho, right_chirho)
            )
        });
        irred_chirho
            || self.inert_qcis_chirho.iter().any(|instance_chirho| {
                instance_chirho.qci_ev_chirho.is_given_chirho()
                    && matches!(
                        classify_pred_type_chirho(instance_chirho.qci_body_chirho),
                        PredChirho::ClassPredChirho(class_chirho, &[_, left_chirho, right_chirho])
                            if class_chirho.class_ty_con_chirho().has_key_chirho(TyConKeyChirho::CoercibleKeyChirho)
                                && headed_chirho(left_chirho, right_chirho)
                    )
            })
    }
}

/// `isLetBoundSkolemCt`: a given equality that only gives one of its implication's own
/// skolems a type, which nobody outside can see.
fn is_let_bound_skolem_chirho(
    level_chirho: TcLevelChirho,
    lhs_chirho: CanEqLhsChirho,
    rhs_chirho: TypeChirho,
) -> bool {
    match lhs_chirho {
        CanEqLhsChirho::TyVarLhsChirho(var_chirho) => {
            !is_outer_ty_var_chirho(level_chirho, var_chirho)
        }
        CanEqLhsChirho::TyFamLhsChirho(..) => get_ty_var_maybe_chirho(rhs_chirho)
            .is_some_and(|var_chirho| !is_outer_ty_var_chirho(level_chirho, var_chirho)),
    }
}

/// `isOuterTyVar`.
fn is_outer_ty_var_chirho(level_chirho: TcLevelChirho, var_chirho: TyVarChirho) -> bool {
    level_chirho.strictly_deeper_than_chirho(var_chirho.level_chirho())
}

impl InertSetChirho {
    /// `emptyInertSet`.
    pub fn new_chirho(given_eq_level_chirho: TcLevelChirho) -> Self {
        let inert_cans_chirho = InertCansChirho::new_chirho(given_eq_level_chirho);
        Self {
            inert_givens_chirho: inert_cans_chirho.clone(),
            inert_cans_chirho,
            inert_cycle_breakers_chirho: vec![Rc::default()],
            inert_famapp_cache_chirho: FunEqMapChirho::default(),
            inert_solved_dicts_chirho: DictMapChirho::default(),
            inert_safehask_chirho: DictMapChirho::default(),
        }
    }

    /// `lookupSolvedDict`.
    pub fn lookup_solved_dict_chirho(
        &self,
        class_chirho: ClassChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<&CtEvidenceChirho> {
        self.inert_solved_dicts_chirho
            .get_dict_chirho(class_chirho, args_chirho)
            .map(|dict_chirho| &dict_chirho.di_ev_chirho)
    }

    /// `addCycleBreakerBindings`.
    pub fn add_cycle_breakers_chirho(&mut self, pairs_chirho: Vec<(TyVarChirho, TypeChirho)>) {
        if let Some(own_chirho) = self.inert_cycle_breakers_chirho.last_mut() {
            Rc::make_mut(own_chirho).extend(pairs_chirho);
        }
    }

    /// `lookupCycleBreakerVar`: what a cycle breaker stands for.
    pub fn lookup_cycle_breaker_chirho(&self, var_chirho: TyVarChirho) -> TypeChirho {
        self.inert_cycle_breakers_chirho
            .iter()
            .rev()
            .flat_map(|pairs_chirho| pairs_chirho.iter())
            .find(|(breaker_chirho, _)| *breaker_chirho == var_chirho)
            .expect("a cycle breaker is bound where it was made")
            .1
    }

    /// `updateInertsWith`: what stays of a nested run.
    pub fn absorb_chirho(&mut self, nested_chirho: Self) {
        self.inert_solved_dicts_chirho = nested_chirho.inert_solved_dicts_chirho;
        self.inert_safehask_chirho = nested_chirho.inert_safehask_chirho;
    }
}

/// `prohibitedSuperClassSolve`: whether solving the superclass of an instance's own class
/// with this given could make the dictionary its own superclass.
pub fn prohibited_super_class_solve_chirho(
    given_chirho: &CtLocChirho,
    wanted_chirho: &CtLocChirho,
) -> bool {
    matches!(
        &*given_chirho.ctl_origin_chirho,
        CtOriginChirho::GivenSCOriginChirho(_, _, true)
    ) && matches!(
        &*wanted_chirho.ctl_origin_chirho,
        CtOriginChirho::ScOriginChirho(_, true)
    )
}

/// `InteractResult`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InteractResultChirho {
    KeepInertChirho,
    KeepWorkChirho,
}

/// `solveOneFromTheOther`: which of two constraints of the same type solves the other.
pub fn solve_one_from_the_other_chirho(
    inert_chirho: &CtChirho,
    work_chirho: &CtChirho,
) -> InteractResultChirho {
    let (inert_ev_chirho, work_ev_chirho) = (
        inert_chirho.evidence_chirho(),
        work_chirho.evidence_chirho(),
    );
    let (inert_loc_chirho, work_loc_chirho) =
        (inert_ev_chirho.loc_chirho(), work_ev_chirho.loc_chirho());
    let better_chirho =
        |inert_is_chirho: bool, work_is_chirho: bool| match (inert_is_chirho, work_is_chirho) {
            (true, false) => Some(InteractResultChirho::KeepInertChirho),
            (false, true) => Some(InteractResultChirho::KeepWorkChirho),
            _ => None,
        };
    match (
        inert_ev_chirho.flavour_chirho(),
        work_ev_chirho.flavour_chirho(),
    ) {
        (_, CtFlavourChirho::WantedChirho)
            if prohibited_super_class_solve_chirho(inert_loc_chirho, work_loc_chirho) =>
        {
            InteractResultChirho::KeepWorkChirho
        }
        (CtFlavourChirho::GivenChirho, CtFlavourChirho::WantedChirho) => {
            InteractResultChirho::KeepInertChirho
        }
        (CtFlavourChirho::WantedChirho, CtFlavourChirho::WantedChirho) => {
            better_chirho(
                !inert_chirho.is_pending_sc_dict_chirho(),
                !work_chirho.is_pending_sc_dict_chirho(),
            )
            .or_else(|| {
                better_chirho(
                    inert_ev_chirho.rewriters_chirho().is_empty_chirho(),
                    work_ev_chirho.rewriters_chirho().is_empty_chirho(),
                )
            })
            .or_else(|| {
                better_chirho(
                    !inert_ev_chirho
                        .origin_chirho()
                        .is_wanted_superclass_chirho(),
                    !work_ev_chirho.origin_chirho().is_wanted_superclass_chirho(),
                )
            })
            .unwrap_or_else(|| {
                // The one that comes first in the program.
                if span_key_chirho(inert_loc_chirho) < span_key_chirho(work_loc_chirho) {
                    InteractResultChirho::KeepInertChirho
                } else {
                    InteractResultChirho::KeepWorkChirho
                }
            })
        }
        (CtFlavourChirho::WantedChirho, CtFlavourChirho::GivenChirho) => {
            if prohibited_super_class_solve_chirho(work_loc_chirho, inert_loc_chirho) {
                InteractResultChirho::KeepInertChirho
            } else {
                InteractResultChirho::KeepWorkChirho
            }
        }
        (CtFlavourChirho::GivenChirho, CtFlavourChirho::GivenChirho) => {
            solve_given_from_given_chirho(inert_ev_chirho, work_ev_chirho)
        }
    }
}

/// Where a location is, for comparing.
fn span_key_chirho(loc_chirho: &CtLocChirho) -> (FileIdChirho, ByteOffsetChirho, ByteOffsetChirho) {
    let span_chirho = loc_chirho.span_chirho();
    (
        span_chirho.file_id_chirho(),
        span_chirho.start_chirho(),
        span_chirho.end_chirho(),
    )
}

fn solve_given_from_given_chirho(
    inert_chirho: &CtEvidenceChirho,
    work_chirho: &CtEvidenceChirho,
) -> InteractResultChirho {
    let (inert_level_chirho, work_level_chirho) = (
        inert_chirho.loc_chirho().level_chirho(),
        work_chirho.loc_chirho().level_chirho(),
    );
    let keep_work_chirho = if inert_level_chirho.same_depth_as_chirho(work_level_chirho) {
        match (
            &**inert_chirho.origin_chirho(),
            &**work_chirho.origin_chirho(),
        ) {
            (
                CtOriginChirho::GivenSCOriginChirho(_, inert_depth_chirho, inert_blocked_chirho),
                CtOriginChirho::GivenSCOriginChirho(_, work_depth_chirho, work_blocked_chirho),
            ) => {
                if inert_blocked_chirho == work_blocked_chirho {
                    work_depth_chirho < inert_depth_chirho
                } else {
                    *inert_blocked_chirho
                }
            }
            (CtOriginChirho::GivenSCOriginChirho(..), _) => true,
            _ => false,
        }
    } else {
        // The inner binding of an implicit parameter, the outer one of all else.
        work_level_chirho.strictly_deeper_than_chirho(inert_level_chirho)
            == could_be_ip_like_chirho(inert_chirho.pred_chirho())
    };
    if keep_work_chirho {
        InteractResultChirho::KeepWorkChirho
    } else {
        InteractResultChirho::KeepInertChirho
    }
}
