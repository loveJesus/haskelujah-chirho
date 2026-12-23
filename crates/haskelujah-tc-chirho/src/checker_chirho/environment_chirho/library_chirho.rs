// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names of the libraries' interface file as the checker's own. Each is made the first
//! time it is asked for: a program needs few of the file's tens of thousands.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::OnceCell;
use std::collections::HashMap;

use haskelujah_bootlib_chirho::interfaces_chirho as iface_chirho;
use haskelujah_syntax_chirho::hs_chirho::{
    ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho, SymbolChirho, external_name_chirho,
};
use iface_chirho::{
    InterfaceNameSpaceChirho, InterfaceOccNameChirho, LibraryInterfacesChirho, ModuleIdChirho,
    NameIdChirho, StringIdChirho,
};

struct LibraryNamesChirho {
    file_chirho: &'static LibraryInterfacesChirho,
    symbols_chirho: Vec<OnceCell<SymbolChirho>>,
    names_chirho: Vec<OnceCell<NameChirho>>,
    modules_chirho: Vec<OnceCell<ModuleChirho>>,
    /// Those with an interface in the file.
    module_ids_chirho: OnceCell<HashMap<ModuleChirho, ModuleIdChirho>>,
}

thread_local! {
    static LIBRARY_CHIRHO: LibraryNamesChirho = {
        let file_chirho = LibraryInterfacesChirho::embedded_chirho();
        LibraryNamesChirho {
            file_chirho,
            symbols_chirho: vec![OnceCell::new(); file_chirho.string_count_chirho()],
            names_chirho: vec![OnceCell::new(); file_chirho.names_chirho().len()],
            modules_chirho: vec![OnceCell::new(); file_chirho.modules_chirho().len()],
            module_ids_chirho: OnceCell::new(),
        }
    };
}

impl LibraryNamesChirho {
    fn symbol_chirho(&self, string_chirho: StringIdChirho) -> SymbolChirho {
        *self.symbols_chirho[string_chirho.index_chirho()]
            .get_or_init(|| self.file_chirho.string_chirho(string_chirho).into())
    }

    fn module_chirho(&self, module_chirho: ModuleIdChirho) -> ModuleChirho {
        *self.modules_chirho[module_chirho.index_chirho()].get_or_init(|| {
            let entry_chirho = self.file_chirho.module_chirho(module_chirho);
            let package_chirho =
                &self.file_chirho.packages_chirho()[entry_chirho.package_chirho.index_chirho()];
            ModuleChirho::new_chirho(
                self.file_chirho.string_chirho(package_chirho.name_chirho),
                self.file_chirho.string_chirho(entry_chirho.name_chirho),
            )
        })
    }

    fn occ_name_chirho(&self, occ_chirho: InterfaceOccNameChirho) -> OccNameChirho {
        let space_chirho = match occ_chirho.space_chirho {
            InterfaceNameSpaceChirho::VarNameChirho => NameSpaceChirho::VarNameChirho,
            InterfaceNameSpaceChirho::FldNameChirho(parent_chirho) => {
                NameSpaceChirho::FldNameChirho {
                    parent_chirho: self.symbol_chirho(parent_chirho),
                }
            }
            InterfaceNameSpaceChirho::DataNameChirho => NameSpaceChirho::DataNameChirho,
            InterfaceNameSpaceChirho::TvNameChirho => NameSpaceChirho::TvNameChirho,
            InterfaceNameSpaceChirho::TcClsNameChirho => NameSpaceChirho::TcClsNameChirho,
        };
        OccNameChirho::new_chirho(space_chirho, self.symbol_chirho(occ_chirho.text_chirho))
    }
}

/// A spelling of the file.
pub fn library_symbol_chirho(string_chirho: StringIdChirho) -> SymbolChirho {
    LIBRARY_CHIRHO.with(|library_chirho| library_chirho.symbol_chirho(string_chirho))
}

pub fn library_occ_name_chirho(occ_chirho: InterfaceOccNameChirho) -> OccNameChirho {
    LIBRARY_CHIRHO.with(|library_chirho| library_chirho.occ_name_chirho(occ_chirho))
}

/// A module the file mentions.
pub fn library_module_chirho(module_chirho: ModuleIdChirho) -> ModuleChirho {
    LIBRARY_CHIRHO.with(|library_chirho| library_chirho.module_chirho(module_chirho))
}

/// A name of the file, the one the parser and the renamer have for the same thing.
pub fn library_name_chirho(name_chirho: NameIdChirho) -> NameChirho {
    LIBRARY_CHIRHO.with(|library_chirho| {
        *library_chirho.names_chirho[name_chirho.index_chirho()].get_or_init(|| {
            let entry_chirho = library_chirho.file_chirho.name_chirho(name_chirho);
            external_name_chirho(
                library_chirho.module_chirho(entry_chirho.module_chirho),
                library_chirho.occ_name_chirho(entry_chirho.occ_chirho),
            )
        })
    })
}

/// Which of the file's interfaces is a module's, if one is.
pub fn library_module_id_chirho(module_chirho: ModuleChirho) -> Option<ModuleIdChirho> {
    LIBRARY_CHIRHO.with(|library_chirho| {
        library_chirho
            .module_ids_chirho
            .get_or_init(|| {
                library_chirho
                    .file_chirho
                    .interface_modules_chirho()
                    .map(|id_chirho| (library_chirho.module_chirho(id_chirho), id_chirho))
                    .collect()
            })
            .get(&module_chirho)
            .copied()
    })
}
