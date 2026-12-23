// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Maps from a type constructor at its arguments: `TcAppMap` of
//! `compiler/GHC/Tc/Solver/Types.hs`, for dictionaries by class and for type family
//! applications. Copying one is cheap: a nested scope starts from a copy of its outer
//! scope's.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::checker_chirho::things_chirho::{ClassChirho, TyConChirho};
use crate::checker_chirho::types_chirho::{
    TypeChirho, TypeNodeChirho, core_full_view_chirho, eq_types_chirho,
};

/// `TcAppMap`. Its order is that of the type constructors, then that of insertion.
#[derive(Clone)]
pub struct TcAppMapChirho<A> {
    cons_chirho: Rc<BTreeMap<u32, Rc<Vec<AppEntryChirho<A>>>>>,
}

#[derive(Clone)]
struct AppEntryChirho<A> {
    /// Equal arguments have equal heads.
    heads_chirho: u64,
    args_chirho: &'static [TypeChirho],
    value_chirho: A,
}

/// `DictMap`.
pub type DictMapChirho<A> = TcAppMapChirho<A>;

/// `FunEqMap`.
pub type FunEqMapChirho<A> = TcAppMapChirho<A>;

impl<A> Default for TcAppMapChirho<A> {
    fn default() -> Self {
        Self {
            cons_chirho: Rc::default(),
        }
    }
}

/// What the heads of the arguments are, as one number.
fn heads_chirho(args_chirho: &[TypeChirho]) -> u64 {
    args_chirho.iter().fold(0, |sum, arg_chirho| {
        let head_chirho = match core_full_view_chirho(*arg_chirho).node_chirho() {
            TypeNodeChirho::TyVarTyChirho(var_chirho) => u64::from(var_chirho.unique_chirho()) << 3,
            TypeNodeChirho::TyConAppChirho(con_chirho, _) => {
                u64::from(con_chirho.unique_chirho()) << 3 | 1
            }
            TypeNodeChirho::LitTyChirho(_) => 2,
            TypeNodeChirho::AppTyChirho(..) => 3,
            TypeNodeChirho::FunTyChirho { .. } => 4,
            TypeNodeChirho::ForAllTyChirho(..) => 5,
        };
        (sum.rotate_left(5) ^ head_chirho).wrapping_mul(0x517c_c1b7_2722_0a95)
    })
}

impl<A> TcAppMapChirho<A> {
    pub fn is_empty_chirho(&self) -> bool {
        self.cons_chirho.is_empty()
    }

    /// `foldTcAppMap`.
    pub fn iter_chirho(&self) -> impl Iterator<Item = &A> {
        self.cons_chirho.values().flat_map(|entries_chirho| {
            entries_chirho
                .iter()
                .map(|entry_chirho| &entry_chirho.value_chirho)
        })
    }

    /// `findTcApp`.
    pub fn get_chirho(&self, con_chirho: TyConChirho, args_chirho: &[TypeChirho]) -> Option<&A> {
        let entries_chirho = self.cons_chirho.get(&con_chirho.unique_chirho())?;
        let heads_chirho = heads_chirho(args_chirho);
        entries_chirho
            .iter()
            .find(|entry_chirho| {
                entry_chirho.heads_chirho == heads_chirho
                    && eq_types_chirho(entry_chirho.args_chirho, args_chirho)
            })
            .map(|entry_chirho| &entry_chirho.value_chirho)
    }

    /// `findDict`.
    pub fn get_dict_chirho(
        &self,
        class_chirho: ClassChirho,
        args_chirho: &[TypeChirho],
    ) -> Option<&A> {
        self.get_chirho(class_chirho.class_ty_con_chirho(), args_chirho)
    }

    /// `findFunEqsByTyCon` and `findDictsByTyConKey`.
    pub fn of_con_chirho(&self, con_chirho: TyConChirho) -> impl Iterator<Item = &A> {
        self.cons_chirho
            .get(&con_chirho.unique_chirho())
            .into_iter()
            .flat_map(|entries_chirho| {
                entries_chirho
                    .iter()
                    .map(|entry_chirho| &entry_chirho.value_chirho)
            })
    }
}

impl<A: Clone> TcAppMapChirho<A> {
    /// `alterTcApp`.
    pub fn alter_chirho(
        &mut self,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
        change_chirho: impl FnOnce(Option<A>) -> Option<A>,
    ) {
        let heads_chirho = heads_chirho(args_chirho);
        let known_chirho =
            self.cons_chirho
                .get(&con_chirho.unique_chirho())
                .and_then(|entries_chirho| {
                    entries_chirho.iter().position(|entry_chirho| {
                        entry_chirho.heads_chirho == heads_chirho
                            && eq_types_chirho(entry_chirho.args_chirho, args_chirho)
                    })
                });
        let Some(place_chirho) = known_chirho else {
            if let Some(value_chirho) = change_chirho(None) {
                let entries_chirho = Rc::make_mut(&mut self.cons_chirho)
                    .entry(con_chirho.unique_chirho())
                    .or_default();
                Rc::make_mut(entries_chirho).push(AppEntryChirho {
                    heads_chirho,
                    args_chirho,
                    value_chirho,
                });
            }
            return;
        };
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        let entries_chirho = cons_chirho
            .get_mut(&con_chirho.unique_chirho())
            .expect("the entry was found");
        let entries_chirho = Rc::make_mut(entries_chirho);
        match change_chirho(Some(entries_chirho[place_chirho].value_chirho.clone())) {
            Some(value_chirho) => entries_chirho[place_chirho].value_chirho = value_chirho,
            None => {
                entries_chirho.remove(place_chirho);
                if entries_chirho.is_empty() {
                    cons_chirho.remove(&con_chirho.unique_chirho());
                }
            }
        }
    }

    /// `insertTcApp`.
    pub fn insert_chirho(
        &mut self,
        con_chirho: TyConChirho,
        args_chirho: &'static [TypeChirho],
        value_chirho: A,
    ) {
        self.alter_chirho(con_chirho, args_chirho, |_| Some(value_chirho));
    }

    /// `addDict`.
    pub fn insert_dict_chirho(
        &mut self,
        class_chirho: ClassChirho,
        args_chirho: &'static [TypeChirho],
        value_chirho: A,
    ) {
        self.insert_chirho(
            class_chirho.class_ty_con_chirho(),
            args_chirho,
            value_chirho,
        );
    }

    /// `delTcApp`.
    pub fn remove_chirho(&mut self, con_chirho: TyConChirho, args_chirho: &'static [TypeChirho]) {
        self.alter_chirho(con_chirho, args_chirho, |_| None);
    }

    /// `filterTcAppMap`.
    pub fn retain_chirho(&mut self, mut keep_chirho: impl FnMut(&A) -> bool) {
        self.take_if_chirho(|value_chirho| !keep_chirho(value_chirho));
    }

    /// `partitionDicts`: takes out what is wanted. A map that has none of it stays shared.
    pub fn take_if_chirho(&mut self, mut wanted_chirho: impl FnMut(&A) -> bool) -> Vec<A> {
        let mut taken_chirho = Vec::new();
        let found_chirho: Vec<(u32, Vec<bool>)> = self
            .cons_chirho
            .iter()
            .filter_map(|(con_chirho, entries_chirho)| {
                let marks_chirho: Vec<bool> = entries_chirho
                    .iter()
                    .map(|entry_chirho| wanted_chirho(&entry_chirho.value_chirho))
                    .collect();
                marks_chirho
                    .contains(&true)
                    .then_some((*con_chirho, marks_chirho))
            })
            .collect();
        if found_chirho.is_empty() {
            return taken_chirho;
        }
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        for (con_chirho, marks_chirho) in found_chirho {
            let entries_chirho = Rc::make_mut(
                cons_chirho
                    .get_mut(&con_chirho)
                    .expect("the entries were found"),
            );
            let mut marks_chirho = marks_chirho.into_iter();
            entries_chirho.retain(|entry_chirho| {
                let mark_chirho = marks_chirho.next().unwrap_or(false);
                if mark_chirho {
                    taken_chirho.push(entry_chirho.value_chirho.clone());
                }
                !mark_chirho
            });
            if entries_chirho.is_empty() {
                cons_chirho.remove(&con_chirho);
            }
        }
        taken_chirho
    }

    /// `mapMaybeTcAppMap` over lists: drops the elements that are not to be kept, and the
    /// entries that have none left.
    pub fn change_each_chirho(&mut self, mut change_chirho: impl FnMut(&A) -> Option<A>) {
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        cons_chirho.retain(|_, entries_chirho| {
            Rc::make_mut(entries_chirho).retain_mut(|entry_chirho| {
                match change_chirho(&entry_chirho.value_chirho) {
                    Some(value_chirho) => {
                        entry_chirho.value_chirho = value_chirho;
                        true
                    }
                    None => false,
                }
            });
            !entries_chirho.is_empty()
        });
    }
}
