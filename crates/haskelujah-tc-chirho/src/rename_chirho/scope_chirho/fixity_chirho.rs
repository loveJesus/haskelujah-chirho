// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Fixities: `compiler/GHC/Rename/Fixity.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;
use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::{
    FixityChirho, FixityDirectionChirho, LChirho, NameChirho, SymbolChirho,
};

use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::environment_chirho::FixItemChirho;
use crate::rename_chirho::import_chirho::module_names_chirho;

/// `MiniFixityEnv`: the fixity declarations of one group of bindings, by what they spell.
#[derive(Clone, Default, Debug)]
pub struct MiniFixityEnvChirho {
    pub data_level_chirho: HashMap<SymbolChirho, LChirho<FixityChirho>>,
    pub type_level_chirho: HashMap<SymbolChirho, LChirho<FixityChirho>>,
}

impl MiniFixityEnvChirho {
    /// `lookupMiniFixityEnv`.
    pub fn lookup_chirho(&self, name_chirho: NameChirho) -> Option<FixityChirho> {
        let occ_chirho = name_chirho.occ_chirho();
        if occ_chirho.space_chirho.is_value_level_chirho() {
            &self.data_level_chirho
        } else {
            &self.type_level_chirho
        }
        .get(&occ_chirho.text_chirho)
        .map(|fixity_chirho| fixity_chirho.node_chirho)
    }

    /// The items for these names, as `extendFixityEnv` takes them.
    pub fn items_chirho(
        &self,
        names_chirho: impl IntoIterator<Item = NameChirho>,
    ) -> Vec<(NameChirho, FixItemChirho)> {
        names_chirho
            .into_iter()
            .filter_map(|name_chirho| {
                Some((
                    name_chirho,
                    FixItemChirho {
                        occ_chirho: name_chirho.occ_chirho(),
                        fixity_chirho: self.lookup_chirho(name_chirho)?,
                    },
                ))
            })
            .collect()
    }
}

impl TcMChirho<'_> {
    /// `addLocalFixities`.
    pub fn add_local_fixities_chirho<T>(
        self,
        fixities_chirho: &MiniFixityEnvChirho,
        names_chirho: &[NameChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        let items_chirho = fixities_chirho.items_chirho(names_chirho.iter().copied());
        if items_chirho.is_empty() {
            return action_chirho(self);
        }
        let mut rn_chirho = self.rn_gbl_chirho().clone();
        Rc::make_mut(&mut rn_chirho.tcg_fix_env_chirho).extend(items_chirho);
        self.with_rn_gbl_chirho(rn_chirho, action_chirho)
    }

    /// `lookupFixityRn`.
    pub fn lookup_fixity_chirho(self, name_chirho: NameChirho) -> FixityChirho {
        self.lookup_fixity_maybe_chirho(name_chirho)
            .unwrap_or(FixityChirho::DEFAULT_CHIRHO)
    }

    /// `lookupFixityRn_help`: nothing if none is declared.
    pub fn lookup_fixity_maybe_chirho(self, name_chirho: NameChirho) -> Option<FixityChirho> {
        if name_chirho.is_unbound_chirho() {
            // The lowest, so that nothing else seems wrong because of it.
            return Some(FixityChirho {
                precedence_chirho: 0,
                direction_chirho: FixityDirectionChirho::InfixLChirho,
            });
        }
        if let Some(item_chirho) = self.rn_gbl_chirho().tcg_fix_env_chirho.get(&name_chirho) {
            return Some(item_chirho.fixity_chirho);
        }
        if name_chirho.is_local_or_from_chirho(self.module_chirho()) {
            return None;
        }
        module_names_chirho(name_chirho.module_chirho()?)?
            .mi_fixities_chirho
            .get(&name_chirho.occ_chirho())
            .copied()
    }
}
