// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The dictionary solver's work list and inert set, after GHC.Tc.Solver.InertSet.
//! A stuck Wanted is examined again only when a meta in its predicate is filled or a
//! Given for its argument arrives (GHC's kick-out), never once per binding group.
//! workflow: next-pipeline-chirho/ghc-implementation-map-chirho

use std::collections::{BTreeSet, HashMap};

use super::ScopeIdChirho;
use crate::{MetaIdChirho, TyChirho};

/// Owner and zonked predicate. Stuck Wanteds with one key share one dictionary.
pub(super) type StuckKeyChirho = (ScopeIdChirho, TyChirho);

#[derive(Debug, Default)]
pub(super) struct DictionaryWorkChirho {
    /// Every unsolved Wanted in creation order: the work list and the inert set together.
    unsolved_chirho: BTreeSet<usize>,
    /// Wanteds whose state may have changed since they were last examined.
    worklist_chirho: BTreeSet<usize>,
    /// Examined Wanteds that no Given, earlier Wanted or instance could solve.
    inert_chirho: HashMap<usize, StuckKeyChirho>,
    /// The one inert Wanted that represents each key.
    stuck_chirho: HashMap<StuckKeyChirho, usize>,
    /// Entries may be stale; `kick_out_chirho` ignores a Wanted that is no longer inert.
    meta_watchers_chirho: HashMap<MetaIdChirho, Vec<usize>>,
    argument_watchers_chirho: HashMap<TyChirho, Vec<usize>>,
    kick_out_all_pending_chirho: bool,
    examinations_chirho: u64,
}

impl DictionaryWorkChirho {
    pub(super) fn created_chirho(&mut self, index_chirho: usize) {
        self.unsolved_chirho.insert(index_chirho);
        self.worklist_chirho.insert(index_chirho);
    }

    pub(super) fn solved_chirho(&mut self, index_chirho: usize) {
        self.unsolved_chirho.remove(&index_chirho);
        self.worklist_chirho.remove(&index_chirho);
        self.leave_inert_chirho(index_chirho);
    }

    fn leave_inert_chirho(&mut self, index_chirho: usize) -> bool {
        let Some(key_chirho) = self.inert_chirho.remove(&index_chirho) else {
            return false;
        };
        if self.stuck_chirho.get(&key_chirho) == Some(&index_chirho) {
            self.stuck_chirho.remove(&key_chirho);
        }
        true
    }

    pub(super) fn kick_out_chirho(&mut self, index_chirho: usize) {
        if self.leave_inert_chirho(index_chirho) {
            self.worklist_chirho.insert(index_chirho);
        }
    }

    /// The lowest pending Wanted, so one pass visits Wanteds in creation order.
    pub(super) fn next_chirho(&mut self) -> Option<usize> {
        if std::mem::take(&mut self.kick_out_all_pending_chirho) {
            self.worklist_chirho
                .extend(self.inert_chirho.keys().copied());
            self.inert_chirho.clear();
            self.stuck_chirho.clear();
            self.meta_watchers_chirho.clear();
            self.argument_watchers_chirho.clear();
        }
        let index_chirho = self.worklist_chirho.pop_first()?;
        self.examinations_chirho += 1;
        Some(index_chirho)
    }

    pub(super) fn representative_chirho(&self, key_chirho: &StuckKeyChirho) -> Option<usize> {
        self.stuck_chirho.get(key_chirho).copied()
    }

    /// Record a Wanted as stuck, and what could make it solvable later.
    pub(super) fn park_chirho(
        &mut self,
        index_chirho: usize,
        key_chirho: StuckKeyChirho,
        argument_chirho: TyChirho,
        metas_chirho: Vec<MetaIdChirho>,
    ) {
        self.inert_chirho.insert(index_chirho, key_chirho);
        self.stuck_chirho.insert(key_chirho, index_chirho);
        self.argument_watchers_chirho
            .entry(argument_chirho)
            .or_default()
            .push(index_chirho);
        for meta_chirho in metas_chirho {
            self.meta_watchers_chirho
                .entry(meta_chirho)
                .or_default()
                .push(index_chirho);
        }
    }

    /// A filled meta changes every predicate that mentions it. A Given whose argument
    /// was flexible may now match any predicate, so every inert Wanted is examined again.
    pub(super) fn kick_out_meta_chirho(
        &mut self,
        meta_chirho: MetaIdChirho,
        unstable_chirho: bool,
    ) {
        self.kick_out_all_pending_chirho |= unstable_chirho;
        for index_chirho in self
            .meta_watchers_chirho
            .remove(&meta_chirho)
            .unwrap_or_default()
        {
            self.kick_out_chirho(index_chirho);
        }
    }

    /// A new Given and its superclasses can only solve Wanteds for the same argument.
    pub(super) fn kick_out_argument_chirho(&mut self, argument_chirho: TyChirho) {
        for index_chirho in self
            .argument_watchers_chirho
            .remove(&argument_chirho)
            .unwrap_or_default()
        {
            self.kick_out_chirho(index_chirho);
        }
    }

    pub(super) fn kick_out_all_chirho(&mut self) {
        self.kick_out_all_pending_chirho = true;
    }

    /// Unsolved Wanteds created at or after `first_chirho`, in creation order.
    pub(super) fn unsolved_from_chirho(&self, first_chirho: usize) -> Vec<usize> {
        self.unsolved_chirho
            .range(first_chirho..)
            .copied()
            .collect()
    }

    pub(super) fn examinations_chirho(&self) -> u64 {
        self.examinations_chirho
    }
}
