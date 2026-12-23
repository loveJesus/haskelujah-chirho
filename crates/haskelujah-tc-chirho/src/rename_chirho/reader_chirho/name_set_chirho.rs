// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Sets of names, and what defines and uses which: `compiler/GHC/Types/Name/Set.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet, hash_set};
use std::hash::BuildHasherDefault;

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

/// Without a random seed: the same program gives the same order, and so the same messages.
pub type NameHasherChirho = BuildHasherDefault<DefaultHasher>;

/// `NameEnv`.
pub type NameEnvChirho<T> = HashMap<NameChirho, T, NameHasherChirho>;

/// `NameSet`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameSetChirho(HashSet<NameChirho, NameHasherChirho>);

/// The names that something mentions and does not bind.
pub type FreeVarsChirho = NameSetChirho;

impl NameSetChirho {
    pub fn new_chirho() -> Self {
        Self::default()
    }

    /// `unitFV`.
    pub fn unit_chirho(name_chirho: NameChirho) -> Self {
        Self::from_iter([name_chirho])
    }

    /// `addOneFV`.
    #[must_use]
    pub fn with_chirho(mut self, name_chirho: NameChirho) -> Self {
        self.0.insert(name_chirho);
        self
    }

    pub fn insert_chirho(&mut self, name_chirho: NameChirho) -> bool {
        self.0.insert(name_chirho)
    }

    pub fn remove_chirho(&mut self, name_chirho: NameChirho) -> bool {
        self.0.remove(&name_chirho)
    }

    /// `delFVs`.
    #[must_use]
    pub fn without_chirho(mut self, names_chirho: &[NameChirho]) -> Self {
        for name_chirho in names_chirho {
            self.0.remove(name_chirho);
        }
        self
    }

    /// `plusFV`: the smaller set goes into the larger one.
    #[must_use]
    pub fn plus_chirho(mut self, other_chirho: Self) -> Self {
        self.append_chirho(other_chirho);
        self
    }

    pub fn append_chirho(&mut self, mut other_chirho: Self) {
        if self.0.len() < other_chirho.0.len() {
            std::mem::swap(&mut self.0, &mut other_chirho.0);
        }
        self.0.extend(other_chirho.0);
    }

    /// `minusNameSet`.
    #[must_use]
    pub fn minus_chirho(mut self, other_chirho: &Self) -> Self {
        self.0
            .retain(|name_chirho| !other_chirho.0.contains(name_chirho));
        self
    }

    /// `filterNameSet`.
    #[must_use]
    pub fn filter_chirho(mut self, mut keep_chirho: impl FnMut(NameChirho) -> bool) -> Self {
        self.0.retain(|name_chirho| keep_chirho(*name_chirho));
        self
    }

    pub fn contains_chirho(&self, name_chirho: NameChirho) -> bool {
        self.0.contains(&name_chirho)
    }

    pub fn intersects_chirho(&self, other_chirho: &Self) -> bool {
        !self.0.is_disjoint(&other_chirho.0)
    }

    pub fn is_empty_chirho(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len_chirho(&self) -> usize {
        self.0.len()
    }

    pub fn iter_chirho(&self) -> impl Iterator<Item = NameChirho> + '_ {
        self.0.iter().copied()
    }

    /// `nameSetElemsStable`.
    pub fn sorted_chirho(&self) -> Vec<NameChirho> {
        let mut names_chirho: Vec<_> = self.iter_chirho().collect();
        names_chirho.sort_by(|a_chirho, b_chirho| a_chirho.stable_cmp_chirho(*b_chirho));
        names_chirho
    }
}

impl FromIterator<NameChirho> for NameSetChirho {
    fn from_iter<I: IntoIterator<Item = NameChirho>>(names_chirho: I) -> Self {
        Self(names_chirho.into_iter().collect())
    }
}

impl Extend<NameChirho> for NameSetChirho {
    fn extend<I: IntoIterator<Item = NameChirho>>(&mut self, names_chirho: I) {
        self.0.extend(names_chirho);
    }
}

impl IntoIterator for NameSetChirho {
    type Item = NameChirho;
    type IntoIter = hash_set::IntoIter<NameChirho>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// `plusFVs`.
pub fn plus_fvs_chirho(sets_chirho: impl IntoIterator<Item = FreeVarsChirho>) -> FreeVarsChirho {
    sets_chirho
        .into_iter()
        .fold(FreeVarsChirho::default(), FreeVarsChirho::plus_chirho)
}

/// `DefUses`: what each part of a module binds, if it binds anything, and what it uses. A
/// part may use what the parts before it bind.
#[derive(Clone, Debug, Default)]
pub struct DefUsesChirho(Vec<(Option<NameSetChirho>, NameSetChirho)>);

impl DefUsesChirho {
    /// `usesOnly`.
    pub fn uses_only_chirho(uses_chirho: NameSetChirho) -> Self {
        Self(vec![(None, uses_chirho)])
    }

    pub fn push_chirho(&mut self, defs_chirho: Option<NameSetChirho>, uses_chirho: NameSetChirho) {
        self.0.push((defs_chirho, uses_chirho));
    }

    /// `plusDU`.
    #[must_use]
    pub fn plus_chirho(mut self, mut other_chirho: Self) -> Self {
        self.0.append(&mut other_chirho.0);
        self
    }

    /// `duDefs`.
    pub fn defs_chirho(&self) -> NameSetChirho {
        self.0
            .iter()
            .filter_map(|(defs_chirho, _)| defs_chirho.as_ref())
            .flat_map(NameSetChirho::iter_chirho)
            .collect()
    }

    /// `allUses`: whether or not a part binds them.
    pub fn all_uses_chirho(&self) -> NameSetChirho {
        self.0
            .iter()
            .flat_map(|(_, uses_chirho)| uses_chirho.iter_chirho())
            .collect()
    }

    /// `duUses`: without those bound by the parts before.
    pub fn uses_chirho(&self) -> NameSetChirho {
        self.0.iter().rev().fold(
            NameSetChirho::default(),
            |uses_chirho, (defs_chirho, right_chirho)| {
                let uses_chirho = uses_chirho.plus_chirho(right_chirho.clone());
                match defs_chirho {
                    Some(defs_chirho) => uses_chirho.minus_chirho(defs_chirho),
                    None => uses_chirho,
                }
            },
        )
    }

    /// `findUses`: these uses, and those of every part that binds something used, or
    /// something whose name says that it need not be.
    pub fn find_uses_chirho(&self, uses_chirho: NameSetChirho) -> NameSetChirho {
        self.0
            .iter()
            .rev()
            .fold(uses_chirho, |uses_chirho, (defs_chirho, right_chirho)| {
                let is_live_chirho = defs_chirho.as_ref().is_none_or(|defs_chirho| {
                    defs_chirho.intersects_chirho(&uses_chirho)
                        || defs_chirho.iter_chirho().any(|name_chirho| {
                            name_chirho.occ_chirho().starts_with_underscore_chirho()
                        })
                });
                if is_live_chirho {
                    uses_chirho.plus_chirho(right_chirho.clone())
                } else {
                    uses_chirho
                }
            })
    }
}
