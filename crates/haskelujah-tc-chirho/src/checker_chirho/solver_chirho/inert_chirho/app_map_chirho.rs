// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Maps from a type constructor at its arguments: `TcAppMap` of
//! `compiler/GHC/Tc/Solver/Types.hs`, for dictionaries by class and for type family
//! applications. Copying one is cheap: a nested scope starts from a copy of its outer
//! scope's.
//!
//! What comes first in such a map is seen from outside: it is the order of an inferred context
//! and of errors. GHC's is that of nested tries whose parts come by when they last changed; and
//! when constraints are kicked out, the rest is put into a new map from the last to the first,
//! which turns that order around. Ours is the same.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::checker_chirho::things_chirho::{ClassChirho, TyConChirho};
use crate::checker_chirho::types_chirho::{
    TyLitChirho, TyVarChirho, TypeChirho, TypeNodeChirho, core_full_view_chirho, eq_types_chirho,
    split_ty_con_app_maybe_chirho,
};

/// `TcAppMap`. The type constructors come by when they last changed.
#[derive(Clone)]
pub struct TcAppMapChirho<A> {
    cons_chirho: Rc<BTreeMap<u32, Rc<OfConChirho<A>>>>,
    order_chirho: OrderChirho,
}

/// An order by the last change, which can be turned around.
#[derive(Clone, Copy, Default)]
pub struct OrderChirho {
    turned_chirho: bool,
    first_chirho: i32,
    last_chirho: i32,
}

impl OrderChirho {
    /// The place after all others.
    pub fn newest_chirho(&mut self) -> i32 {
        if self.turned_chirho {
            self.first_chirho -= 1;
            self.first_chirho
        } else {
            self.last_chirho += 1;
            self.last_chirho
        }
    }

    pub fn turn_chirho(&mut self) {
        self.turned_chirho = !self.turned_chirho;
    }

    /// What to sort by.
    pub fn rank_chirho(self, place_chirho: i32) -> i32 {
        if self.turned_chirho {
            -place_chirho
        } else {
            place_chirho
        }
    }
}

#[derive(Clone)]
struct OfConChirho<A> {
    changed_chirho: i32,
    entries_chirho: Vec<AppEntryChirho<A>>,
}

#[derive(Clone)]
struct AppEntryChirho<A> {
    /// Equal arguments have equal heads.
    heads_chirho: u64,
    args_chirho: &'static [TypeChirho],
    /// Where a trie has the arguments.
    path_chirho: Rc<[StepChirho]>,
    value_chirho: A,
}

/// A branch of `TypeMapX`: which of its maps, by the order in which these come, and the key in
/// that map.
#[derive(Clone, Copy, PartialEq, Eq)]
struct StepChirho(u8, u64);

const BOUND_VAR_CHIRHO: u8 = 0;
const FREE_VAR_CHIRHO: u8 = 1;
const APP_CHIRHO: u8 = 2;
const CON_CHIRHO: u8 = 3;
const FOR_ALL_CHIRHO: u8 = 4;
const STRING_CHIRHO: u8 = 5;
const NUMBER_CHIRHO: u8 = 6;
const CHARACTER_CHIRHO: u8 = 7;

impl StepChirho {
    /// Whether the branches of its map come by when they last changed, not by their keys.
    fn is_by_change_chirho(self) -> bool {
        !matches!(self.0, BOUND_VAR_CHIRHO | NUMBER_CHIRHO | CHARACTER_CHIRHO)
    }

    /// Where another branch belongs beside this one, which has just changed: 0 before it, 1 at
    /// it, 2 after it.
    fn place_of_chirho(self, other_chirho: Self, turned_chirho: bool) -> u8 {
        let is_before_chirho = if other_chirho == self {
            return 1;
        } else if other_chirho.0 != self.0 {
            other_chirho.0 < self.0
        } else if self.is_by_change_chirho() {
            !turned_chirho
        } else {
            other_chirho.1 < self.1
        };
        if is_before_chirho { 0 } else { 2 }
    }
}

/// `DictMap`.
pub type DictMapChirho<A> = TcAppMapChirho<A>;

/// `FunEqMap`.
pub type FunEqMapChirho<A> = TcAppMapChirho<A>;

impl<A> Default for TcAppMapChirho<A> {
    fn default() -> Self {
        Self {
            cons_chirho: Rc::default(),
            order_chirho: OrderChirho::default(),
        }
    }
}

/// What the heads of the arguments are, as one number.
fn heads_chirho(args_chirho: &[TypeChirho]) -> u64 {
    args_chirho.iter().fold(0, |sum_chirho, arg_chirho| {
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
        (sum_chirho.rotate_left(5) ^ head_chirho).wrapping_mul(0x517c_c1b7_2722_0a95)
    })
}

fn path_chirho(args_chirho: &[TypeChirho]) -> Rc<[StepChirho]> {
    let mut steps_chirho = Vec::new();
    for arg_chirho in args_chirho {
        add_steps_chirho(*arg_chirho, &mut Vec::new(), &mut steps_chirho);
    }
    steps_chirho.into()
}

/// The way of a type through `TypeMapX`, in which an application of a type constructor is one
/// of a function to an argument, as `trieMapView` has it.
fn add_steps_chirho(
    ty_chirho: TypeChirho,
    bound_chirho: &mut Vec<TyVarChirho>,
    steps_chirho: &mut Vec<StepChirho>,
) {
    let ty_chirho = core_full_view_chirho(ty_chirho);
    if let Some((con_chirho, args_chirho)) = split_ty_con_app_maybe_chirho(ty_chirho) {
        steps_chirho.extend(args_chirho.iter().map(|_| StepChirho(APP_CHIRHO, 0)));
        steps_chirho.push(StepChirho(CON_CHIRHO, con_chirho.unique_chirho().into()));
        for arg_chirho in args_chirho {
            add_steps_chirho(*arg_chirho, bound_chirho, steps_chirho);
        }
        return;
    }
    match ty_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(var_chirho) => {
            let index_chirho = bound_chirho
                .iter()
                .rposition(|other_chirho| *other_chirho == var_chirho);
            steps_chirho.push(match index_chirho {
                Some(index_chirho) => StepChirho(BOUND_VAR_CHIRHO, index_chirho as u64),
                None => StepChirho(FREE_VAR_CHIRHO, var_chirho.unique_chirho().into()),
            });
        }
        TypeNodeChirho::AppTyChirho(function_chirho, argument_chirho) => {
            steps_chirho.push(StepChirho(APP_CHIRHO, 0));
            add_steps_chirho(function_chirho, bound_chirho, steps_chirho);
            add_steps_chirho(argument_chirho, bound_chirho, steps_chirho);
        }
        TypeNodeChirho::ForAllTyChirho(binder_chirho, body_chirho) => {
            steps_chirho.push(StepChirho(FOR_ALL_CHIRHO, 0));
            bound_chirho.push(binder_chirho.var_chirho);
            add_steps_chirho(body_chirho, bound_chirho, steps_chirho);
            bound_chirho.pop();
            add_steps_chirho(binder_chirho.kind_chirho(), bound_chirho, steps_chirho);
        }
        TypeNodeChirho::LitTyChirho(TyLitChirho::NumTyLitChirho(number_chirho)) => {
            let digits_chirho = number_chirho.iter_u64_digits();
            steps_chirho.push(StepChirho(NUMBER_CHIRHO, digits_chirho.last().unwrap_or(0)));
        }
        TypeNodeChirho::LitTyChirho(TyLitChirho::StrTyLitChirho(text_chirho)) => {
            let hash_chirho = text_chirho.iter().fold(0, |hash_chirho: u64, code_chirho| {
                (hash_chirho.rotate_left(5) ^ u64::from(*code_chirho))
                    .wrapping_mul(0x517c_c1b7_2722_0a95)
            });
            steps_chirho.push(StepChirho(STRING_CHIRHO, hash_chirho));
        }
        TypeNodeChirho::LitTyChirho(TyLitChirho::CharTyLitChirho(code_chirho)) => {
            steps_chirho.push(StepChirho(CHARACTER_CHIRHO, code_chirho.into()));
        }
        TypeNodeChirho::TyConAppChirho(..) | TypeNodeChirho::FunTyChirho { .. } => {
            unreachable!("they are applications of type constructors")
        }
    }
}

impl<A> OfConChirho<A> {
    fn place_chirho(&self, args_chirho: &[TypeChirho]) -> Option<usize> {
        let heads_chirho = heads_chirho(args_chirho);
        self.entries_chirho.iter().position(|entry_chirho| {
            entry_chirho.heads_chirho == heads_chirho
                && eq_types_chirho(entry_chirho.args_chirho, args_chirho)
        })
    }

    /// Puts an entry in, with every branch on its way as the one that changed last. The
    /// entries stand as they are before any turn.
    fn insert_chirho(&mut self, entry_chirho: AppEntryChirho<A>, turned_chirho: bool) {
        let mut range_chirho = 0..self.entries_chirho.len();
        for (depth_chirho, step_chirho) in entry_chirho.path_chirho.iter().enumerate() {
            if range_chirho.is_empty() {
                break;
            }
            let place_chirho = |other_chirho: &AppEntryChirho<A>| {
                other_chirho
                    .path_chirho
                    .get(depth_chirho)
                    .map_or(0, |other_chirho| {
                        step_chirho.place_of_chirho(*other_chirho, turned_chirho)
                    })
            };
            let within_chirho = &mut self.entries_chirho[range_chirho.clone()];
            within_chirho.sort_by_key(place_chirho);
            let before_chirho =
                within_chirho.partition_point(|other_chirho| place_chirho(other_chirho) == 0);
            let same_chirho =
                within_chirho.partition_point(|other_chirho| place_chirho(other_chirho) <= 1);
            range_chirho = range_chirho.start + before_chirho..range_chirho.start + same_chirho;
        }
        self.entries_chirho.insert(range_chirho.end, entry_chirho);
    }

    fn in_order_chirho(&self, turned_chirho: bool) -> Vec<&AppEntryChirho<A>> {
        let mut entries_chirho: Vec<_> = self.entries_chirho.iter().collect();
        if turned_chirho {
            turn_chirho(&mut entries_chirho, 0);
        }
        entries_chirho
    }
}

/// Turns the order around of all branches that are in the order of their last change.
fn turn_chirho<A>(entries_chirho: &mut [&AppEntryChirho<A>], depth_chirho: usize) {
    if entries_chirho.len() < 2 {
        return;
    }
    let step_chirho =
        |entry_chirho: &&AppEntryChirho<A>| entry_chirho.path_chirho.get(depth_chirho).copied();
    for branch_chirho in entries_chirho.chunk_by_mut(|first_chirho, second_chirho| {
        step_chirho(first_chirho) == step_chirho(second_chirho)
    }) {
        if step_chirho(&branch_chirho[0]).is_some() {
            turn_chirho(branch_chirho, depth_chirho + 1);
        }
    }
    let map_chirho = |entry_chirho: &&AppEntryChirho<A>| {
        step_chirho(entry_chirho).map(|StepChirho(map_chirho, _)| map_chirho)
    };
    for map_chirho in entries_chirho
        .chunk_by_mut(|first_chirho, second_chirho| {
            map_chirho(first_chirho) == map_chirho(second_chirho)
        })
        .filter(|own_chirho| {
            step_chirho(&own_chirho[0]).is_some_and(StepChirho::is_by_change_chirho)
        })
    {
        // The branches the other way around, each as it is.
        map_chirho.reverse();
        for branch_chirho in map_chirho.chunk_by_mut(|first_chirho, second_chirho| {
            step_chirho(first_chirho) == step_chirho(second_chirho)
        }) {
            branch_chirho.reverse();
        }
    }
}

impl<A> TcAppMapChirho<A> {
    fn in_order_chirho(&self) -> Vec<(u32, &OfConChirho<A>)> {
        let mut cons_chirho: Vec<_> = self
            .cons_chirho
            .iter()
            .map(|(con_chirho, own_chirho)| (*con_chirho, &**own_chirho))
            .collect();
        cons_chirho.sort_by_key(|(_, own_chirho)| {
            self.order_chirho.rank_chirho(own_chirho.changed_chirho)
        });
        cons_chirho
    }

    /// `foldTcAppMap`.
    pub fn iter_chirho(&self) -> impl Iterator<Item = &A> {
        self.in_order_chirho()
            .into_iter()
            .flat_map(|(_, own_chirho)| own_chirho.in_order_chirho(self.order_chirho.turned_chirho))
            .map(|entry_chirho| &entry_chirho.value_chirho)
    }

    /// `findTcApp`.
    pub fn get_chirho(&self, con_chirho: TyConChirho, args_chirho: &[TypeChirho]) -> Option<&A> {
        let own_chirho = self.cons_chirho.get(&con_chirho.unique_chirho())?;
        own_chirho
            .place_chirho(args_chirho)
            .map(|place_chirho| &own_chirho.entries_chirho[place_chirho].value_chirho)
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
            .flat_map(|own_chirho| own_chirho.in_order_chirho(self.order_chirho.turned_chirho))
            .map(|entry_chirho| &entry_chirho.value_chirho)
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
        let known_chirho = self.get_chirho(con_chirho, args_chirho).cloned();
        let is_known_chirho = known_chirho.is_some();
        let value_chirho = change_chirho(known_chirho);
        if !is_known_chirho && value_chirho.is_none() {
            return;
        }
        let changed_chirho = self.order_chirho.newest_chirho();
        let turned_chirho = self.order_chirho.turned_chirho;
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        let own_chirho = cons_chirho
            .entry(con_chirho.unique_chirho())
            .or_insert_with(|| {
                Rc::new(OfConChirho {
                    changed_chirho,
                    entries_chirho: Vec::new(),
                })
            });
        let own_chirho = Rc::make_mut(own_chirho);
        own_chirho.changed_chirho = changed_chirho;
        let old_chirho = own_chirho
            .place_chirho(args_chirho)
            .map(|place_chirho| own_chirho.entries_chirho.remove(place_chirho));
        if let Some(value_chirho) = value_chirho {
            let entry_chirho = match old_chirho {
                Some(old_chirho) => AppEntryChirho {
                    value_chirho,
                    ..old_chirho
                },
                None => AppEntryChirho {
                    heads_chirho: heads_chirho(args_chirho),
                    args_chirho,
                    path_chirho: path_chirho(args_chirho),
                    value_chirho,
                },
            };
            own_chirho.insert_chirho(entry_chirho, turned_chirho);
        } else if own_chirho.entries_chirho.is_empty() {
            cons_chirho.remove(&con_chirho.unique_chirho());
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

    /// `delTcApp`. The type constructor keeps its place.
    pub fn remove_chirho(&mut self, con_chirho: TyConChirho, args_chirho: &[TypeChirho]) {
        let Some(place_chirho) = self
            .cons_chirho
            .get(&con_chirho.unique_chirho())
            .and_then(|own_chirho| own_chirho.place_chirho(args_chirho))
        else {
            return;
        };
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        let own_chirho = cons_chirho
            .get_mut(&con_chirho.unique_chirho())
            .expect("the entry was found");
        let own_chirho = Rc::make_mut(own_chirho);
        own_chirho.entries_chirho.remove(place_chirho);
        if own_chirho.entries_chirho.is_empty() {
            cons_chirho.remove(&con_chirho.unique_chirho());
        }
    }

    /// `filterTcAppMap`.
    pub fn retain_chirho(&mut self, mut keep_chirho: impl FnMut(&A) -> bool) {
        if self.iter_chirho().all(&mut keep_chirho) {
            return;
        }
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        cons_chirho.retain(|_, own_chirho| {
            let own_chirho = Rc::make_mut(own_chirho);
            own_chirho
                .entries_chirho
                .retain(|entry_chirho| keep_chirho(&entry_chirho.value_chirho));
            !own_chirho.entries_chirho.is_empty()
        });
    }

    /// `partitionDicts` and `partitionFunEqs`: takes out something of each value, and leaves
    /// what remains, if anything does. A map that has nothing to give stays shared.
    pub fn partition_chirho<B>(
        &mut self,
        wanted_chirho: impl Fn(&A) -> bool,
        split_chirho: impl Fn(A) -> (B, Option<A>),
    ) -> Vec<B> {
        let mut taken_chirho = Vec::new();
        let found_chirho: Vec<(u32, &'static [TypeChirho])> = self
            .in_order_chirho()
            .into_iter()
            .flat_map(|(con_chirho, own_chirho)| {
                own_chirho
                    .in_order_chirho(self.order_chirho.turned_chirho)
                    .into_iter()
                    .filter(|entry_chirho| wanted_chirho(&entry_chirho.value_chirho))
                    .map(move |entry_chirho| (con_chirho, entry_chirho.args_chirho))
            })
            .collect();
        self.order_chirho.turn_chirho();
        if found_chirho.is_empty() {
            return taken_chirho;
        }
        let cons_chirho = Rc::make_mut(&mut self.cons_chirho);
        for (con_chirho, args_chirho) in found_chirho {
            let own_chirho = cons_chirho
                .get_mut(&con_chirho)
                .expect("the entries were found");
            let own_chirho = Rc::make_mut(own_chirho);
            let place_chirho = own_chirho
                .place_chirho(args_chirho)
                .expect("the entry was found");
            let (out_chirho, kept_chirho) =
                split_chirho(own_chirho.entries_chirho[place_chirho].value_chirho.clone());
            taken_chirho.push(out_chirho);
            match kept_chirho {
                Some(kept_chirho) => {
                    own_chirho.entries_chirho[place_chirho].value_chirho = kept_chirho
                }
                None => {
                    own_chirho.entries_chirho.remove(place_chirho);
                }
            }
            if own_chirho.entries_chirho.is_empty() {
                cons_chirho.remove(&con_chirho);
            }
        }
        taken_chirho
    }
}
