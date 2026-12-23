// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Evidence: the terms that solving makes. `compiler/GHC/Tc/Types/Evidence.hs`, with a small
//! language of its own where GHC uses its intermediate language.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{SymbolChirho, new_unique_chirho};
use num_bigint::BigInt;

use super::coercion_chirho::CoercionChirho;
use crate::checker_chirho::monad_chirho::TcMessageChirho;
use crate::checker_chirho::things_chirho::{
    ClassChirho, IdChirho, TyConChirho, get_class_pred_tys_maybe_chirho, imm_super_classes_chirho,
};
use crate::checker_chirho::types_chirho::{PredTypeChirho, ScaledChirho, TyVarChirho, TypeChirho};

/// `EvVar`: a dictionary, or the variable of an equality.
pub type EvVarChirho = IdChirho;

/// A set of term variables.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct IdSetChirho(BTreeSet<u32>);

impl IdSetChirho {
    pub fn contains_chirho(&self, id_chirho: IdChirho) -> bool {
        self.0.contains(&id_chirho.unique_chirho())
    }

    pub fn insert_chirho(&mut self, id_chirho: IdChirho) -> bool {
        self.0.insert(id_chirho.unique_chirho())
    }

    pub fn remove_chirho(&mut self, id_chirho: IdChirho) {
        self.0.remove(&id_chirho.unique_chirho());
    }

    pub fn union_chirho(&mut self, other_chirho: &Self) {
        self.0.extend(&other_chirho.0);
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.0.is_empty()
    }

    pub(in crate::checker_chirho) fn insert_unique_chirho(&mut self, unique_chirho: u32) -> bool {
        self.0.insert(unique_chirho)
    }

    /// The uniques of its variables.
    pub fn uniques_chirho(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().copied()
    }

    pub fn len_chirho(&self) -> usize {
        self.0.len()
    }
}

impl Extend<IdChirho> for IdSetChirho {
    fn extend<T: IntoIterator<Item = IdChirho>>(&mut self, ids_chirho: T) {
        self.0
            .extend(ids_chirho.into_iter().map(IdChirho::unique_chirho));
    }
}

/// `EvExpr`: a term over dictionaries.
#[derive(Clone, Debug)]
pub enum EvExprChirho {
    VarChirho(IdChirho),
    LitChirho(EvLitChirho),
    AppChirho(Rc<EvExprChirho>, Rc<EvExprChirho>),
    TyAppChirho(Rc<EvExprChirho>, TypeChirho),
    LamChirho(IdChirho, Rc<EvExprChirho>),
    TyLamChirho(TyVarChirho, Rc<EvExprChirho>),
    /// The evidence of an equality where a dictionary for `~` or `~~` holds one.
    CoercionChirho(CoercionChirho),
    CastChirho(Rc<EvExprChirho>, CoercionChirho),
    /// `evDelayedError`: a term of the type that throws the message as a type error.
    DelayedErrorChirho(TypeChirho, Rc<TcMessageChirho>),
    /// `unsatisfiableEvExpr`: evidence for anything from that of a given `Unsatisfiable`: that
    /// evidence, its message, and the constraint. It is `unsatisfiable` at a `DictBox`, the
    /// contents of which are applied to `(# #)`.
    UnsatisfiableChirho(IdChirho, TypeChirho, PredTypeChirho),
}

/// The literals of evidence.
#[derive(Clone, Debug)]
pub enum EvLitChirho {
    NaturalLitChirho(Rc<BigInt>),
    /// A `String`, as code points.
    StringLitChirho(Rc<[u32]>),
    CharLitChirho(u32),
    IntLitChirho(i64),
    WordLitChirho(u64),
    /// A `SrcLoc` of `GHC.Stack.Types`: the module, the file, the lines and the columns, all
    /// read off the span.
    SrcLocLitChirho(SpanChirho),
}

impl EvExprChirho {
    /// `mkTyApps` and `mkApps`.
    #[must_use]
    pub fn apply_chirho(
        self,
        types_chirho: &[TypeChirho],
        arguments_chirho: impl IntoIterator<Item = Self>,
    ) -> Self {
        let typed_chirho = types_chirho.iter().fold(self, |term_chirho, ty_chirho| {
            Self::TyAppChirho(Rc::new(term_chirho), *ty_chirho)
        });
        arguments_chirho
            .into_iter()
            .fold(typed_chirho, |term_chirho, argument_chirho| {
                Self::AppChirho(Rc::new(term_chirho), Rc::new(argument_chirho))
            })
    }

    /// `evDFunAppE`, `evSelector`.
    pub fn id_app_chirho(
        id_chirho: IdChirho,
        types_chirho: &[TypeChirho],
        arguments_chirho: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::VarChirho(id_chirho).apply_chirho(types_chirho, arguments_chirho)
    }

    /// `evDictAppE`: the dictionary of the class with these parts.
    pub fn dict_app_chirho(
        class_chirho: ClassChirho,
        types_chirho: &[TypeChirho],
        arguments_chirho: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::id_app_chirho(
            class_chirho.class_data_con_chirho().wrap_id_chirho(),
            types_chirho,
            arguments_chirho,
        )
    }

    /// `evCastE`.
    #[must_use]
    pub fn cast_chirho(self, co_chirho: &CoercionChirho) -> Self {
        if co_chirho.is_refl_chirho() {
            self
        } else {
            Self::CastChirho(Rc::new(self), co_chirho.clone())
        }
    }

    /// `evWrapIPE`: the value of an implicit parameter as its dictionary.
    #[must_use]
    pub fn wrap_ip_chirho(self, pred_chirho: PredTypeChirho) -> Self {
        match get_class_pred_tys_maybe_chirho(pred_chirho) {
            Some((class_chirho, types_chirho)) => {
                Self::dict_app_chirho(class_chirho, types_chirho, [self])
            }
            None => self,
        }
    }

    /// `evUnwrapIPE`: the value of an implicit parameter out of its dictionary.
    #[must_use]
    pub fn unwrap_ip_chirho(self, pred_chirho: PredTypeChirho) -> Self {
        let selector_chirho = get_class_pred_tys_maybe_chirho(pred_chirho).and_then(
            |(class_chirho, types_chirho)| {
                class_chirho
                    .class_all_sel_ids_chirho()
                    .next()
                    .map(|id_chirho| (id_chirho, types_chirho))
            },
        );
        match selector_chirho {
            Some((id_chirho, types_chirho)) => Self::id_app_chirho(id_chirho, types_chirho, [self]),
            None => self,
        }
    }

    /// `evExprCoercion_maybe`.
    pub fn coercion_maybe_chirho(&self) -> Option<CoercionChirho> {
        match self {
            Self::VarChirho(var_chirho) => Some(CoercionChirho::co_var_chirho(*var_chirho)),
            Self::CoercionChirho(co_chirho) => Some(co_chirho.clone()),
            Self::CastChirho(term_chirho, co_chirho) => term_chirho
                .coercion_maybe_chirho()
                .map(|own_chirho| own_chirho.and_chirho(co_chirho)),
            _ => None,
        }
    }

    /// `nestedEvIdsOfTerm`, into the set: the variables that are not top-level ones.
    fn add_needed_chirho(&self, needed_chirho: &mut IdSetChirho) {
        match self {
            Self::VarChirho(id_chirho) => {
                if !id_chirho.name_chirho().is_external_chirho() {
                    needed_chirho.insert_chirho(*id_chirho);
                }
            }
            Self::LitChirho(_) | Self::DelayedErrorChirho(..) => {}
            Self::UnsatisfiableChirho(given_chirho, ..) => {
                needed_chirho.insert_chirho(*given_chirho);
            }
            Self::AppChirho(function_chirho, argument_chirho) => {
                function_chirho.add_needed_chirho(needed_chirho);
                argument_chirho.add_needed_chirho(needed_chirho);
            }
            Self::TyAppChirho(term_chirho, _) | Self::TyLamChirho(_, term_chirho) => {
                term_chirho.add_needed_chirho(needed_chirho)
            }
            Self::LamChirho(var_chirho, body_chirho) => {
                let mut inner_chirho = IdSetChirho::default();
                body_chirho.add_needed_chirho(&mut inner_chirho);
                inner_chirho.remove_chirho(*var_chirho);
                needed_chirho.union_chirho(&inner_chirho);
            }
            Self::CoercionChirho(co_chirho) => {
                needed_chirho.extend(co_chirho.co_vars_chirho().iter().copied())
            }
            Self::CastChirho(term_chirho, co_chirho) => {
                term_chirho.add_needed_chirho(needed_chirho);
                needed_chirho.extend(co_chirho.co_vars_chirho().iter().copied());
            }
        }
    }
}

/// `EvTerm`.
#[derive(Clone, Debug)]
pub enum EvTermChirho {
    EvExprChirho(EvExprChirho),
    /// A `Typeable` dictionary for the type.
    EvTypeableChirho(TypeChirho, Rc<EvTypeableChirho>),
    /// The dictionary function of a quantified constraint.
    EvFunChirho(Rc<EvFunChirho>),
}

/// The parts of `EvFun`.
#[derive(Clone, Debug)]
pub struct EvFunChirho {
    pub et_tvs_chirho: Vec<TyVarChirho>,
    pub et_given_chirho: Vec<EvVarChirho>,
    pub et_binds_chirho: TcEvBindsChirho,
    pub et_body_chirho: EvVarChirho,
}

/// `EvTypeable`.
#[derive(Clone, Debug)]
pub enum EvTypeableChirho {
    /// The constructor, and the evidence for the kinds it is instantiated at.
    EvTypeableTyConChirho(TyConChirho, Vec<EvTermChirho>),
    EvTypeableTyAppChirho(EvTermChirho, EvTermChirho),
    /// The multiplicity, the argument and the result of a function type.
    EvTypeableTrFunChirho(EvTermChirho, EvTermChirho, EvTermChirho),
    EvTypeableTyLitChirho(EvTermChirho),
}

/// `EvCallStack`.
#[derive(Clone, Debug)]
pub enum EvCallStackChirho {
    EvCsEmptyChirho,
    /// The function's name, the place of the call, and the rest of the stack.
    EvCsPushCallChirho(SymbolChirho, SpanChirho, EvExprChirho),
}

impl From<EvExprChirho> for EvTermChirho {
    fn from(term_chirho: EvExprChirho) -> Self {
        Self::EvExprChirho(term_chirho)
    }
}

impl EvTermChirho {
    /// `evCoercion`.
    pub fn coercion_chirho(co_chirho: CoercionChirho) -> Self {
        Self::EvExprChirho(EvExprChirho::CoercionChirho(co_chirho))
    }

    /// `evCast`.
    pub fn cast_chirho(term_chirho: EvExprChirho, co_chirho: &CoercionChirho) -> Self {
        Self::EvExprChirho(term_chirho.cast_chirho(co_chirho))
    }

    /// `evTermCoercion_maybe`.
    pub fn coercion_maybe_chirho(&self) -> Option<CoercionChirho> {
        match self {
            Self::EvExprChirho(term_chirho) => term_chirho.coercion_maybe_chirho(),
            _ => None,
        }
    }

    /// `evTermCoercion`: the evidence of an equality.
    ///
    /// # Panics
    /// When the term is for something else.
    pub fn to_coercion_chirho(&self) -> CoercionChirho {
        self.coercion_maybe_chirho()
            .expect("evidence of an equality")
    }

    /// `nestedEvIdsOfTerm`, into the set.
    pub fn add_needed_chirho(&self, needed_chirho: &mut IdSetChirho) {
        match self {
            Self::EvExprChirho(term_chirho) => term_chirho.add_needed_chirho(needed_chirho),
            Self::EvTypeableChirho(_, evidence_chirho) => match &**evidence_chirho {
                EvTypeableChirho::EvTypeableTyConChirho(_, kinds_chirho) => {
                    kinds_chirho
                        .iter()
                        .for_each(|term_chirho| term_chirho.add_needed_chirho(needed_chirho));
                }
                EvTypeableChirho::EvTypeableTyAppChirho(function_chirho, argument_chirho) => {
                    function_chirho.add_needed_chirho(needed_chirho);
                    argument_chirho.add_needed_chirho(needed_chirho);
                }
                EvTypeableChirho::EvTypeableTrFunChirho(
                    mult_chirho,
                    argument_chirho,
                    result_chirho,
                ) => {
                    mult_chirho.add_needed_chirho(needed_chirho);
                    argument_chirho.add_needed_chirho(needed_chirho);
                    result_chirho.add_needed_chirho(needed_chirho);
                }
                EvTypeableChirho::EvTypeableTyLitChirho(term_chirho) => {
                    term_chirho.add_needed_chirho(needed_chirho)
                }
            },
            // The bindings of an unfinished function are counted where they are made.
            Self::EvFunChirho(function_chirho) => {
                if let TcEvBindsChirho::EvBindsChirho(binds_chirho) =
                    &function_chirho.et_binds_chirho
                {
                    let mut inner_chirho = IdSetChirho::default();
                    inner_chirho.insert_chirho(function_chirho.et_body_chirho);
                    binds_chirho.iter().for_each(|bind_chirho| {
                        bind_chirho
                            .eb_rhs_chirho
                            .add_needed_chirho(&mut inner_chirho)
                    });
                    for var_chirho in function_chirho.et_given_chirho.iter().chain(
                        binds_chirho
                            .iter()
                            .map(|bind_chirho| &bind_chirho.eb_lhs_chirho),
                    ) {
                        inner_chirho.remove_chirho(*var_chirho);
                    }
                    needed_chirho.union_chirho(&inner_chirho);
                }
            }
        }
    }
}

/// `mkEvScSelectors`: each superclass with the function that selects it.
pub fn ev_sc_selectors_chirho(
    class_chirho: ClassChirho,
    types_chirho: &[TypeChirho],
) -> Vec<(PredTypeChirho, EvExprChirho)> {
    imm_super_classes_chirho(class_chirho, types_chirho)
        .into_iter()
        .zip(class_chirho.class_sc_sel_ids_chirho())
        .map(|(pred_chirho, selector_chirho)| {
            (
                pred_chirho,
                EvExprChirho::id_app_chirho(*selector_chirho, types_chirho, []),
            )
        })
        .collect()
}

/// `EvBindInfo`: whether the binding is for a given, or for a wanted and then whether its
/// evidence was the only choice (`CanonicalEvidence`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EvBindInfoChirho {
    EvBindGivenChirho,
    EvBindWantedChirho { ebi_canonical_chirho: bool },
}

/// `EvBind`.
#[derive(Clone, Debug)]
pub struct EvBindChirho {
    pub eb_lhs_chirho: EvVarChirho,
    pub eb_rhs_chirho: EvTermChirho,
    pub eb_info_chirho: EvBindInfoChirho,
}

impl EvBindChirho {
    /// `mkWantedEvBind`.
    pub fn wanted_chirho(
        eb_lhs_chirho: EvVarChirho,
        ebi_canonical_chirho: bool,
        eb_rhs_chirho: EvTermChirho,
    ) -> Self {
        Self {
            eb_lhs_chirho,
            eb_rhs_chirho,
            eb_info_chirho: EvBindInfoChirho::EvBindWantedChirho {
                ebi_canonical_chirho,
            },
        }
    }

    /// `mkGivenEvBind`.
    pub fn given_chirho(eb_lhs_chirho: EvVarChirho, eb_rhs_chirho: EvTermChirho) -> Self {
        Self {
            eb_lhs_chirho,
            eb_rhs_chirho,
            eb_info_chirho: EvBindInfoChirho::EvBindGivenChirho,
        }
    }
}

/// `EvBindMap`: bindings in the order they were made, found by their variables.
#[derive(Clone, Debug, Default)]
pub struct EvBindMapChirho {
    binds_chirho: BTreeMap<u32, EvBindChirho>,
    places_chirho: HashMap<u32, u32>,
    next_chirho: u32,
}

impl EvBindMapChirho {
    /// `extendEvBinds`.
    pub fn insert_chirho(&mut self, bind_chirho: EvBindChirho) {
        let place_chirho = self.next_chirho;
        self.next_chirho += 1;
        if let Some(old_chirho) = self
            .places_chirho
            .insert(bind_chirho.eb_lhs_chirho.unique_chirho(), place_chirho)
        {
            self.binds_chirho.remove(&old_chirho);
        }
        self.binds_chirho.insert(place_chirho, bind_chirho);
    }

    /// `lookupEvBind`.
    pub fn get_chirho(&self, var_chirho: EvVarChirho) -> Option<&EvBindChirho> {
        self.binds_chirho
            .get(self.places_chirho.get(&var_chirho.unique_chirho())?)
    }

    /// The binding of the variable with this unique.
    pub fn get_unique_chirho(&self, unique_chirho: u32) -> Option<&EvBindChirho> {
        self.binds_chirho
            .get(self.places_chirho.get(&unique_chirho)?)
    }

    pub fn contains_chirho(&self, var_chirho: EvVarChirho) -> bool {
        self.places_chirho.contains_key(&var_chirho.unique_chirho())
    }

    /// `evBindMapBinds`.
    pub fn iter_chirho(&self) -> impl Iterator<Item = &EvBindChirho> {
        self.binds_chirho.values()
    }

    /// `isEmptyEvBindMap`.
    pub fn is_empty_chirho(&self) -> bool {
        self.binds_chirho.is_empty()
    }

    /// `filterEvBindMap`.
    pub fn retain_chirho(&mut self, mut keep_chirho: impl FnMut(&EvBindChirho) -> bool) {
        let places_chirho = &mut self.places_chirho;
        self.binds_chirho.retain(|_, bind_chirho| {
            let kept_chirho = keep_chirho(bind_chirho);
            if !kept_chirho {
                places_chirho.remove(&bind_chirho.eb_lhs_chirho.unique_chirho());
            }
            kept_chirho
        });
    }

    /// `varSetMinusEvBindMap`: takes the bound variables out of the set.
    pub fn remove_bound_chirho(&self, vars_chirho: &mut IdSetChirho) {
        vars_chirho
            .0
            .retain(|unique_chirho| !self.places_chirho.contains_key(unique_chirho));
    }

    /// `evBindMapToVarSet`: whether any of the variables is bound here.
    pub fn binds_any_chirho(&self, vars_chirho: &IdSetChirho) -> bool {
        vars_chirho
            .0
            .iter()
            .any(|unique_chirho| self.places_chirho.contains_key(unique_chirho))
    }
}

/// `EvBindsVar`: where the evidence of an implication gathers while it is solved.
#[derive(Clone, Debug)]
pub struct EvBindsVarChirho(Rc<EvBindsVarDataChirho>);

#[derive(Debug)]
struct EvBindsVarDataChirho {
    ebv_uniq_chirho: u32,
    /// `None` where only equalities may be solved (`CoEvBindsVar`): in types.
    ebv_binds_chirho: Option<RefCell<EvBindMapChirho>>,
    /// The equalities solved with givens of the implication in scope.
    ebv_tcvs_chirho: RefCell<Vec<CoercionChirho>>,
}

impl EvBindsVarChirho {
    /// `newTcEvBinds`.
    pub fn new_chirho() -> Self {
        Self::make_chirho(Some(RefCell::default()))
    }

    /// `newNoTcEvBinds`.
    pub fn new_co_chirho() -> Self {
        Self::make_chirho(None)
    }

    fn make_chirho(ebv_binds_chirho: Option<RefCell<EvBindMapChirho>>) -> Self {
        let ebv_tcvs_chirho = RefCell::default();
        Self(Rc::new(EvBindsVarDataChirho {
            ebv_uniq_chirho: new_unique_chirho(),
            ebv_binds_chirho,
            ebv_tcvs_chirho,
        }))
    }

    /// `cloneEvBindsVar`: another place, empty, of the same sort.
    #[must_use]
    pub fn fresh_chirho(&self) -> Self {
        Self::make_chirho(self.0.ebv_binds_chirho.as_ref().map(|_| RefCell::default()))
    }

    pub fn unique_chirho(&self) -> u32 {
        self.0.ebv_uniq_chirho
    }

    /// `isCoEvBindsVar`.
    pub fn is_co_chirho(&self) -> bool {
        self.0.ebv_binds_chirho.is_none()
    }

    /// `getTcEvBindsMap`: what is bound now.
    pub fn with_binds_chirho<T>(&self, use_chirho: impl FnOnce(&EvBindMapChirho) -> T) -> T {
        match &self.0.ebv_binds_chirho {
            Some(binds_chirho) => use_chirho(&binds_chirho.borrow()),
            None => use_chirho(&EvBindMapChirho::default()),
        }
    }

    /// `setTcEvBindsMap` with a change of what is bound.
    ///
    /// # Panics
    /// Where only equalities may be solved.
    pub fn change_binds_chirho<T>(
        &self,
        change_chirho: impl FnOnce(&mut EvBindMapChirho) -> T,
    ) -> T {
        let binds_chirho = self
            .0
            .ebv_binds_chirho
            .as_ref()
            .expect("a place for dictionaries");
        change_chirho(&mut binds_chirho.borrow_mut())
    }

    /// `addTcEvBind`.
    pub fn add_bind_chirho(&self, bind_chirho: EvBindChirho) {
        self.change_binds_chirho(|binds_chirho| binds_chirho.insert_chirho(bind_chirho));
    }

    /// `getTcEvTyCoVars`.
    pub fn co_uses_chirho(&self) -> Vec<CoercionChirho> {
        self.0.ebv_tcvs_chirho.borrow().clone()
    }

    /// `updTcEvBinds`: also what another place holds.
    pub fn absorb_chirho(&self, other_chirho: &Self) {
        self.0
            .ebv_tcvs_chirho
            .borrow_mut()
            .extend(other_chirho.0.ebv_tcvs_chirho.borrow().iter().cloned());
        if let Some(binds_chirho) = &other_chirho.0.ebv_binds_chirho {
            for bind_chirho in binds_chirho.borrow().iter_chirho() {
                self.add_bind_chirho(bind_chirho.clone());
            }
        }
    }

    pub fn add_co_use_chirho(&self, co_chirho: CoercionChirho) {
        self.0.ebv_tcvs_chirho.borrow_mut().push(co_chirho);
    }

    /// Restores what [`Self::co_uses_chirho`] told and the bindings, after a trial.
    pub fn restore_chirho(&self, binds_chirho: EvBindMapChirho, uses_chirho: Vec<CoercionChirho>) {
        if let Some(own_chirho) = &self.0.ebv_binds_chirho {
            *own_chirho.borrow_mut() = binds_chirho;
        }
        *self.0.ebv_tcvs_chirho.borrow_mut() = uses_chirho;
    }
}

/// `TcEvBinds`.
#[derive(Clone, Debug)]
pub enum TcEvBindsChirho {
    /// Still being made.
    TcEvBindsChirho(EvBindsVarChirho),
    EvBindsChirho(Rc<Vec<EvBindChirho>>),
}

impl TcEvBindsChirho {
    /// `emptyTcEvBinds`.
    pub fn empty_chirho() -> Self {
        Self::EvBindsChirho(Rc::default())
    }
}

/// `HsWrapper`: what goes around an expression.
#[derive(Clone, Debug, Default)]
pub enum HsWrapperChirho {
    #[default]
    WpHoleChirho,
    /// `outer (inner e)`.
    WpComposeChirho(Rc<HsWrapperChirho>, Rc<HsWrapperChirho>),
    /// `\x : argument. result (e (argument_wrapper x))`.
    WpFunChirho(Rc<HsWrapperChirho>, Rc<HsWrapperChirho>, ScaledChirho),
    WpCastChirho(CoercionChirho),
    WpEvLamChirho(EvVarChirho),
    WpEvAppChirho(EvTermChirho),
    WpTyLamChirho(TyVarChirho),
    WpTyAppChirho(TypeChirho),
    WpLetChirho(TcEvBindsChirho),
}

impl HsWrapperChirho {
    /// `isIdHsWrapper`.
    pub fn is_id_chirho(&self) -> bool {
        matches!(self, Self::WpHoleChirho)
    }

    /// `<.>`: this one around the other.
    #[must_use]
    pub fn after_chirho(self, inner_chirho: Self) -> Self {
        match (self, inner_chirho) {
            (Self::WpHoleChirho, wrap_chirho) | (wrap_chirho, Self::WpHoleChirho) => wrap_chirho,
            (Self::WpCastChirho(outer_chirho), Self::WpCastChirho(inner_chirho)) => {
                Self::WpCastChirho(outer_chirho.and_chirho(&inner_chirho))
            }
            (outer_chirho, inner_chirho) => {
                Self::WpComposeChirho(Rc::new(outer_chirho), Rc::new(inner_chirho))
            }
        }
    }

    /// `mkWpFun`.
    pub fn fun_chirho(argument_chirho: Self, result_chirho: Self, ty_chirho: ScaledChirho) -> Self {
        match (argument_chirho, result_chirho) {
            (Self::WpHoleChirho, Self::WpHoleChirho) => Self::WpHoleChirho,
            (Self::WpHoleChirho, Self::WpCastChirho(co_chirho))
            | (Self::WpCastChirho(co_chirho), Self::WpHoleChirho) => Self::WpCastChirho(co_chirho),
            (Self::WpCastChirho(left_chirho), Self::WpCastChirho(right_chirho)) => {
                Self::WpCastChirho(left_chirho.and_chirho(&right_chirho))
            }
            (argument_chirho, result_chirho) => {
                Self::WpFunChirho(Rc::new(argument_chirho), Rc::new(result_chirho), ty_chirho)
            }
        }
    }

    /// `mkWpEta`.
    pub fn eta_chirho(vars_chirho: &[IdChirho], body_chirho: Self) -> Self {
        vars_chirho
            .iter()
            .rev()
            .fold(body_chirho, |wrap_chirho, var_chirho| {
                Self::WpFunChirho(
                    Rc::default(),
                    Rc::new(wrap_chirho),
                    ScaledChirho::new_chirho(var_chirho.mult_chirho(), var_chirho.type_chirho()),
                )
            })
    }

    /// `mkWpCastN`, `mkWpCastR`.
    pub fn cast_chirho(co_chirho: CoercionChirho) -> Self {
        if co_chirho.is_refl_chirho() {
            Self::WpHoleChirho
        } else {
            Self::WpCastChirho(co_chirho)
        }
    }

    /// `mkWpTyApps`.
    pub fn ty_apps_chirho(types_chirho: &[TypeChirho]) -> Self {
        Self::apps_chirho(
            types_chirho
                .iter()
                .map(|ty_chirho| Self::WpTyAppChirho(*ty_chirho)),
        )
    }

    /// `mkWpEvApps`.
    pub fn ev_apps_chirho(terms_chirho: impl IntoIterator<Item = EvTermChirho>) -> Self {
        Self::apps_chirho(terms_chirho.into_iter().map(Self::WpEvAppChirho))
    }

    /// `mkWpEvVarApps`.
    pub fn ev_var_apps_chirho(vars_chirho: &[EvVarChirho]) -> Self {
        Self::ev_apps_chirho(
            vars_chirho
                .iter()
                .map(|var_chirho| EvExprChirho::VarChirho(*var_chirho).into()),
        )
    }

    fn apps_chirho(parts_chirho: impl Iterator<Item = Self>) -> Self {
        parts_chirho.fold(Self::WpHoleChirho, |wrap_chirho, part_chirho| {
            part_chirho.after_chirho(wrap_chirho)
        })
    }

    /// `mkWpTyLams`.
    pub fn ty_lams_chirho(vars_chirho: &[TyVarChirho]) -> Self {
        vars_chirho
            .iter()
            .rev()
            .fold(Self::WpHoleChirho, |wrap_chirho, var_chirho| {
                Self::WpTyLamChirho(*var_chirho).after_chirho(wrap_chirho)
            })
    }

    /// `mkWpEvLams`.
    pub fn ev_lams_chirho(vars_chirho: &[EvVarChirho]) -> Self {
        vars_chirho
            .iter()
            .rev()
            .fold(Self::WpHoleChirho, |wrap_chirho, var_chirho| {
                Self::WpEvLamChirho(*var_chirho).after_chirho(wrap_chirho)
            })
    }

    /// `mkWpLet`.
    pub fn let_binds_chirho(binds_chirho: TcEvBindsChirho) -> Self {
        match &binds_chirho {
            TcEvBindsChirho::EvBindsChirho(made_chirho) if made_chirho.is_empty() => {
                Self::WpHoleChirho
            }
            _ => Self::WpLetChirho(binds_chirho),
        }
    }
}
