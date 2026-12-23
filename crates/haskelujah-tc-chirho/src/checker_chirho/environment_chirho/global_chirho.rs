// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What every global name stands for: `lookupGlobal` and the external package state of
//! `compiler/GHC/Iface/Load.hs`.
//!
//! A library module's interface is read when a name of it, or its instances, are first
//! wanted; a declaration is converted when its name is. The modules of the program being
//! checked are added by whoever checks them, and forgotten before the next program.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use std::cell::RefCell;
use std::collections::HashMap;

use haskelujah_bootlib_chirho::interfaces_chirho::{
    DeclIndexChirho, IfaceDeclChirho, LibraryInterfacesChirho, ModIfaceChirho, ModuleIdChirho,
};
use haskelujah_syntax_chirho::hs_chirho::{ModuleChirho, NameChirho};

use super::fam_inst_env_chirho::FamInstEnvChirho;
use super::iface_to_core_chirho::{
    tc_iface_decl_chirho, tc_iface_fam_inst_chirho, tc_iface_inst_chirho,
};
use super::inst_env_chirho::InstEnvChirho;
use super::library_chirho::{library_module_id_chirho, library_name_chirho};
use crate::checker_chirho::things_chirho::{
    ClassChirho, ConLikeChirho, DataConChirho, IdChirho, TyConChirho, TyThingChirho,
};

#[derive(Default)]
struct GlobalChirho {
    home_chirho: HashMap<NameChirho, TyThingChirho>,
    library_chirho: HashMap<NameChirho, TyThingChirho>,
    interfaces_chirho: HashMap<ModuleIdChirho, &'static ModIfaceChirho>,
    /// Where the names of the interfaces read so far are declared.
    declarations_chirho: HashMap<NameChirho, &'static DeclIndexChirho>,
    instances_chirho: InstEnvChirho,
    family_instances_chirho: FamInstEnvChirho,
}

thread_local! {
    static GLOBAL_CHIRHO: RefCell<GlobalChirho> = RefCell::default();
}

/// `extendTypeEnv`: things of the program being checked.
pub fn add_home_things_chirho(things_chirho: impl IntoIterator<Item = TyThingChirho>) {
    let entries_chirho: Vec<_> = things_chirho
        .into_iter()
        .map(|thing_chirho| (thing_chirho.name_chirho(), thing_chirho))
        .collect();
    GLOBAL_CHIRHO.with_borrow_mut(|global_chirho| global_chirho.home_chirho.extend(entries_chirho));
}

/// Forgets the program checked last. The libraries stay.
pub fn clear_home_things_chirho() {
    GLOBAL_CHIRHO.with_borrow_mut(|global_chirho| global_chirho.home_chirho.clear());
}

/// `loadInterface`: a library module's interface, nothing if no library has the module.
pub fn load_interface_chirho(module_chirho: ModuleChirho) -> Option<&'static ModIfaceChirho> {
    library_module_id_chirho(module_chirho).map(load_interface_id_chirho)
}

/// The same for a module by its place in the file.
///
/// # Panics
///
/// If the compiler was built with a damaged file, which its own tests refuse.
pub fn load_interface_id_chirho(id_chirho: ModuleIdChirho) -> &'static ModIfaceChirho {
    let known_chirho = GLOBAL_CHIRHO
        .with_borrow(|global_chirho| global_chirho.interfaces_chirho.get(&id_chirho).copied());
    if let Some(iface_chirho) = known_chirho {
        return iface_chirho;
    }
    let iface_chirho: &'static ModIfaceChirho = Box::leak(Box::new(
        LibraryInterfacesChirho::embedded_chirho()
            .interface_chirho(id_chirho)
            .expect("the embedded library interfaces are whole")
            .expect("a module with an interface"),
    ));
    let declarations_chirho: Vec<_> = iface_chirho
        .mi_decls_chirho
        .iter()
        .chain(&iface_chirho.wired_in_chirho)
        .flat_map(|index_chirho| {
            index_chirho
                .binders_chirho
                .iter()
                .map(move |binder_chirho| (library_name_chirho(*binder_chirho), index_chirho))
        })
        .collect();
    GLOBAL_CHIRHO.with_borrow_mut(|global_chirho| {
        global_chirho
            .interfaces_chirho
            .insert(id_chirho, iface_chirho);
        global_chirho
            .declarations_chirho
            .extend(declarations_chirho);
        for inst_chirho in &iface_chirho.mi_insts_chirho {
            global_chirho
                .instances_chirho
                .insert_chirho(tc_iface_inst_chirho(inst_chirho));
        }
        for inst_chirho in &iface_chirho.mi_fam_insts_chirho {
            global_chirho
                .family_instances_chirho
                .insert_chirho(tc_iface_fam_inst_chirho(inst_chirho));
        }
    });
    iface_chirho
}

/// The instances of the library modules read so far. `use_chirho` must not look anything
/// up: it is for copying out what is wanted.
pub(super) fn with_library_instances_chirho<T>(use_chirho: impl FnOnce(&InstEnvChirho) -> T) -> T {
    GLOBAL_CHIRHO.with_borrow(|global_chirho| use_chirho(&global_chirho.instances_chirho))
}

/// The same for the instances of families.
pub(super) fn with_library_family_instances_chirho<T>(
    use_chirho: impl FnOnce(&FamInstEnvChirho) -> T,
) -> T {
    GLOBAL_CHIRHO.with_borrow(|global_chirho| use_chirho(&global_chirho.family_instances_chirho))
}

/// `lookupGlobal`: what a global name stands for; nothing if nobody declares it.
pub fn lookup_global_chirho(name_chirho: NameChirho) -> Option<TyThingChirho> {
    let known_chirho = GLOBAL_CHIRHO.with_borrow(|global_chirho| {
        global_chirho
            .home_chirho
            .get(&name_chirho)
            .or_else(|| global_chirho.library_chirho.get(&name_chirho))
            .copied()
    });
    if known_chirho.is_some() {
        return known_chirho;
    }
    load_interface_chirho(name_chirho.module_chirho()?)?;
    let index_chirho = GLOBAL_CHIRHO.with_borrow(|global_chirho| {
        global_chirho.declarations_chirho.get(&name_chirho).copied()
    })?;
    let parent_chirho = library_name_chirho(*index_chirho.binders_chirho.first()?);
    let thing_chirho = if parent_chirho == name_chirho {
        tc_iface_decl_chirho(read_decl_chirho(index_chirho))
    } else {
        part_chirho(lookup_global_chirho(parent_chirho)?, name_chirho)?
    };
    GLOBAL_CHIRHO.with_borrow_mut(|global_chirho| {
        global_chirho
            .library_chirho
            .insert(name_chirho, thing_chirho);
    });
    Some(thing_chirho)
}

/// A declaration of an interface.
///
/// # Panics
///
/// If the compiler was built with a damaged file, which its own tests refuse.
pub(super) fn read_decl_chirho(index_chirho: &DeclIndexChirho) -> IfaceDeclChirho {
    LibraryInterfacesChirho::embedded_chirho()
        .decl_chirho(index_chirho)
        .expect("the embedded library interfaces are whole")
}

/// The constructor, method or associated family of that name.
fn part_chirho(whole_chirho: TyThingChirho, name_chirho: NameChirho) -> Option<TyThingChirho> {
    let TyThingChirho::ATyConChirho(con_chirho) = whole_chirho else {
        return None;
    };
    if let Some(class_chirho) = con_chirho.ty_con_class_maybe_chirho() {
        return class_chirho
            .class_methods_chirho()
            .map(TyThingChirho::AnIdChirho)
            .chain(
                class_chirho
                    .class_ats_chirho()
                    .into_iter()
                    .map(TyThingChirho::ATyConChirho),
            )
            .find(|part_chirho| part_chirho.name_chirho() == name_chirho);
    }
    con_chirho
        .ty_con_data_cons_chirho()
        .iter()
        .find(|con_chirho| con_chirho.name_chirho() == name_chirho)
        .map(|con_chirho| {
            TyThingChirho::AConLikeChirho(ConLikeChirho::RealDataConChirho(*con_chirho))
        })
}

/// `tcLookupTyCon`; a data constructor's name gives the constructor as a type.
pub fn lookup_ty_con_chirho(name_chirho: NameChirho) -> Option<TyConChirho> {
    match lookup_global_chirho(name_chirho)? {
        TyThingChirho::ATyConChirho(con_chirho) => Some(con_chirho),
        TyThingChirho::AConLikeChirho(ConLikeChirho::RealDataConChirho(con_chirho)) => {
            Some(con_chirho.promoted_chirho())
        }
        _ => None,
    }
}

/// `tcLookupClass`.
pub fn lookup_class_chirho(name_chirho: NameChirho) -> Option<ClassChirho> {
    lookup_ty_con_chirho(name_chirho)?.ty_con_class_maybe_chirho()
}

/// `tcLookupDataCon`.
pub fn lookup_data_con_chirho(name_chirho: NameChirho) -> Option<DataConChirho> {
    match lookup_con_like_chirho(name_chirho)? {
        ConLikeChirho::RealDataConChirho(con_chirho) => Some(con_chirho),
        ConLikeChirho::PatSynConChirho(_) => None,
    }
}

/// `tcLookupConLike`.
pub fn lookup_con_like_chirho(name_chirho: NameChirho) -> Option<ConLikeChirho> {
    match lookup_global_chirho(name_chirho)? {
        TyThingChirho::AConLikeChirho(con_chirho) => Some(con_chirho),
        _ => None,
    }
}

/// `tcLookupId`, for a global name.
pub fn lookup_id_chirho(name_chirho: NameChirho) -> Option<IdChirho> {
    match lookup_global_chirho(name_chirho)? {
        TyThingChirho::AnIdChirho(id_chirho) => Some(id_chirho),
        _ => None,
    }
}
