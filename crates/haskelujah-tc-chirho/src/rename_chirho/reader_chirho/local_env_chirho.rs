// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names bound inside a declaration: `LocalRdrEnv` (`compiler/GHC/Types/Name/Reader.hs`)
//! with the Template Haskell levels of `ThBindEnv`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho, RdrNameChirho};

use super::gre_chirho::ThLevelIndexChirho;

/// Every scope extends the one around it, so an environment is a list that inner scopes
/// share the tail of. Copying one costs a reference count.
#[derive(Clone, Debug, Default)]
pub struct LocalRdrEnvChirho(Option<Rc<NodeChirho>>);

#[derive(Debug)]
struct NodeChirho {
    entry_chirho: EntryChirho,
    outer_chirho: LocalRdrEnvChirho,
}

#[derive(Clone, Copy, Debug)]
enum EntryChirho {
    BoundChirho(NameChirho, ThLevelIndexChirho),
    /// From here on the spelling does not mean what an outer scope bound.
    HiddenChirho(OccNameChirho),
}

impl Drop for LocalRdrEnvChirho {
    /// One node after the other: a long list would otherwise need a deep stack.
    fn drop(&mut self) {
        let mut next_chirho = self.0.take();
        while let Some(node_chirho) = next_chirho {
            next_chirho = match Rc::try_unwrap(node_chirho) {
                Ok(mut node_chirho) => node_chirho.outer_chirho.0.take(),
                Err(_) => None,
            };
        }
    }
}

impl LocalRdrEnvChirho {
    fn with_entry_chirho(self, entry_chirho: EntryChirho) -> Self {
        Self(Some(Rc::new(NodeChirho {
            entry_chirho,
            outer_chirho: self,
        })))
    }

    /// `extendLocalRdrEnvList`.
    #[must_use]
    pub fn with_names_chirho(
        self,
        names_chirho: &[NameChirho],
        level_chirho: ThLevelIndexChirho,
    ) -> Self {
        names_chirho.iter().fold(self, |env_chirho, name_chirho| {
            env_chirho.with_entry_chirho(EntryChirho::BoundChirho(*name_chirho, level_chirho))
        })
    }

    /// `minusLocalRdrEnvList`.
    #[must_use]
    pub fn hiding_chirho(self, occs_chirho: impl IntoIterator<Item = OccNameChirho>) -> Self {
        occs_chirho
            .into_iter()
            .fold(self, |env_chirho, occ_chirho| {
                env_chirho.with_entry_chirho(EntryChirho::HiddenChirho(occ_chirho))
            })
    }

    fn entries_chirho(&self) -> impl Iterator<Item = EntryChirho> + '_ {
        std::iter::successors(self.0.as_deref(), |node_chirho| {
            node_chirho.outer_chirho.0.as_deref()
        })
        .map(|node_chirho| node_chirho.entry_chirho)
    }

    /// `lookupLocalRdrOcc`.
    pub fn lookup_occ_chirho(&self, occ_chirho: OccNameChirho) -> Option<NameChirho> {
        for entry_chirho in self.entries_chirho() {
            match entry_chirho {
                EntryChirho::BoundChirho(name_chirho, _)
                    if name_chirho.occ_chirho() == occ_chirho =>
                {
                    return Some(name_chirho);
                }
                EntryChirho::HiddenChirho(hidden_chirho) if hidden_chirho == occ_chirho => {
                    return None;
                }
                _ => {}
            }
        }
        None
    }

    /// `lookupLocalRdrEnv`.
    pub fn lookup_chirho(&self, rdr_chirho: RdrNameChirho) -> Option<NameChirho> {
        match rdr_chirho {
            RdrNameChirho::UnqualChirho(occ_chirho) => self.lookup_occ_chirho(occ_chirho),
            RdrNameChirho::ExactChirho(name_chirho) => {
                self.has_name_chirho(name_chirho).then_some(name_chirho)
            }
            RdrNameChirho::QualChirho(..) | RdrNameChirho::OrigChirho(..) => None,
        }
    }

    /// `elemLocalRdrEnv`.
    pub fn has_chirho(&self, rdr_chirho: RdrNameChirho) -> bool {
        self.lookup_chirho(rdr_chirho).is_some()
    }

    /// `inLocalRdrEnvScope`.
    pub fn has_name_chirho(&self, name_chirho: NameChirho) -> bool {
        self.level_of_chirho(name_chirho).is_some()
    }

    /// `lookupNameEnv` of `tcl_th_bndrs`, for a name bound inside a declaration.
    pub fn level_of_chirho(&self, name_chirho: NameChirho) -> Option<ThLevelIndexChirho> {
        self.entries_chirho()
            .find_map(|entry_chirho| match entry_chirho {
                EntryChirho::BoundChirho(bound_chirho, level_chirho)
                    if bound_chirho == name_chirho =>
                {
                    Some(level_chirho)
                }
                _ => None,
            })
    }
}
