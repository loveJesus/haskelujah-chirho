// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names of things a declaration brings with it without writing them: the `mk…Occ`
//! functions of `compiler/GHC/Types/Name/Occurrence.hs` and `newImplicitBinder` of
//! `compiler/GHC/Tc/TyCl/Build.hs`; and record fields' labels.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_syntax_chirho::hs_chirho::{
    INTERNAL_UNIT_CHIRHO, ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho, SymbolChirho,
    global_binder_chirho,
};

/// `mkDataConWrapperOcc`: the function a program calls when a constructor's stored fields
/// are not the ones the program gives.
pub fn mk_data_con_wrapper_occ_chirho(con_chirho: OccNameChirho) -> OccNameChirho {
    OccNameChirho::var_chirho(&*format!("$W{}", con_chirho.text_chirho))
}

/// `mkDataConWorkerOcc`.
pub fn mk_data_con_worker_occ_chirho(con_chirho: OccNameChirho) -> OccNameChirho {
    con_chirho.in_space_chirho(NameSpaceChirho::VarNameChirho)
}

/// `mkClassDataConOcc`: the constructor of a class's dictionaries.
pub fn mk_class_data_con_occ_chirho(class_chirho: OccNameChirho) -> OccNameChirho {
    OccNameChirho::data_chirho(&*format!("C:{}", class_chirho.text_chirho))
}

/// `mkSuperDictSelOcc`: the function from a class's dictionary to that of its superclass
/// number `index_chirho`, counted from one.
pub fn mk_super_dict_sel_occ_chirho(
    index_chirho: usize,
    class_chirho: OccNameChirho,
) -> OccNameChirho {
    OccNameChirho::var_chirho(&*format!("$p{index_chirho}{}", class_chirho.text_chirho))
}

/// `mkDefaultMethodOcc`.
pub fn mk_default_method_occ_chirho(method_chirho: OccNameChirho) -> OccNameChirho {
    OccNameChirho::var_chirho(&*format!("$dm{}", method_chirho.text_chirho))
}

/// `mkNewTyCoOcc`: a newtype's axiom.
pub fn mk_new_ty_co_occ_chirho(newtype_chirho: OccNameChirho) -> OccNameChirho {
    OccNameChirho::tc_chirho(&*format!("N:{}", newtype_chirho.text_chirho))
}

/// `newImplicitBinder`: the name goes where the one it belongs to is.
pub fn new_implicit_binder_chirho(
    base_chirho: NameChirho,
    occ_chirho: OccNameChirho,
) -> NameChirho {
    match base_chirho.module_chirho() {
        Some(module_chirho) => {
            global_binder_chirho(module_chirho, occ_chirho, base_chirho.span_chirho())
        }
        None => NameChirho::internal_chirho(occ_chirho, base_chirho.span_chirho()),
    }
}

/// `newTyConRepName`: what a type constructor's or a promoted data constructor's
/// representation for `Typeable` is called.
pub fn new_ty_con_rep_name_chirho(con_chirho: NameChirho) -> NameChirho {
    let occ_chirho = con_chirho.occ_chirho();
    let tick_chirho = if occ_chirho.space_chirho.is_data_con_chirho() {
        "'"
    } else {
        ""
    };
    let rep_chirho =
        OccNameChirho::var_chirho(&*format!("$tc{tick_chirho}{}", occ_chirho.text_chirho));
    let prim_chirho = ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Prim");
    if con_chirho.module_chirho() == Some(prim_chirho) {
        let types_chirho = ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, "GHC.Internal.Types");
        return global_binder_chirho(types_chirho, rep_chirho, con_chirho.span_chirho());
    }
    new_implicit_binder_chirho(con_chirho, rep_chirho)
}

/// `FieldLabel`: a record field. The selector's name is the field's.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FieldLabelChirho {
    /// `DuplicateRecordFields` was on where it is declared.
    pub fl_has_duplicate_record_fields_chirho: bool,
    /// `FieldSelectors` was on there.
    pub fl_has_field_selector_chirho: bool,
    pub fl_selector_chirho: NameChirho,
}

impl FieldLabelChirho {
    /// `flLabel`: the field as a program writes it.
    pub fn fl_label_chirho(&self) -> SymbolChirho {
        self.fl_selector_chirho.occ_chirho().text_chirho
    }
}
