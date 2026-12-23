// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What a module exports, a type or class with its children: `AvailInfo`
//! (`compiler/GHC/Types/Avail.hs`), and how it corresponds to things in scope.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::cmp::Ordering;
use std::collections::HashMap;

use haskelujah_syntax_chirho::hs_chirho::NameChirho;

use super::gre_chirho::GreChirho;
use super::name_set_chirho::{NameEnvChirho, NameSetChirho};

/// `AvailInfo`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AvailInfoChirho {
    AvailChirho(NameChirho),
    /// A type or class and which of its children are exported. The type itself is the first
    /// of the list if it is exported too.
    AvailTcChirho(NameChirho, Vec<NameChirho>),
}

impl AvailInfoChirho {
    /// `availName`.
    pub fn name_chirho(&self) -> NameChirho {
        match self {
            Self::AvailChirho(name_chirho) | Self::AvailTcChirho(name_chirho, _) => *name_chirho,
        }
    }

    /// `availNames`.
    pub fn names_chirho(&self) -> &[NameChirho] {
        match self {
            Self::AvailChirho(name_chirho) => std::slice::from_ref(name_chirho),
            Self::AvailTcChirho(_, names_chirho) => names_chirho,
        }
    }

    /// `availExportsDecl`.
    pub fn exports_decl_chirho(&self) -> bool {
        match self {
            Self::AvailChirho(_) => true,
            Self::AvailTcChirho(name_chirho, names_chirho) => {
                names_chirho.first() == Some(name_chirho)
            }
        }
    }

    /// `availSubordinateNames`.
    pub fn subordinate_names_chirho(&self) -> &[NameChirho] {
        match self {
            Self::AvailChirho(_) => &[],
            Self::AvailTcChirho(_, names_chirho) if self.exports_decl_chirho() => {
                &names_chirho[1..]
            }
            Self::AvailTcChirho(_, names_chirho) => names_chirho,
        }
    }

    /// `availParent`: what the names of a type or class have as their parent.
    pub fn parent_of_chirho(&self, name_chirho: NameChirho) -> Option<NameChirho> {
        match self {
            Self::AvailTcChirho(parent_chirho, _) if *parent_chirho != name_chirho => {
                Some(*parent_chirho)
            }
            _ => None,
        }
    }

    /// `stableAvailCmp`.
    pub fn stable_cmp_chirho(&self, other_chirho: &Self) -> Ordering {
        match (self, other_chirho) {
            (Self::AvailChirho(a_chirho), Self::AvailChirho(b_chirho)) => {
                a_chirho.stable_cmp_chirho(*b_chirho)
            }
            (Self::AvailChirho(_), Self::AvailTcChirho(..)) => Ordering::Less,
            (Self::AvailTcChirho(..), Self::AvailChirho(_)) => Ordering::Greater,
            (
                Self::AvailTcChirho(a_chirho, a_names_chirho),
                Self::AvailTcChirho(b_chirho, b_names_chirho),
            ) => a_chirho.stable_cmp_chirho(*b_chirho).then_with(|| {
                a_names_chirho
                    .iter()
                    .zip(b_names_chirho)
                    .map(|(a_chirho, b_chirho)| a_chirho.stable_cmp_chirho(*b_chirho))
                    .find(|order_chirho| order_chirho.is_ne())
                    .unwrap_or_else(|| a_names_chirho.len().cmp(&b_names_chirho.len()))
            }),
        }
    }

    /// `plusAvail` of two exports of one thing.
    #[must_use]
    pub fn plus_chirho(self, other_chirho: Self) -> Self {
        let (Self::AvailTcChirho(name_chirho, mine_chirho), Self::AvailTcChirho(_, theirs_chirho)) =
            (&self, &other_chirho)
        else {
            return self;
        };
        let has_self_chirho =
            mine_chirho.first() == Some(name_chirho) || theirs_chirho.first() == Some(name_chirho);
        let mut names_chirho = Vec::with_capacity(mine_chirho.len() + theirs_chirho.len());
        if has_self_chirho {
            names_chirho.push(*name_chirho);
        }
        for child_chirho in mine_chirho.iter().chain(theirs_chirho) {
            if !names_chirho.contains(child_chirho) {
                names_chirho.push(*child_chirho);
            }
        }
        Self::AvailTcChirho(*name_chirho, names_chirho)
    }

    /// `trimAvail`: only this name of it.
    #[must_use]
    pub fn trimmed_chirho(&self, name_chirho: NameChirho) -> Self {
        match self {
            Self::AvailChirho(own_chirho) => Self::AvailChirho(*own_chirho),
            Self::AvailTcChirho(parent_chirho, _) => {
                Self::AvailTcChirho(*parent_chirho, vec![name_chirho])
            }
        }
    }

    /// `filterAvail`.
    pub fn filtered_chirho(&self, keep_chirho: impl Fn(NameChirho) -> bool) -> Option<Self> {
        match self {
            Self::AvailChirho(name_chirho) => {
                keep_chirho(*name_chirho).then_some(Self::AvailChirho(*name_chirho))
            }
            Self::AvailTcChirho(parent_chirho, names_chirho) => {
                let kept_chirho: Vec<_> = names_chirho
                    .iter()
                    .copied()
                    .filter(|name_chirho| keep_chirho(*name_chirho))
                    .collect();
                (!kept_chirho.is_empty())
                    .then_some(Self::AvailTcChirho(*parent_chirho, kept_chirho))
            }
        }
    }

    /// `availFromGRE`.
    pub fn of_gre_chirho(gre_chirho: &GreChirho) -> Self {
        let name_chirho = gre_chirho.gre_name_chirho;
        match gre_chirho.gre_par_chirho {
            Some(parent_chirho) => Self::AvailTcChirho(parent_chirho, vec![name_chirho]),
            None if name_chirho.occ_chirho().space_chirho.is_tc_cls_chirho() => {
                Self::AvailTcChirho(name_chirho, vec![name_chirho])
            }
            None => Self::AvailChirho(name_chirho),
        }
    }
}

/// `availsToNameSet`.
pub fn avails_to_name_set_chirho(avails_chirho: &[AvailInfoChirho]) -> NameSetChirho {
    avails_chirho
        .iter()
        .flat_map(AvailInfoChirho::names_chirho)
        .copied()
        .collect()
}

/// `nubAvails`: one entry for each thing, in the order of the first.
pub fn nub_avails_chirho(
    avails_chirho: impl IntoIterator<Item = AvailInfoChirho>,
) -> Vec<AvailInfoChirho> {
    let mut places_chirho: NameEnvChirho<usize> = HashMap::default();
    let mut nubbed_chirho: Vec<AvailInfoChirho> = Vec::new();
    for avail_chirho in avails_chirho {
        match places_chirho.get(&avail_chirho.name_chirho()) {
            Some(place_chirho) => {
                let known_chirho = nubbed_chirho[*place_chirho].clone();
                nubbed_chirho[*place_chirho] = known_chirho.plus_chirho(avail_chirho);
            }
            None => {
                places_chirho.insert(avail_chirho.name_chirho(), nubbed_chirho.len());
                nubbed_chirho.push(avail_chirho);
            }
        }
    }
    nubbed_chirho
}

/// `sortAvails`: in an order that does not depend on which name was made first.
pub fn sort_avails_chirho(mut avails_chirho: Vec<AvailInfoChirho>) -> Vec<AvailInfoChirho> {
    for avail_chirho in &mut avails_chirho {
        let skip_chirho = usize::from(avail_chirho.exports_decl_chirho());
        if let AvailInfoChirho::AvailTcChirho(_, names_chirho) = avail_chirho {
            names_chirho[skip_chirho..]
                .sort_by(|a_chirho, b_chirho| a_chirho.stable_cmp_chirho(*b_chirho));
        }
    }
    avails_chirho.sort_by(AvailInfoChirho::stable_cmp_chirho);
    avails_chirho
}

/// `gresToAvailInfo`.
pub fn gres_to_avails_chirho<'a>(
    gres_chirho: impl IntoIterator<Item = &'a GreChirho>,
) -> Vec<AvailInfoChirho> {
    let mut done_chirho = NameSetChirho::default();
    nub_avails_chirho(
        gres_chirho
            .into_iter()
            .filter(|gre_chirho| done_chirho.insert_chirho(gre_chirho.gre_name_chirho))
            .map(AvailInfoChirho::of_gre_chirho)
            .collect::<Vec<_>>(),
    )
}
