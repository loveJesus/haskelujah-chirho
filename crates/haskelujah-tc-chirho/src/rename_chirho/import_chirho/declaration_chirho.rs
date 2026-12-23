// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Import declarations: `rnImports` and what it needs of `compiler/GHC/Rename/Names.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;
use std::rc::Rc;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    ImportDeclChirho, ImportListChirho, ImportQualifiedChirho, IsBootChirho, LChirho,
    LImportDeclChirho, ModuleNameChirho, PsChirho, SymbolChirho, UnitIdChirho,
};

use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::rename_chirho::import_chirho::{
    FindModuleErrorChirho, ImportAvailsChirho, ImportedModsValChirho, ModNamesChirho,
    find_module_chirho,
};
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::pass_chirho::RnChirho;
use crate::rename_chirho::reader_chirho::{GlobalRdrEnvChirho, ImpDeclSpecChirho, PkgQualChirho};

/// What the import declarations of a module come to.
#[derive(Clone, Default, Debug)]
pub struct RnImportsChirho {
    pub imports_chirho: Vec<LImportDeclChirho<RnChirho>>,
    pub names_chirho: GlobalRdrEnvChirho,
    pub avails_chirho: ImportAvailsChirho,
}

impl TcMChirho<'_> {
    /// `rnImports`. The imports of `.hs-boot` files come last, so that an import of the
    /// module itself goes before them.
    pub fn rn_imports_chirho(
        self,
        imports_chirho: &[LImportDeclChirho<PsChirho>],
    ) -> TcResultChirho<RnImportsChirho> {
        let (sources_chirho, ordinary_chirho): (Vec<_>, Vec<_>) =
            imports_chirho.iter().partition(|import_chirho| {
                import_chirho.node_chirho.source_chirho == IsBootChirho::IsBootChirho
            });
        let mut results_chirho = self
            .map_and_report_chirho(ordinary_chirho, |tcm_chirho, import_chirho| {
                tcm_chirho.rn_import_decl_chirho(import_chirho)
            })?;
        results_chirho.extend(
            self.map_and_report_chirho(sources_chirho, |tcm_chirho, import_chirho| {
                tcm_chirho.rn_import_decl_chirho(import_chirho)
            })?,
        );
        let mut all_chirho = RnImportsChirho::default();
        for (import_chirho, names_chirho, avails_chirho) in results_chirho {
            all_chirho.imports_chirho.push(import_chirho);
            all_chirho.names_chirho = all_chirho.names_chirho.plus_chirho(names_chirho);
            all_chirho.avails_chirho.append_chirho(avails_chirho);
        }
        Ok(all_chirho)
    }

    /// `rnImportDecl`.
    fn rn_import_decl_chirho(
        self,
        import_chirho: &LImportDeclChirho<PsChirho>,
    ) -> TcResultChirho<(
        LImportDeclChirho<RnChirho>,
        GlobalRdrEnvChirho,
        ImportAvailsChirho,
    )> {
        self.set_src_span_chirho(import_chirho.span_chirho, |tcm_chirho| {
            let decl_chirho = &import_chirho.node_chirho;
            let name_chirho = decl_chirho.name_chirho.node_chirho;
            if decl_chirho.package_chirho.is_some()
                && !tcm_chirho.xopt_chirho(ExtensionChirho::PackageImportsChirho)
            {
                tcm_chirho.add_rn_err_chirho(RnMessageChirho::PackageImportsDisabledChirho);
            }
            let is_qualified_chirho =
                decl_chirho.qualified_chirho != ImportQualifiedChirho::NotQualifiedChirho;
            let this_chirho = tcm_chirho.module_chirho();
            let package_chirho =
                rename_pkg_qual_chirho(this_chirho.unit_chirho, decl_chirho.package_chirho);
            if name_chirho == this_chirho.name_chirho
                && !matches!(package_chirho, PkgQualChirho::OtherPkgChirho(_))
            {
                tcm_chirho.add_rn_err_chirho(RnMessageChirho::SelfImportChirho(name_chirho));
            }
            let is_exact_chirho = matches!(
                decl_chirho.list_chirho,
                Some((ImportListChirho::ExactlyChirho, _))
            );
            if !is_exact_chirho && !decl_chirho.implicit_chirho && !is_qualified_chirho {
                tcm_chirho.warn_chirho(
                    WarningFlagChirho::MissingImportListChirho,
                    RnMessageChirho::NoExplicitImportListChirho(name_chirho),
                );
            }

            let module_chirho = tcm_chirho.load_src_interface_chirho(
                name_chirho,
                decl_chirho.source_chirho,
                decl_chirho.package_chirho,
            )?;
            if decl_chirho.safe_chirho && !tcm_chirho.top_chirho.safe_imports_chirho {
                tcm_chirho
                    .add_rn_err_chirho(RnMessageChirho::SafeImportsDisabledChirho(name_chirho));
            }

            let spec_chirho = Rc::new(ImpDeclSpecChirho {
                is_mod_chirho: module_chirho.mi_module_chirho,
                is_as_chirho: decl_chirho
                    .as_chirho
                    .as_ref()
                    .map_or(name_chirho, |as_chirho| as_chirho.node_chirho),
                is_pkg_qual_chirho: package_chirho,
                is_qual_chirho: is_qualified_chirho,
                is_dloc_chirho: import_chirho.span_chirho,
                is_isboot_chirho: decl_chirho.source_chirho,
                is_level_chirho: decl_chirho.level_chirho,
            });
            let (list_chirho, names_chirho) = tcm_chirho.filter_imports_chirho(
                &module_chirho,
                &spec_chirho,
                &decl_chirho.list_chirho,
            );

            // With Safe Haskell every import is a safe one.
            let is_safe_chirho =
                decl_chirho.safe_chirho || tcm_chirho.top_chirho.safe_haskell_chirho;
            let avails_chirho = calculate_avails_chirho(
                &module_chirho,
                ImportedModsValChirho {
                    imv_name_chirho: spec_chirho.is_as_chirho,
                    imv_span_chirho: import_chirho.span_chirho,
                    imv_is_safe_chirho: is_safe_chirho,
                    imv_is_hiding_chirho: matches!(
                        decl_chirho.list_chirho,
                        Some((ImportListChirho::EverythingButChirho, _))
                    ),
                    imv_qualified_chirho: is_qualified_chirho,
                    imv_level_chirho: decl_chirho.level_chirho,
                },
            );
            if let Some(warning_chirho) = &module_chirho.mi_warn_all_chirho
                && tcm_chirho.warns_pragma_chirho(warning_chirho)
            {
                tcm_chirho.add_rn_warning_at_chirho(
                    import_chirho.span_chirho,
                    RnMessageChirho::DeprecatedModuleChirho(name_chirho, warning_chirho.clone()),
                );
            }
            Ok((
                LChirho::new_chirho(
                    import_chirho.span_chirho,
                    ImportDeclChirho {
                        implicit_chirho: decl_chirho.implicit_chirho,
                        name_chirho: decl_chirho.name_chirho,
                        package_chirho: decl_chirho.package_chirho,
                        source_chirho: decl_chirho.source_chirho,
                        level_chirho: decl_chirho.level_chirho,
                        safe_chirho: is_safe_chirho,
                        qualified_chirho: decl_chirho.qualified_chirho,
                        as_chirho: decl_chirho.as_chirho,
                        list_chirho,
                    },
                ),
                names_chirho,
                avails_chirho,
            ))
        })
    }

    /// `loadSrcInterface`: the interface of a module the source names.
    pub fn load_src_interface_chirho(
        self,
        name_chirho: ModuleNameChirho,
        boot_chirho: IsBootChirho,
        package_chirho: Option<SymbolChirho>,
    ) -> TcResultChirho<Rc<ModNamesChirho>> {
        let home_chirho = self.module_chirho().unit_chirho;
        match find_module_chirho(home_chirho, name_chirho, package_chirho, boot_chirho) {
            Ok(module_chirho) => Ok(module_chirho),
            Err(FindModuleErrorChirho::NotFoundChirho) => {
                self.fail_rn_chirho(RnMessageChirho::ModuleNotFoundChirho(name_chirho))
            }
            Err(FindModuleErrorChirho::SeveralChirho(packages_chirho)) => self.fail_rn_chirho(
                RnMessageChirho::ModuleInSeveralPackagesChirho(name_chirho, packages_chirho),
            ),
        }
    }
}

/// `renamePkgQual`.
pub fn rename_pkg_qual_chirho(
    home_chirho: UnitIdChirho,
    package_chirho: Option<SymbolChirho>,
) -> PkgQualChirho {
    match package_chirho {
        None => PkgQualChirho::NoPkgQualChirho,
        Some(package_chirho) if &*package_chirho == "this" || package_chirho == home_chirho.0 => {
            PkgQualChirho::ThisPkgChirho(home_chirho)
        }
        Some(package_chirho) => PkgQualChirho::OtherPkgChirho(UnitIdChirho(package_chirho)),
    }
}

/// `calculateAvails`: what an import brings besides names.
fn calculate_avails_chirho(
    module_chirho: &ModNamesChirho,
    by_chirho: ImportedModsValChirho,
) -> ImportAvailsChirho {
    let own_chirho = module_chirho.mi_module_chirho;
    let with_own_chirho = |below_chirho: &[_], is_own_chirho: bool| {
        below_chirho
            .iter()
            .copied()
            .chain(is_own_chirho.then_some(own_chirho))
            .collect()
    };
    ImportAvailsChirho {
        imp_mods_chirho: HashMap::from([(own_chirho, vec![by_chirho])]),
        imp_orphs_chirho: with_own_chirho(
            &module_chirho.dep_orphs_chirho,
            module_chirho.mi_orphan_chirho,
        ),
        imp_finsts_chirho: with_own_chirho(
            &module_chirho.dep_finsts_chirho,
            module_chirho.mi_finsts_chirho,
        ),
    }
}
