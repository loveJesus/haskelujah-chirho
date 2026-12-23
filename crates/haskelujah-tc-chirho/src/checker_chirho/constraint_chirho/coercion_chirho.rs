// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Equality evidence without content. GHC's coercions say how two types are equal; ours say
//! only whether anything had to be shown (`Refl` or not) and which unsolved equalities and
//! which given ones it rests on. Three decisions of GHC's need that much: which wanteds are
//! reported (`RewriterSet`), which givens are unused, and where a deferred type error throws.
//! `Coercion` and `CoercionHole` of `compiler/GHC/Core/TyCo/Rep.hs`, `RewriterSet` of
//! `compiler/GHC/Tc/Types/Constraint.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::checker_chirho::things_chirho::IdChirho;
use crate::checker_chirho::types_chirho::PredTypeChirho;

/// `SwapFlag`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwapFlagChirho {
    NotSwappedChirho,
    IsSwappedChirho,
}

impl SwapFlagChirho {
    pub fn is_swapped_chirho(self) -> bool {
        self == Self::IsSwappedChirho
    }

    /// `flipSwap`.
    #[must_use]
    pub fn flip_chirho(self) -> Self {
        match self {
            Self::NotSwappedChirho => Self::IsSwappedChirho,
            Self::IsSwappedChirho => Self::NotSwappedChirho,
        }
    }

    /// `unSwap`: the two in the order of the original question.
    pub fn un_swap_chirho<T>(self, left_chirho: T, right_chirho: T) -> (T, T) {
        match self {
            Self::NotSwappedChirho => (left_chirho, right_chirho),
            Self::IsSwappedChirho => (right_chirho, left_chirho),
        }
    }
}

/// `CoercionHole`: a wanted equality's place for its evidence.
#[derive(Clone, Copy)]
pub struct CoercionHoleChirho {
    ch_co_var_chirho: IdChirho,
    ch_ref_chirho: &'static RefCell<Option<CoercionChirho>>,
}

impl CoercionHoleChirho {
    /// An empty hole for the variable, whose type is the equality.
    pub fn new_chirho(co_var_chirho: IdChirho) -> Self {
        Self {
            ch_co_var_chirho: co_var_chirho,
            ch_ref_chirho: Box::leak(Box::default()),
        }
    }

    /// `coHoleCoVar`.
    pub fn co_var_chirho(self) -> IdChirho {
        self.ch_co_var_chirho
    }

    pub fn unique_chirho(self) -> u32 {
        self.ch_co_var_chirho.unique_chirho()
    }

    pub fn pred_chirho(self) -> PredTypeChirho {
        self.ch_co_var_chirho.type_chirho()
    }

    /// `setCoHoleType`: the same place under another type.
    #[must_use]
    pub fn set_type_chirho(self, pred_chirho: PredTypeChirho) -> Self {
        Self {
            ch_co_var_chirho: self.ch_co_var_chirho.set_type_chirho(pred_chirho),
            ..self
        }
    }

    /// `unpackCoercionHole_maybe`.
    pub fn filled_chirho(self) -> Option<CoercionChirho> {
        self.ch_ref_chirho.borrow().clone()
    }

    /// `isFilledCoercionHole`.
    pub fn is_filled_chirho(self) -> bool {
        self.ch_ref_chirho.borrow().is_some()
    }

    /// `fillCoercionHole`.
    pub fn fill_chirho(self, co_chirho: CoercionChirho) {
        *self.ch_ref_chirho.borrow_mut() = Some(co_chirho);
    }
}

impl fmt::Debug for CoercionHoleChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f_chirho, "{{{:?}}}", self.ch_co_var_chirho)
    }
}

/// `RewriterSet`: the holes a constraint's rewriting used, in the order of their uniques.
#[derive(Clone, Default)]
pub struct RewriterSetChirho(Option<Rc<Vec<CoercionHoleChirho>>>);

impl RewriterSetChirho {
    /// `unitRewriterSet`.
    pub fn unit_chirho(hole_chirho: CoercionHoleChirho) -> Self {
        Self(Some(Rc::new(vec![hole_chirho])))
    }

    /// `isEmptyRewriterSet`.
    pub fn is_empty_chirho(&self) -> bool {
        self.0.is_none()
    }

    pub fn iter_chirho(&self) -> impl Iterator<Item = CoercionHoleChirho> + '_ {
        self.0
            .iter()
            .flat_map(|holes_chirho| holes_chirho.iter().copied())
    }

    pub fn contains_chirho(&self, hole_chirho: CoercionHoleChirho) -> bool {
        self.0.as_ref().is_some_and(|holes_chirho| {
            holes_chirho
                .binary_search_by_key(&hole_chirho.unique_chirho(), |own_chirho| {
                    own_chirho.unique_chirho()
                })
                .is_ok()
        })
    }

    /// `addRewriter`.
    pub fn insert_chirho(&mut self, hole_chirho: CoercionHoleChirho) {
        let holes_chirho = Rc::make_mut(self.0.get_or_insert_with(Rc::default));
        if let Err(place_chirho) = holes_chirho
            .binary_search_by_key(&hole_chirho.unique_chirho(), |own_chirho| {
                own_chirho.unique_chirho()
            })
        {
            holes_chirho.insert(place_chirho, hole_chirho);
        }
    }

    /// `unionRewriterSet`.
    #[must_use]
    pub fn union_chirho(&self, other_chirho: &Self) -> Self {
        let (Some(own_chirho), Some(others_chirho)) = (&self.0, &other_chirho.0) else {
            return if self.is_empty_chirho() {
                other_chirho.clone()
            } else {
                self.clone()
            };
        };
        if Rc::ptr_eq(own_chirho, others_chirho) {
            return self.clone();
        }
        let (mut large_chirho, small_chirho) = if own_chirho.len() >= others_chirho.len() {
            (self.clone(), other_chirho)
        } else {
            (other_chirho.clone(), self)
        };
        for hole_chirho in small_chirho.iter_chirho() {
            if !large_chirho.contains_chirho(hole_chirho) {
                large_chirho.insert_chirho(hole_chirho);
            }
        }
        large_chirho
    }
}

impl fmt::Debug for RewriterSetChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.debug_set().entries(self.iter_chirho()).finish()
    }
}

/// `Coercion`, as far as it is kept: nothing had to be shown, or what the proof rests on.
#[derive(Clone, Debug, Default)]
pub enum CoercionChirho {
    #[default]
    ReflChirho,
    UsesChirho(Rc<CoercionUsesChirho>),
}

/// What a proof that is not reflexivity uses. It may use nothing: an axiom, for instance.
#[derive(Clone, Debug, Default)]
pub struct CoercionUsesChirho {
    pub holes_chirho: RewriterSetChirho,
    /// Coercion variables, in the order of their uniques.
    pub co_vars_chirho: Vec<IdChirho>,
}

impl CoercionChirho {
    /// A proof by an axiom, a role or a known equality of the compiler's.
    pub fn axiom_chirho() -> Self {
        Self::UsesChirho(Rc::default())
    }

    /// `mkHoleCo`.
    pub fn hole_chirho(hole_chirho: CoercionHoleChirho) -> Self {
        let holes_chirho = RewriterSetChirho::unit_chirho(hole_chirho);
        Self::UsesChirho(Rc::new(CoercionUsesChirho {
            holes_chirho,
            co_vars_chirho: Vec::new(),
        }))
    }

    /// `mkCoVarCo`.
    pub fn co_var_chirho(var_chirho: IdChirho) -> Self {
        let holes_chirho = RewriterSetChirho::default();
        Self::UsesChirho(Rc::new(CoercionUsesChirho {
            holes_chirho,
            co_vars_chirho: vec![var_chirho],
        }))
    }

    /// `isReflCo`.
    pub fn is_refl_chirho(&self) -> bool {
        matches!(self, Self::ReflChirho)
    }

    /// `mkTransCo`, and every other rule that puts proofs together, such as `mkAppCo` and
    /// `mkTyConAppCo`: reflexivity if both are.
    #[must_use]
    pub fn and_chirho(&self, other_chirho: &Self) -> Self {
        let (Self::UsesChirho(own_chirho), Self::UsesChirho(others_chirho)) = (self, other_chirho)
        else {
            return if self.is_refl_chirho() {
                other_chirho.clone()
            } else {
                self.clone()
            };
        };
        if Rc::ptr_eq(own_chirho, others_chirho) || others_chirho.is_none_chirho() {
            return self.clone();
        }
        if own_chirho.is_none_chirho() {
            return other_chirho.clone();
        }
        let mut co_vars_chirho = own_chirho.co_vars_chirho.clone();
        co_vars_chirho.extend(others_chirho.co_vars_chirho.iter().copied());
        co_vars_chirho.sort_unstable_by_key(|var_chirho| var_chirho.unique_chirho());
        co_vars_chirho.dedup();
        Self::UsesChirho(Rc::new(CoercionUsesChirho {
            holes_chirho: own_chirho
                .holes_chirho
                .union_chirho(&others_chirho.holes_chirho),
            co_vars_chirho,
        }))
    }

    /// The conjunction of all.
    pub fn all_chirho<'a>(parts_chirho: impl IntoIterator<Item = &'a Self>) -> Self {
        parts_chirho
            .into_iter()
            .fold(Self::ReflChirho, |whole_chirho, part_chirho| {
                whole_chirho.and_chirho(part_chirho)
            })
    }

    /// `rewriterSetFromCo`.
    pub fn rewriters_chirho(&self) -> RewriterSetChirho {
        match self {
            Self::ReflChirho => RewriterSetChirho::default(),
            Self::UsesChirho(uses_chirho) => uses_chirho.holes_chirho.clone(),
        }
    }

    pub fn co_vars_chirho(&self) -> &[IdChirho] {
        match self {
            Self::ReflChirho => &[],
            Self::UsesChirho(uses_chirho) => &uses_chirho.co_vars_chirho,
        }
    }

    /// `zonkCo`: what filled holes rest on in place of the holes.
    #[must_use]
    pub fn zonk_chirho(&self) -> Self {
        let Self::UsesChirho(uses_chirho) = self else {
            return Self::ReflChirho;
        };
        if !uses_chirho
            .holes_chirho
            .iter_chirho()
            .any(CoercionHoleChirho::is_filled_chirho)
        {
            return self.clone();
        }
        let mut open_chirho = CoercionUsesChirho {
            co_vars_chirho: uses_chirho.co_vars_chirho.clone(),
            ..CoercionUsesChirho::default()
        };
        let mut whole_chirho = Self::axiom_chirho();
        for hole_chirho in uses_chirho.holes_chirho.iter_chirho() {
            match hole_chirho.filled_chirho() {
                None => open_chirho.holes_chirho.insert_chirho(hole_chirho),
                Some(co_chirho) => {
                    let co_chirho = co_chirho.zonk_chirho();
                    hole_chirho.fill_chirho(co_chirho.clone());
                    whole_chirho = whole_chirho.and_chirho(&co_chirho);
                }
            }
        }
        whole_chirho.and_chirho(&Self::UsesChirho(Rc::new(open_chirho)))
    }
}

impl CoercionUsesChirho {
    fn is_none_chirho(&self) -> bool {
        self.holes_chirho.is_empty_chirho() && self.co_vars_chirho.is_empty()
    }
}
