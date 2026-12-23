// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Sets and maps of type variables: the type half of `compiler/GHC/Types/Var/Set.hs` and
//! `compiler/GHC/Types/Var/Env.hs`.
//!
//! They are sorted lists. Nearly all hold a handful of variables, are copied at every
//! binder a walk goes under, and are walked in the order the variables were made, which
//! gives the same result on every run.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::var_chirho::TyVarChirho;

/// `TyVarEnv`.
#[derive(Clone)]
pub struct TyVarEnvChirho<T> {
    entries_chirho: Vec<(TyVarChirho, T)>,
}

impl<T> Default for TyVarEnvChirho<T> {
    fn default() -> Self {
        Self {
            entries_chirho: Vec::new(),
        }
    }
}

impl<T> TyVarEnvChirho<T> {
    fn place_chirho(&self, var_chirho: TyVarChirho) -> Result<usize, usize> {
        let unique_chirho = var_chirho.unique_chirho();
        self.entries_chirho
            .binary_search_by_key(&unique_chirho, |(key_chirho, _)| key_chirho.unique_chirho())
    }

    pub fn get_chirho(&self, var_chirho: TyVarChirho) -> Option<&T> {
        let place_chirho = self.place_chirho(var_chirho).ok()?;
        Some(&self.entries_chirho[place_chirho].1)
    }

    pub fn contains_chirho(&self, var_chirho: TyVarChirho) -> bool {
        self.place_chirho(var_chirho).is_ok()
    }

    /// `extendVarEnv`; gives what was there.
    pub fn insert_chirho(&mut self, var_chirho: TyVarChirho, value_chirho: T) -> Option<T> {
        match self.place_chirho(var_chirho) {
            Ok(place_chirho) => {
                let entry_chirho = &mut self.entries_chirho[place_chirho];
                entry_chirho.0 = var_chirho;
                Some(std::mem::replace(&mut entry_chirho.1, value_chirho))
            }
            Err(place_chirho) => {
                self.entries_chirho
                    .insert(place_chirho, (var_chirho, value_chirho));
                None
            }
        }
    }

    /// `delVarEnv`.
    pub fn remove_chirho(&mut self, var_chirho: TyVarChirho) -> Option<T> {
        let place_chirho = self.place_chirho(var_chirho).ok()?;
        Some(self.entries_chirho.remove(place_chirho).1)
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.entries_chirho.is_empty()
    }

    pub fn len_chirho(&self) -> usize {
        self.entries_chirho.len()
    }

    pub fn iter_chirho(&self) -> impl Iterator<Item = (TyVarChirho, &T)> {
        self.entries_chirho
            .iter()
            .map(|(var_chirho, value_chirho)| (*var_chirho, value_chirho))
    }

    pub fn values_chirho(&self) -> impl Iterator<Item = &T> {
        self.entries_chirho
            .iter()
            .map(|(_, value_chirho)| value_chirho)
    }

    /// `mapVarEnv`.
    pub fn map_chirho<U>(&self, mut change_chirho: impl FnMut(&T) -> U) -> TyVarEnvChirho<U> {
        TyVarEnvChirho {
            entries_chirho: self
                .entries_chirho
                .iter()
                .map(|(var_chirho, value_chirho)| (*var_chirho, change_chirho(value_chirho)))
                .collect(),
        }
    }
}

impl<T> FromIterator<(TyVarChirho, T)> for TyVarEnvChirho<T> {
    /// The last entry of a variable counts.
    fn from_iter<I: IntoIterator<Item = (TyVarChirho, T)>>(entries_chirho: I) -> Self {
        let mut env_chirho = Self::default();
        for (var_chirho, value_chirho) in entries_chirho {
            env_chirho.insert_chirho(var_chirho, value_chirho);
        }
        env_chirho
    }
}

impl<T: fmt::Debug> fmt::Debug for TyVarEnvChirho<T> {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.debug_map().entries(self.iter_chirho()).finish()
    }
}

/// `TyVarSet`.
#[derive(Clone, Default)]
pub struct TyVarSetChirho(TyVarEnvChirho<()>);

impl TyVarSetChirho {
    /// `elemVarSet`.
    pub fn contains_chirho(&self, var_chirho: TyVarChirho) -> bool {
        self.0.contains_chirho(var_chirho)
    }

    /// `extendVarSet`; tells whether it is new.
    pub fn insert_chirho(&mut self, var_chirho: TyVarChirho) -> bool {
        self.0.insert_chirho(var_chirho, ()).is_none()
    }

    /// `delVarSet`; tells whether it was there.
    pub fn remove_chirho(&mut self, var_chirho: TyVarChirho) -> bool {
        self.0.remove_chirho(var_chirho).is_some()
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.0.is_empty_chirho()
    }

    pub fn len_chirho(&self) -> usize {
        self.0.len_chirho()
    }

    /// In the order the variables' uniques were made.
    pub fn iter_chirho(&self) -> impl Iterator<Item = TyVarChirho> {
        self.0.iter_chirho().map(|(var_chirho, ())| var_chirho)
    }

    /// `unionVarSet`.
    pub fn union_chirho(&mut self, other_chirho: &Self) {
        for var_chirho in other_chirho.iter_chirho() {
            self.insert_chirho(var_chirho);
        }
    }

    /// `minusVarSet`.
    pub fn minus_chirho(&mut self, other_chirho: &Self) {
        self.0
            .entries_chirho
            .retain(|(var_chirho, ())| !other_chirho.contains_chirho(*var_chirho));
    }

    /// `subVarSet`.
    pub fn is_subset_chirho(&self, other_chirho: &Self) -> bool {
        self.iter_chirho()
            .all(|var_chirho| other_chirho.contains_chirho(var_chirho))
    }

    /// `disjointVarSet`.
    pub fn is_disjoint_chirho(&self, other_chirho: &Self) -> bool {
        !self.intersects_chirho(other_chirho)
    }

    /// `intersectsVarSet`.
    pub fn intersects_chirho(&self, other_chirho: &Self) -> bool {
        let (small_chirho, large_chirho) = if self.len_chirho() <= other_chirho.len_chirho() {
            (self, other_chirho)
        } else {
            (other_chirho, self)
        };
        small_chirho
            .iter_chirho()
            .any(|var_chirho| large_chirho.contains_chirho(var_chirho))
    }
}

impl FromIterator<TyVarChirho> for TyVarSetChirho {
    fn from_iter<I: IntoIterator<Item = TyVarChirho>>(vars_chirho: I) -> Self {
        let mut set_chirho = Self::default();
        for var_chirho in vars_chirho {
            set_chirho.insert_chirho(var_chirho);
        }
        set_chirho
    }
}

impl From<&[TyVarChirho]> for TyVarSetChirho {
    /// `mkVarSet`.
    fn from(vars_chirho: &[TyVarChirho]) -> Self {
        vars_chirho.iter().copied().collect()
    }
}

impl fmt::Debug for TyVarSetChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.debug_set().entries(self.iter_chirho()).finish()
    }
}

/// `InScopeSet`: what a new binder must not be confused with.
#[derive(Clone, Default, Debug)]
pub struct InScopeSetChirho(pub TyVarSetChirho);

thread_local! {
    /// The spare names of a name, and which name a spare one is for.
    static SPARES_CHIRHO: RefCell<SparesChirho> = RefCell::default();
}

#[derive(Default)]
struct SparesChirho {
    of_chirho: HashMap<NameChirho, Vec<NameChirho>>,
    root_chirho: HashMap<NameChirho, NameChirho>,
}

impl SparesChirho {
    fn root_chirho(&self, name_chirho: NameChirho) -> NameChirho {
        self.root_chirho
            .get(&name_chirho)
            .copied()
            .unwrap_or(name_chirho)
    }

    fn spare_chirho(&mut self, root_chirho: NameChirho, index_chirho: usize) -> NameChirho {
        let spares_chirho = self.of_chirho.entry(root_chirho).or_default();
        if index_chirho == spares_chirho.len() {
            let occ_chirho = root_chirho.occ_chirho();
            let span_chirho = root_chirho.span_chirho();
            let name_chirho = if root_chirho.is_system_chirho() {
                NameChirho::system_chirho(occ_chirho, span_chirho)
            } else {
                NameChirho::internal_chirho(occ_chirho, span_chirho)
            };
            spares_chirho.push(name_chirho);
            self.root_chirho.insert(name_chirho, root_chirho);
        }
        self.of_chirho[&root_chirho][index_chirho]
    }
}

impl InScopeSetChirho {
    pub fn contains_chirho(&self, var_chirho: TyVarChirho) -> bool {
        self.0.contains_chirho(var_chirho)
    }

    /// `extendInScopeSet`.
    pub fn insert_chirho(&mut self, var_chirho: TyVarChirho) {
        self.0.insert_chirho(var_chirho);
    }

    /// `uniqAway`: the variable, or if it is taken one like it that is not.
    ///
    /// A variable's spare names are made once and tried in order, so that doing the same
    /// substitution twice gives the same type and not a new one each time.
    #[must_use]
    pub fn uniq_away_chirho(&self, var_chirho: TyVarChirho) -> TyVarChirho {
        if !self.contains_chirho(var_chirho) {
            return var_chirho;
        }
        SPARES_CHIRHO.with_borrow_mut(|spares_chirho| {
            let root_chirho = spares_chirho.root_chirho(var_chirho.name_chirho());
            let named_root_chirho = var_chirho.set_name_chirho(root_chirho);
            if !self.contains_chirho(named_root_chirho) {
                return named_root_chirho;
            }
            (0..)
                .map(|index_chirho| {
                    var_chirho
                        .set_name_chirho(spares_chirho.spare_chirho(root_chirho, index_chirho))
                })
                .find(|spare_chirho| !self.contains_chirho(*spare_chirho))
                .expect("a set holds fewer variables than there are names")
        })
    }
}

impl From<TyVarSetChirho> for InScopeSetChirho {
    /// `mkInScopeSet`.
    fn from(vars_chirho: TyVarSetChirho) -> Self {
        Self(vars_chirho)
    }
}

/// `DTyVarSet`: a set that keeps the order in which its variables came.
#[derive(Clone, Default)]
pub struct DTyVarSetChirho {
    order_chirho: Vec<TyVarChirho>,
    set_chirho: TyVarSetChirho,
}

impl DTyVarSetChirho {
    pub fn contains_chirho(&self, var_chirho: TyVarChirho) -> bool {
        self.set_chirho.contains_chirho(var_chirho)
    }

    /// `extendDVarSet`; tells whether it is new.
    pub fn insert_chirho(&mut self, var_chirho: TyVarChirho) -> bool {
        let new_chirho = self.set_chirho.insert_chirho(var_chirho);
        if new_chirho {
            self.order_chirho.push(var_chirho);
        }
        new_chirho
    }

    /// `dVarSetElems`.
    pub fn elems_chirho(&self) -> &[TyVarChirho] {
        &self.order_chirho
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.order_chirho.is_empty()
    }

    /// `dVarSetToVarSet`.
    pub fn to_set_chirho(&self) -> &TyVarSetChirho {
        &self.set_chirho
    }

    /// `filterDVarSet`.
    pub fn retain_chirho(&mut self, mut keep_chirho: impl FnMut(TyVarChirho) -> bool) {
        let set_chirho = &mut self.set_chirho;
        self.order_chirho.retain(|var_chirho| {
            let kept_chirho = keep_chirho(*var_chirho);
            if !kept_chirho {
                set_chirho.remove_chirho(*var_chirho);
            }
            kept_chirho
        });
    }
}

impl FromIterator<TyVarChirho> for DTyVarSetChirho {
    fn from_iter<I: IntoIterator<Item = TyVarChirho>>(vars_chirho: I) -> Self {
        let mut set_chirho = Self::default();
        for var_chirho in vars_chirho {
            set_chirho.insert_chirho(var_chirho);
        }
        set_chirho
    }
}

impl fmt::Debug for DTyVarSetChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.debug_set().entries(&self.order_chirho).finish()
    }
}
