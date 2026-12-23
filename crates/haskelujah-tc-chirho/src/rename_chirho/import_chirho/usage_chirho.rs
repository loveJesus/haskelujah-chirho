// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What of the imports and of the module's own names nobody uses: `reportUnusedNames` of
//! `compiler/GHC/Rename/Names.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;

use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    IEChirho, ImportListChirho, LIEWrappedNameChirho, LImportDeclChirho, NameChirho, OccNameChirho,
    SymbolChirho, cover_chirho,
};

use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::pass_chirho::RnChirho;
use crate::rename_chirho::reader_chirho::{
    DefUsesChirho, GreChirho, NameSetChirho, best_import_chirho,
};

impl TcMChirho<'_> {
    /// `reportUnusedNames`, once everything has been renamed and checked. The warnings about
    /// missing signatures need types and are the checker's.
    pub fn report_unused_names_chirho(
        self,
        uses_chirho: &DefUsesChirho,
        imports_chirho: &[LImportDeclChirho<RnChirho>],
    ) {
        self.warn_unused_imports_chirho(imports_chirho);
        let mut used_chirho = uses_chirho.find_uses_chirho(NameSetChirho::new_chirho());
        used_chirho.append_chirho(self.rn_gbl_chirho().tcg_keep_chirho.borrow().clone());
        let defined_chirho = self.global_rdr_chirho().elements_chirho();
        // A type is used if a constructor of it is.
        let parents_chirho: NameSetChirho = defined_chirho
            .iter()
            .filter(|gre_chirho| used_chirho.contains_chirho(gre_chirho.gre_name_chirho))
            .filter_map(|gre_chirho| gre_chirho.gre_par_chirho)
            .collect();
        let unused_chirho: Vec<&GreChirho> = defined_chirho
            .into_iter()
            .filter(|gre_chirho| {
                let name_chirho = gre_chirho.gre_name_chirho;
                gre_chirho.gre_lcl_chirho
                    && name_chirho.is_external_chirho()
                    && !used_chirho.contains_chirho(name_chirho)
                    && !parents_chirho.contains_chirho(name_chirho)
            })
            .collect();
        self.warn_unused_top_binds_chirho(&unused_chirho);
    }

    /// `warnUnusedImportDecls`.
    fn warn_unused_imports_chirho(self, imports_chirho: &[LImportDeclChirho<RnChirho>]) {
        if !self.wopt_chirho(WarningFlagChirho::UnusedImportsChirho) {
            return;
        }
        let used_chirho = self.rn_gbl_chirho().tcg_used_gres_chirho.borrow();
        for usage_chirho in import_usage_chirho(imports_chirho, &used_chirho) {
            self.warn_unused_import_chirho(&usage_chirho);
        }
    }

    /// `warnUnusedImport`.
    fn warn_unused_import_chirho(self, usage_chirho: &ImportUsageChirho<'_>) {
        let flag_chirho = WarningFlagChirho::UnusedImportsChirho;
        let span_chirho = usage_chirho.import_chirho.span_chirho;
        let decl_chirho = &usage_chirho.import_chirho.node_chirho;
        let module_chirho = decl_chirho.name_chirho.node_chirho;
        match &decl_chirho.list_chirho {
            // `import M ()` is for the instances.
            Some((ImportListChirho::ExactlyChirho, items_chirho))
                if items_chirho.node_chirho.is_empty() =>
            {
                return;
            }
            // `import Prelude hiding (x)` says that this `x` is another one.
            Some((ImportListChirho::EverythingButChirho, items_chirho))
                if !items_chirho.node_chirho.is_empty() && &*module_chirho.0 == "Prelude" =>
            {
                return;
            }
            _ => {}
        }
        if usage_chirho.used_chirho.is_empty() {
            self.warn_at_chirho(
                flag_chirho,
                span_chirho,
                RnMessageChirho::UnusedImportNoneChirho(module_chirho),
            );
            return;
        }
        let unused_chirho = &usage_chirho.unused_chirho;
        if unused_chirho.is_empty_chirho() {
            return;
        }
        let place_chirho = decl_chirho
            .list_chirho
            .iter()
            .flat_map(|(_, items_chirho)| &items_chirho.node_chirho)
            .filter(|item_chirho| {
                item_names_chirho(&item_chirho.node_chirho)
                    .iter()
                    .any(|name_chirho| unused_chirho.contains_chirho(*name_chirho))
            })
            .map(|item_chirho| item_chirho.span_chirho)
            .reduce(cover_chirho)
            .unwrap_or(span_chirho);
        let mut names_chirho: Vec<OccNameChirho> = unused_chirho
            .iter_chirho()
            .map(|name_chirho| name_chirho.occ_chirho())
            .collect();
        names_chirho.sort_by(|a_chirho, b_chirho| {
            a_chirho
                .text_chirho
                .text_chirho()
                .cmp(b_chirho.text_chirho.text_chirho())
        });
        self.warn_at_chirho(
            flag_chirho,
            place_chirho,
            RnMessageChirho::UnusedImportSomeChirho(module_chirho, names_chirho),
        );
    }
}

/// `ImportDeclUsage`: an import, what came in with it and is used, and the names in its list
/// that are not.
struct ImportUsageChirho<'a> {
    import_chirho: &'a LImportDeclChirho<RnChirho>,
    used_chirho: Vec<&'a GreChirho>,
    unused_chirho: NameSetChirho,
}

/// `findImportUsage`, without the import of the Prelude nobody wrote.
fn import_usage_chirho<'a>(
    imports_chirho: &'a [LImportDeclChirho<RnChirho>],
    used_chirho: &'a [GreChirho],
) -> Vec<ImportUsageChirho<'a>> {
    // `mkImportMap`: a name that several imports give counts for the best of them.
    let mut by_import_chirho: HashMap<_, Vec<&GreChirho>> = HashMap::new();
    for gre_chirho in used_chirho {
        by_import_chirho
            .entry(
                best_import_chirho(&gre_chirho.gre_imp_chirho)
                    .is_decl_chirho
                    .is_dloc_chirho,
            )
            .or_default()
            .push(gre_chirho);
    }
    imports_chirho
        .iter()
        .filter(|import_chirho| !import_chirho.node_chirho.implicit_chirho)
        .map(|import_chirho| {
            let used_chirho = by_import_chirho
                .remove(&import_chirho.span_chirho)
                .unwrap_or_default();
            let unused_chirho = match &import_chirho.node_chirho.list_chirho {
                Some((ImportListChirho::ExactlyChirho, items_chirho)) => {
                    let mut unused_chirho = UnusedNamesChirho::new_chirho(&used_chirho);
                    for item_chirho in &items_chirho.node_chirho {
                        unused_chirho.add_chirho(&item_chirho.node_chirho);
                    }
                    unused_chirho.collected_chirho()
                }
                _ => NameSetChirho::new_chirho(),
            };
            ImportUsageChirho {
                import_chirho,
                used_chirho,
                unused_chirho,
            }
        })
        .collect()
}

/// `UnusedNames`: collects the items of an import list that are not used.
struct UnusedNamesChirho {
    used_names_chirho: NameSetChirho,
    used_parents_chirho: NameSetChirho,
    unused_names_chirho: NameSetChirho,
    /// Fields imported without their type, by what they spell: they are unused only if all
    /// of them are, since the source cannot import just one of them.
    fields_chirho: HashMap<SymbolChirho, (Vec<NameChirho>, bool)>,
}

impl UnusedNamesChirho {
    fn new_chirho(used_chirho: &[&GreChirho]) -> Self {
        Self {
            used_names_chirho: used_chirho
                .iter()
                .map(|gre_chirho| gre_chirho.gre_name_chirho)
                .collect(),
            used_parents_chirho: used_chirho
                .iter()
                .filter_map(|gre_chirho| gre_chirho.gre_par_chirho)
                .collect(),
            unused_names_chirho: NameSetChirho::new_chirho(),
            fields_chirho: HashMap::new(),
        }
    }

    /// `add_unused`.
    fn add_chirho(&mut self, item_chirho: &IEChirho<RnChirho>) {
        match item_chirho {
            IEChirho::IEVarChirho(_, name_chirho) => {
                let name_chirho = wrapped_name_chirho(name_chirho);
                let occ_chirho = name_chirho.occ_chirho();
                if occ_chirho.space_chirho.is_field_chirho() {
                    let is_used_chirho = self.used_names_chirho.contains_chirho(name_chirho);
                    let (fields_chirho, is_any_used_chirho) = self
                        .fields_chirho
                        .entry(occ_chirho.text_chirho)
                        .or_default();
                    fields_chirho.push(name_chirho);
                    *is_any_used_chirho |= is_used_chirho;
                } else {
                    self.add_name_chirho(name_chirho);
                }
            }
            IEChirho::IEThingAbsChirho(_, name_chirho) => {
                self.add_name_chirho(wrapped_name_chirho(name_chirho));
            }
            IEChirho::IEThingAllChirho(_, name_chirho) => {
                self.add_all_chirho(wrapped_name_chirho(name_chirho));
            }
            IEChirho::IEThingWithChirho {
                name_chirho,
                wildcard_chirho,
                with_chirho,
                ..
            } => {
                let parent_chirho = wrapped_name_chirho(name_chirho);
                let with_chirho: Vec<NameChirho> =
                    with_chirho.iter().map(wrapped_name_chirho).collect();
                for name_chirho in &with_chirho {
                    self.add_name_chirho(*name_chirho);
                }
                // The parent has a use of its own in having one of its children used.
                if with_chirho
                    .iter()
                    .all(|name_chirho| self.unused_names_chirho.contains_chirho(*name_chirho))
                {
                    self.add_name_chirho(parent_chirho);
                }
                if wildcard_chirho.is_some() {
                    self.add_all_chirho(parent_chirho);
                }
            }
            IEChirho::IEModuleContentsChirho(..) => {}
        }
    }

    /// `add_unused_name`.
    fn add_name_chirho(&mut self, name_chirho: NameChirho) {
        if !self.used_names_chirho.contains_chirho(name_chirho) {
            self.unused_names_chirho.insert_chirho(name_chirho);
        }
    }

    /// `add_unused_all`.
    fn add_all_chirho(&mut self, name_chirho: NameChirho) {
        if !self.used_parents_chirho.contains_chirho(name_chirho) {
            self.add_name_chirho(name_chirho);
        }
    }

    /// `collectUnusedNames`.
    fn collected_chirho(self) -> NameSetChirho {
        let mut names_chirho = self.unused_names_chirho;
        for (fields_chirho, is_any_used_chirho) in self.fields_chirho.into_values() {
            if !is_any_used_chirho {
                names_chirho.extend(fields_chirho);
            }
        }
        names_chirho
    }
}

fn wrapped_name_chirho(wrapped_chirho: &LIEWrappedNameChirho<RnChirho>) -> NameChirho {
    wrapped_chirho.node_chirho.name_chirho().node_chirho
}

/// `ieNames`.
pub fn item_names_chirho(item_chirho: &IEChirho<RnChirho>) -> Vec<NameChirho> {
    match item_chirho {
        IEChirho::IEVarChirho(_, name_chirho)
        | IEChirho::IEThingAbsChirho(_, name_chirho)
        | IEChirho::IEThingAllChirho(_, name_chirho) => vec![wrapped_name_chirho(name_chirho)],
        IEChirho::IEThingWithChirho {
            name_chirho,
            with_chirho,
            ..
        } => std::iter::once(name_chirho)
            .chain(with_chirho)
            .map(wrapped_name_chirho)
            .collect(),
        IEChirho::IEModuleContentsChirho(..) => Vec::new(),
    }
}
