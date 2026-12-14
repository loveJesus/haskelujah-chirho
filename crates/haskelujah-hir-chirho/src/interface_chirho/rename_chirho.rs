// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Original-name resolution for library signatures. A catalogue entry has
//! no instance, type or code authority. Only the full checker can publish
//! a checked interface. See next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho.

use super::*;
use std::collections::BTreeMap;

/// A package plan may prove a module exists before its exports are known.
/// In that case an empty import can establish a dependency for renaming,
/// but it says nothing about the module's orphan instances.
#[derive(Debug, Default)]
pub struct NameCatalogueChirho {
    modules_chirho: BTreeMap<String, Option<Vec<OriginalNameChirho>>>,
}

pub(super) fn import_key_chirho(original_chirho: &OriginalNameChirho) -> (NamespaceChirho, &str) {
    (
        original_chirho.namespace_chirho,
        original_chirho.occurrence_chirho.as_str(),
    )
}

impl NameCatalogueChirho {
    pub fn note_module_chirho(&mut self, module_chirho: &str) {
        self.modules_chirho.entry(module_chirho.into()).or_default();
    }

    /// Record a complete set of names. Parent/member lists and fixities
    /// still require independent evidence from a checked producer.
    pub fn complete_chirho(
        &mut self,
        module_chirho: &str,
        mut exports_chirho: Vec<OriginalNameChirho>,
    ) {
        // Ordered first by the import key. A complete Prim list has over
        // 1,500 entries. Explicit imports never rescan it for each item.
        exports_chirho.sort_unstable_by(|left_chirho, right_chirho| {
            import_key_chirho(left_chirho)
                .cmp(&import_key_chirho(right_chirho))
                .then_with(|| left_chirho.cmp(right_chirho))
        });
        exports_chirho.dedup();
        self.modules_chirho
            .insert(module_chirho.into(), Some(exports_chirho));
    }
}

/// Deliberately does not expose a ModuleChirho or any importable interface.
/// A successful rename establishes identities even for still-untyped names.
#[derive(Debug)]
pub struct RenamedDeclarationsChirho {
    pub unit_chirho: UnitIdentityChirho,
    pub module_chirho: String,
    pub names_chirho: Vec<NameInfoChirho>,
    pub bindings_chirho: Vec<BindingChirho>,
    pub exports_chirho: Vec<NameIdChirho>,
    pub ghc2021_chirho: bool,
}

pub fn rename_declarations_chirho(
    module_chirho: &AstModuleChirho,
    limits_chirho: LimitsChirho,
    integer_literals_chirho: &HashMap<
        haskelujah_ast_chirho::provenance_chirho::OriginIdChirho,
        String,
    >,
    catalogue_chirho: &NameCatalogueChirho,
) -> ResultChirho<RenamedDeclarationsChirho> {
    let renamed_chirho = lower_stage_chirho(
        module_chirho,
        UnitIdentityChirho::CompilerChirho,
        limits_chirho,
        integer_literals_chirho,
        &BTreeMap::new(),
        &LoweringPolicyChirho::default(),
        Some(catalogue_chirho),
    )?;
    Ok(RenamedDeclarationsChirho {
        unit_chirho: renamed_chirho.unit_chirho,
        module_chirho: renamed_chirho.module_chirho,
        names_chirho: renamed_chirho.names_chirho,
        bindings_chirho: renamed_chirho.bindings_chirho,
        exports_chirho: renamed_chirho.exports_chirho,
        ghc2021_chirho: renamed_chirho.ghc2021_chirho,
    })
}

impl LowerChirho<'_> {
    pub(super) fn import_catalogue_chirho(
        &mut self,
        module_chirho: &AstModuleChirho,
        catalogue_chirho: &NameCatalogueChirho,
    ) -> ResultChirho<()> {
        // The shared lexer also consumes trailing hashes when MagicHash is
        // absent. Until it distinguishes those token streams, only use the
        // name-only route with a positive lexical premise.
        if !module_chirho
            .extensions_chirho
            .iter()
            .any(|flag_chirho| flag_chirho == "MagicHash")
        {
            return Err(self.error_chirho(
                "library name resolution needs MagicHash-aware lexing",
                module_chirho.span_chirho,
            ));
        }
        if self.implicit_prelude_chirho {
            return Err(self.error_chirho(
                "library renaming needs an explicit Prelude account",
                module_chirho.span_chirho,
            ));
        }
        let mut plain_chirho = HashSet::new();
        for import_chirho in &module_chirho.imports_chirho {
            let module_name_chirho = import_chirho.module_chirho.full_name_chirho();
            let span_chirho = import_chirho.span_chirho;
            if import_chirho.alias_chirho.is_some() || module_name_chirho == self.module_chirho {
                return Err(self.error_chirho(
                    "aliased or recursive library import needs a checked module route",
                    span_chirho,
                ));
            }
            self.charge_names_chirho(module_name_chirho.len() + 1, span_chirho)?;
            if import_chirho.spec_chirho.is_none()
                && !plain_chirho
                    .insert((module_name_chirho.clone(), import_chirho.qualified_chirho))
            {
                continue;
            }
            let Some(exports_chirho) = catalogue_chirho.modules_chirho.get(&module_name_chirho)
            else {
                return Err(self.error_chirho(
                    format!("no planned module for import {module_name_chirho}"),
                    span_chirho,
                ));
            };
            let selected_chirho = self.selected_exports_chirho(
                imports_lower_chirho::ImportNamesChirho::CatalogueChirho(exports_chirho.as_deref()),
                import_chirho,
            )?;
            for original_chirho in selected_chirho {
                let id_chirho = self.imported_name_chirho(&original_chirho)?;
                self.install_import_chirho(
                    &module_name_chirho,
                    &original_chirho,
                    id_chirho,
                    import_chirho.qualified_chirho,
                    span_chirho,
                )?;
            }
        }
        Ok(())
    }
}
