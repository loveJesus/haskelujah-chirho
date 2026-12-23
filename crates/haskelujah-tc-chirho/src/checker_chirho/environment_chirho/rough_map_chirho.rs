// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Instances by the type constructors at the heads of their arguments, which rules most of
//! them out before any matching: `compiler/GHC/Core/RoughMap.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::collections::HashMap;

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use crate::checker_chirho::things_chirho::{TyConChirho, TyConKeyChirho};
use crate::checker_chirho::types_chirho::{
    TypeChirho, TypeNodeChirho, core_full_view_chirho, split_app_tys_chirho,
    split_ty_con_app_maybe_chirho,
};

/// `RoughMatchTc`: the head of an argument in an instance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoughMatchTcChirho {
    KnownTcChirho(NameChirho),
    /// A variable, or something else that may turn out to be anything.
    WildCardChirho,
}

/// `RoughMatchLookupTc`: the head of an argument that is looked up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoughMatchLookupTcChirho {
    KnownTcChirho(NameChirho),
    /// A variable or a type family: only an instance with a variable there matches now, but
    /// any may match later.
    NoKnownTcChirho,
    WildCardChirho,
}

/// `instanceCantMatch`: two arguments have different heads.
pub fn instance_cant_match_chirho(
    left_chirho: &[RoughMatchTcChirho],
    right_chirho: &[RoughMatchTcChirho],
) -> bool {
    left_chirho.iter().zip(right_chirho).any(|pair_chirho| {
        matches!(pair_chirho, (
            RoughMatchTcChirho::KnownTcChirho(l_chirho),
            RoughMatchTcChirho::KnownTcChirho(r_chirho),
        ) if l_chirho != r_chirho)
    })
}

/// `typeToRoughMatchTc`.
pub fn type_to_rough_match_tc_chirho(type_chirho: TypeChirho) -> RoughMatchTcChirho {
    match split_ty_con_app_maybe_chirho(type_chirho) {
        Some((con_chirho, _)) if !con_chirho.is_type_family_ty_con_chirho() => {
            RoughMatchTcChirho::KnownTcChirho(rough_match_ty_con_name_chirho(con_chirho))
        }
        _ => RoughMatchTcChirho::WildCardChirho,
    }
}

/// `roughMatchTcs`.
pub fn rough_match_tcs_chirho(types_chirho: &[TypeChirho]) -> Vec<RoughMatchTcChirho> {
    types_chirho
        .iter()
        .copied()
        .map(type_to_rough_match_tc_chirho)
        .collect()
}

/// `typeToRoughMatchLookupTc`.
pub fn type_to_rough_match_lookup_tc_chirho(type_chirho: TypeChirho) -> RoughMatchLookupTcChirho {
    let (head_chirho, _) = split_app_tys_chirho(core_full_view_chirho(type_chirho));
    match head_chirho.node_chirho() {
        TypeNodeChirho::TyVarTyChirho(_) => RoughMatchLookupTcChirho::NoKnownTcChirho,
        TypeNodeChirho::TyConAppChirho(con_chirho, _) => {
            if con_chirho.is_type_family_ty_con_chirho() {
                RoughMatchLookupTcChirho::NoKnownTcChirho
            } else {
                RoughMatchLookupTcChirho::KnownTcChirho(rough_match_ty_con_name_chirho(con_chirho))
            }
        }
        _ => RoughMatchLookupTcChirho::WildCardChirho,
    }
}

/// `roughMatchTcsLookup`.
pub fn rough_match_tcs_lookup_chirho(types_chirho: &[TypeChirho]) -> Vec<RoughMatchLookupTcChirho> {
    types_chirho
        .iter()
        .copied()
        .map(type_to_rough_match_lookup_tc_chirho)
        .collect()
}

/// `roughMatchTyConName`: `TYPE` and `CONSTRAINT` count as one, since a type of one kind and
/// one of the other are not apart.
fn rough_match_ty_con_name_chirho(con_chirho: TyConChirho) -> NameChirho {
    if con_chirho.has_key_chirho(TyConKeyChirho::ConstraintPrimKeyChirho) {
        TyConKeyChirho::TypePrimKeyChirho.name_chirho()
    } else {
        con_chirho.name_chirho()
    }
}

/// Which instances [`RoughMapChirho::lookup_chirho`] is to give.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoughLookupChirho {
    /// Those that may match the arguments as they are.
    MatchesChirho,
    /// Those that may match them once more is known: all of the former are among them.
    UnifiersChirho,
}

/// `RoughMap`.
#[derive(Debug)]
pub struct RoughMapChirho<T> {
    /// What has no more arguments, in the order it was added.
    here_chirho: Vec<T>,
    places_chirho: HashMap<NameChirho, usize>,
    known_chirho: Vec<RoughMapChirho<T>>,
    wild_chirho: Option<Box<RoughMapChirho<T>>>,
}

impl<T> Default for RoughMapChirho<T> {
    fn default() -> Self {
        Self {
            here_chirho: Vec::new(),
            places_chirho: HashMap::new(),
            known_chirho: Vec::new(),
            wild_chirho: None,
        }
    }
}

impl<T: Copy> RoughMapChirho<T> {
    /// `insertRM`.
    pub fn insert_chirho(&mut self, key_chirho: &[RoughMatchTcChirho], value_chirho: T) {
        match key_chirho {
            [] => self.here_chirho.push(value_chirho),
            [
                RoughMatchTcChirho::KnownTcChirho(name_chirho),
                rest_chirho @ ..,
            ] => {
                let place_chirho = *self.places_chirho.entry(*name_chirho).or_insert_with(|| {
                    self.known_chirho.push(Self::default());
                    self.known_chirho.len() - 1
                });
                self.known_chirho[place_chirho].insert_chirho(rest_chirho, value_chirho);
            }
            [RoughMatchTcChirho::WildCardChirho, rest_chirho @ ..] => self
                .wild_chirho
                .get_or_insert_default()
                .insert_chirho(rest_chirho, value_chirho),
        }
    }

    /// `lookupRM'`, one half of what it gives at a time.
    pub fn lookup_chirho(
        &self,
        key_chirho: &[RoughMatchLookupTcChirho],
        wanted_chirho: RoughLookupChirho,
    ) -> Vec<T> {
        let mut found_chirho = Vec::new();
        self.collect_chirho(key_chirho, wanted_chirho, &mut found_chirho);
        found_chirho
    }

    fn collect_chirho(
        &self,
        key_chirho: &[RoughMatchLookupTcChirho],
        wanted_chirho: RoughLookupChirho,
        found_chirho: &mut Vec<T>,
    ) {
        let Some((head_chirho, rest_chirho)) = key_chirho.split_first() else {
            self.elems_into_chirho(found_chirho);
            return;
        };
        found_chirho.extend(self.here_chirho.iter().rev());
        if let Some(wild_chirho) = &self.wild_chirho {
            wild_chirho.collect_chirho(rest_chirho, wanted_chirho, found_chirho);
        }
        let known_chirho = match (head_chirho, wanted_chirho) {
            (RoughMatchLookupTcChirho::KnownTcChirho(name_chirho), _) => {
                match self.places_chirho.get(name_chirho) {
                    Some(place_chirho) => std::slice::from_ref(&self.known_chirho[*place_chirho]),
                    None => &[],
                }
            }
            (RoughMatchLookupTcChirho::NoKnownTcChirho, RoughLookupChirho::MatchesChirho) => &[],
            _ => &self.known_chirho[..],
        };
        for map_chirho in known_chirho {
            map_chirho.collect_chirho(rest_chirho, wanted_chirho, found_chirho);
        }
    }

    /// `elemsRM`.
    pub fn elems_chirho(&self) -> Vec<T> {
        let mut found_chirho = Vec::new();
        self.elems_into_chirho(&mut found_chirho);
        found_chirho
    }

    fn elems_into_chirho(&self, found_chirho: &mut Vec<T>) {
        found_chirho.extend(self.here_chirho.iter().rev());
        for map_chirho in &self.known_chirho {
            map_chirho.elems_into_chirho(found_chirho);
        }
        if let Some(wild_chirho) = &self.wild_chirho {
            wild_chirho.elems_into_chirho(found_chirho);
        }
    }
}
