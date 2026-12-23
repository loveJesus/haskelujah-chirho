// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What the renamer has to know of a module that is imported, or that defines a name:
//! the parts of `ModIface` (`compiler/GHC/Unit/Module/ModIface.hs`) that hold names. For a
//! module of the libraries they are read from its interface; for a module of the program
//! they are what [`add_home_module_chirho`] was given.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use haskelujah_bootlib_chirho::interfaces_chirho as iface_chirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    FixityChirho, FixityDirectionChirho, ImportLevelChirho, IsBootChirho, ModuleChirho,
    ModuleNameChirho, NameChirho, OccNameChirho, SymbolChirho, UnitIdChirho, WarningTxtChirho,
};

use crate::checker_chirho::environment_chirho::{
    library_module_chirho, library_name_chirho, library_occ_name_chirho, library_symbol_chirho,
    load_interface_chirho, tc_warning_txt_chirho,
};
use crate::rename_chirho::reader_chirho::{AvailInfoChirho, NameEnvChirho};

/// `CompleteMatch`: the constructors of a `COMPLETE` pragma, and the type it is for if it
/// names one.
#[derive(Clone, Debug)]
pub struct CompleteMatchChirho {
    pub cm_con_likes_chirho: Vec<NameChirho>,
    pub cm_result_ty_con_chirho: Option<NameChirho>,
}

/// `ImportedModsVal`: one import declaration of a module.
#[derive(Clone, Debug)]
pub struct ImportedModsValChirho {
    /// The name after `as`, or the module's.
    pub imv_name_chirho: ModuleNameChirho,
    pub imv_span_chirho: SpanChirho,
    pub imv_is_safe_chirho: bool,
    pub imv_is_hiding_chirho: bool,
    pub imv_qualified_chirho: bool,
    pub imv_level_chirho: ImportLevelChirho,
}

/// `ImportAvails`: what the imports bring besides names.
#[derive(Clone, Default, Debug)]
pub struct ImportAvailsChirho {
    pub imp_mods_chirho: HashMap<ModuleChirho, Vec<ImportedModsValChirho>>,
    /// Modules below with orphan instances.
    pub imp_orphs_chirho: HashSet<ModuleChirho>,
    /// Modules below with family instances.
    pub imp_finsts_chirho: HashSet<ModuleChirho>,
}

impl ImportAvailsChirho {
    /// `plusImportAvails`.
    pub fn append_chirho(&mut self, other_chirho: Self) {
        for (module_chirho, by_chirho) in other_chirho.imp_mods_chirho {
            self.imp_mods_chirho
                .entry(module_chirho)
                .or_default()
                .extend(by_chirho);
        }
        self.imp_orphs_chirho.extend(other_chirho.imp_orphs_chirho);
        self.imp_finsts_chirho
            .extend(other_chirho.imp_finsts_chirho);
    }
}

/// The names of a module's interface.
#[derive(Clone, Debug)]
pub struct ModNamesChirho {
    pub mi_module_chirho: ModuleChirho,
    pub mi_boot_chirho: IsBootChirho,
    pub mi_exports_chirho: Vec<AvailInfoChirho>,
    /// `mi_fix_fn`.
    pub mi_fixities_chirho: HashMap<OccNameChirho, FixityChirho>,
    /// A warning on the module.
    pub mi_warn_all_chirho: Option<WarningTxtChirho>,
    /// Warnings on declarations, of `mi_decl_warn_fn`.
    pub mi_decl_warns_chirho: HashMap<OccNameChirho, WarningTxtChirho>,
    /// `mi_export_warn_fn`: warnings on names as this module exports them.
    pub mi_export_warns_chirho: NameEnvChirho<WarningTxtChirho>,
    pub mi_orphan_chirho: bool,
    pub mi_finsts_chirho: bool,
    pub dep_orphs_chirho: Vec<ModuleChirho>,
    pub dep_finsts_chirho: Vec<ModuleChirho>,
    pub mi_complete_matches_chirho: Vec<CompleteMatchChirho>,
}

impl ModNamesChirho {
    /// `mi_decl_warn_fn`.
    pub fn decl_warning_chirho(&self, occ_chirho: OccNameChirho) -> Option<&WarningTxtChirho> {
        self.mi_warn_all_chirho
            .as_ref()
            .or_else(|| self.mi_decl_warns_chirho.get(&occ_chirho))
    }

    fn of_library_chirho(file_chirho: &iface_chirho::ModIfaceChirho) -> Self {
        let modules_chirho = |ids_chirho: &[iface_chirho::ModuleIdChirho]| {
            ids_chirho
                .iter()
                .map(|id_chirho| library_module_chirho(*id_chirho))
                .collect()
        };
        let (mi_warn_all_chirho, declarations_chirho, exports_chirho) =
            match &file_chirho.mi_warns_chirho {
                iface_chirho::IfaceWarningsChirho::IfWarnAllChirho(warning_chirho) => (
                    Some(tc_warning_txt_chirho(warning_chirho)),
                    [].as_slice(),
                    [].as_slice(),
                ),
                iface_chirho::IfaceWarningsChirho::IfWarnSomeChirho(
                    declarations_chirho,
                    exports_chirho,
                ) => (
                    None,
                    declarations_chirho.as_slice(),
                    exports_chirho.as_slice(),
                ),
            };
        Self {
            mi_module_chirho: library_module_chirho(file_chirho.mi_module_chirho),
            mi_boot_chirho: IsBootChirho::NotBootChirho,
            mi_exports_chirho: file_chirho
                .mi_exports_chirho
                .iter()
                .map(library_avail_chirho)
                .collect(),
            mi_fixities_chirho: file_chirho
                .mi_fixities_chirho
                .iter()
                .map(|(occ_chirho, fixity_chirho)| {
                    (
                        library_occ_name_chirho(*occ_chirho),
                        library_fixity_chirho(*fixity_chirho),
                    )
                })
                .collect(),
            mi_warn_all_chirho,
            mi_decl_warns_chirho: declarations_chirho
                .iter()
                .map(|(occ_chirho, warning_chirho)| {
                    (
                        library_occ_name_chirho(*occ_chirho),
                        tc_warning_txt_chirho(warning_chirho),
                    )
                })
                .collect(),
            mi_export_warns_chirho: exports_chirho
                .iter()
                .map(|(name_chirho, warning_chirho)| {
                    (
                        library_name_chirho(*name_chirho),
                        tc_warning_txt_chirho(warning_chirho),
                    )
                })
                .collect(),
            mi_orphan_chirho: file_chirho.mi_orphan_chirho,
            mi_finsts_chirho: file_chirho.mi_finsts_chirho,
            dep_orphs_chirho: modules_chirho(&file_chirho.dep_orphs_chirho),
            dep_finsts_chirho: modules_chirho(&file_chirho.dep_finsts_chirho),
            mi_complete_matches_chirho: file_chirho
                .mi_complete_matches_chirho
                .iter()
                .map(|match_chirho| CompleteMatchChirho {
                    cm_con_likes_chirho: match_chirho
                        .constructors_chirho
                        .iter()
                        .map(|name_chirho| library_name_chirho(*name_chirho))
                        .collect(),
                    cm_result_ty_con_chirho: match_chirho.type_chirho.map(library_name_chirho),
                })
                .collect(),
        }
    }
}

fn library_avail_chirho(avail_chirho: &iface_chirho::AvailInfoChirho) -> AvailInfoChirho {
    match avail_chirho {
        iface_chirho::AvailInfoChirho::AvailChirho(name_chirho) => {
            AvailInfoChirho::AvailChirho(library_name_chirho(*name_chirho))
        }
        iface_chirho::AvailInfoChirho::AvailTcChirho(parent_chirho, pieces_chirho) => {
            AvailInfoChirho::AvailTcChirho(
                library_name_chirho(*parent_chirho),
                pieces_chirho
                    .iter()
                    .map(|name_chirho| library_name_chirho(*name_chirho))
                    .collect(),
            )
        }
    }
}

fn library_fixity_chirho(fixity_chirho: iface_chirho::FixityChirho) -> FixityChirho {
    FixityChirho {
        precedence_chirho: fixity_chirho.level_plus_one_chirho.cast_signed() - 1,
        direction_chirho: match fixity_chirho.direction_chirho {
            iface_chirho::FixityDirectionChirho::InfixLChirho => {
                FixityDirectionChirho::InfixLChirho
            }
            iface_chirho::FixityDirectionChirho::InfixRChirho => {
                FixityDirectionChirho::InfixRChirho
            }
            iface_chirho::FixityDirectionChirho::InfixNChirho => {
                FixityDirectionChirho::InfixNChirho
            }
        },
    }
}

type HomeModulesChirho = HashMap<(ModuleChirho, bool), Rc<ModNamesChirho>>;

thread_local! {
    static LIBRARY_MODULES_CHIRHO: RefCell<HashMap<ModuleChirho, Rc<ModNamesChirho>>> =
        RefCell::default();
    static HOME_MODULES_CHIRHO: RefCell<HomeModulesChirho> = RefCell::default();
    static EXPOSED_CHIRHO: ExposedChirho = ExposedChirho::of_library_chirho();
}

/// Makes a module of the program importable.
pub fn add_home_module_chirho(names_chirho: ModNamesChirho) {
    let key_chirho = (
        names_chirho.mi_module_chirho,
        names_chirho.mi_boot_chirho == IsBootChirho::IsBootChirho,
    );
    HOME_MODULES_CHIRHO.with(|home_chirho| {
        home_chirho
            .borrow_mut()
            .insert(key_chirho, Rc::new(names_chirho));
    });
}

/// Forgets the modules of the program.
pub fn clear_home_modules_chirho() {
    HOME_MODULES_CHIRHO.with(|home_chirho| home_chirho.borrow_mut().clear());
}

/// `loadInterfaceForModule`: the names of a module that is known to exist, itself rather
/// than its `.hs-boot` file if both are there.
pub fn module_names_chirho(module_chirho: ModuleChirho) -> Option<Rc<ModNamesChirho>> {
    home_module_chirho(module_chirho, IsBootChirho::NotBootChirho)
        .or_else(|| home_module_chirho(module_chirho, IsBootChirho::IsBootChirho))
        .or_else(|| library_module_names_chirho(module_chirho))
}

fn home_module_chirho(
    module_chirho: ModuleChirho,
    boot_chirho: IsBootChirho,
) -> Option<Rc<ModNamesChirho>> {
    HOME_MODULES_CHIRHO.with(|home_chirho| {
        home_chirho
            .borrow()
            .get(&(module_chirho, boot_chirho == IsBootChirho::IsBootChirho))
            .cloned()
    })
}

fn library_module_names_chirho(module_chirho: ModuleChirho) -> Option<Rc<ModNamesChirho>> {
    LIBRARY_MODULES_CHIRHO.with(|modules_chirho| {
        if let Some(names_chirho) = modules_chirho.borrow().get(&module_chirho) {
            return Some(names_chirho.clone());
        }
        let names_chirho = Rc::new(ModNamesChirho::of_library_chirho(load_interface_chirho(
            module_chirho,
        )?));
        modules_chirho
            .borrow_mut()
            .insert(module_chirho, names_chirho.clone());
        Some(names_chirho)
    })
}

/// The modules of the libraries, by the name a source imports them with: the package, the
/// module, and whether the package has it from another one.
struct ExposedChirho {
    by_name_chirho: HashMap<ModuleNameChirho, Vec<(SymbolChirho, ModuleChirho, bool)>>,
}

impl ExposedChirho {
    fn of_library_chirho() -> Self {
        let file_chirho = iface_chirho::LibraryInterfacesChirho::embedded_chirho();
        let mut by_name_chirho: HashMap<_, Vec<_>> = HashMap::new();
        for id_chirho in file_chirho.interface_modules_chirho() {
            let module_chirho = library_module_chirho(id_chirho);
            by_name_chirho
                .entry(module_chirho.name_chirho)
                .or_default()
                .push((module_chirho.unit_chirho.0, module_chirho, false));
        }
        for package_chirho in file_chirho.packages_chirho() {
            for (name_chirho, id_chirho) in &package_chirho.reexports_chirho {
                by_name_chirho
                    .entry(ModuleNameChirho(library_symbol_chirho(*name_chirho)))
                    .or_default()
                    .push((
                        library_symbol_chirho(package_chirho.name_chirho),
                        library_module_chirho(*id_chirho),
                        true,
                    ));
            }
        }
        Self { by_name_chirho }
    }
}

/// Why an import finds no module: `FindResult`.
#[derive(Clone, Debug)]
pub enum FindModuleErrorChirho {
    NotFoundChirho,
    /// `FoundMultiple`: the packages that have it.
    SeveralChirho(Vec<SymbolChirho>),
}

/// The one package that comes with GHC and is hidden until it is asked for.
const HIDDEN_PACKAGE_CHIRHO: &str = "ghc";

/// `findImportedModule`: the module an import means: one of the program, or one that a
/// package exposes, itself or from another package.
pub fn find_module_chirho(
    home_unit_chirho: UnitIdChirho,
    name_chirho: ModuleNameChirho,
    package_chirho: Option<SymbolChirho>,
    boot_chirho: IsBootChirho,
) -> Result<Rc<ModNamesChirho>, FindModuleErrorChirho> {
    let this_chirho = package_chirho.is_none_or(|package_chirho| {
        &*package_chirho == "this" || package_chirho == home_unit_chirho.0
    });
    if this_chirho {
        let module_chirho = ModuleChirho {
            unit_chirho: home_unit_chirho,
            name_chirho,
        };
        let found_chirho = home_module_chirho(module_chirho, boot_chirho);
        if let Some(found_chirho) = found_chirho {
            return Ok(found_chirho);
        }
    }
    EXPOSED_CHIRHO.with(|exposed_chirho| {
        let mut found_chirho: Vec<(SymbolChirho, ModuleChirho)> = exposed_chirho
            .by_name_chirho
            .get(&name_chirho)
            .into_iter()
            .flatten()
            .filter(|(unit_chirho, module_chirho, is_reexport_chirho)| {
                let is_visible_chirho = match package_chirho {
                    Some(package_chirho) => *unit_chirho == package_chirho,
                    None => unit_chirho.text_chirho() != HIDDEN_PACKAGE_CHIRHO,
                };
                is_visible_chirho
                    && (*is_reexport_chirho
                        || load_interface_chirho(*module_chirho)
                            .is_some_and(|file_chirho| file_chirho.exposed_chirho))
            })
            .map(|(unit_chirho, module_chirho, _)| (*unit_chirho, *module_chirho))
            .collect();
        found_chirho.sort_by_key(|(_, module_chirho)| *module_chirho);
        found_chirho.dedup_by_key(|(_, module_chirho)| *module_chirho);
        match found_chirho.as_slice() {
            [] => Err(FindModuleErrorChirho::NotFoundChirho),
            [(_, module_chirho)] => library_module_names_chirho(*module_chirho)
                .ok_or(FindModuleErrorChirho::NotFoundChirho),
            several_chirho => Err(FindModuleErrorChirho::SeveralChirho(
                several_chirho
                    .iter()
                    .map(|(unit_chirho, _)| *unit_chirho)
                    .collect(),
            )),
        }
    })
}
