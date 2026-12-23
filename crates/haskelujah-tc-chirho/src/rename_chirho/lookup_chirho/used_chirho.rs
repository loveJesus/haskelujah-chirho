// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Uses of names: they are remembered for the warnings about what is not used, and some
//! have a warning of their own. `addUsedGRE` of `compiler/GHC/Rename/Env.hs` and
//! `warnIfDeprecated` of `compiler/GHC/Rename/Utils.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::warning_chirho::DEPRECATIONS_CHIRHO;
use haskelujah_syntax_chirho::hs_chirho::WarningTxtChirho;

use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::import_chirho::module_names_chirho;
use crate::rename_chirho::message_chirho::{PragmaWarningInfoChirho, RnMessageChirho};
use crate::rename_chirho::reader_chirho::GreChirho;

/// `DeprecationWarnings`: which warnings a use gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeprecationWarningsChirho {
    NoDeprecationWarningsChirho,
    /// Only those of a module that exports the name.
    ExportDeprecationWarningsChirho,
    AllDeprecationWarningsChirho,
}

impl TcMChirho<'_> {
    /// `addUsedGRE`.
    pub fn add_used_gre_chirho(
        self,
        warn_chirho: DeprecationWarningsChirho,
        gre_chirho: &GreChirho,
    ) {
        self.warn_if_deprecated_chirho(warn_chirho, gre_chirho);
        self.rn_gbl_chirho().add_used_chirho(gre_chirho);
    }

    /// `warnIfDeprecated`.
    pub fn warn_if_deprecated_chirho(
        self,
        warn_chirho: DeprecationWarningsChirho,
        gre_chirho: &GreChirho,
    ) {
        let name_chirho = gre_chirho.gre_name_chirho;
        if warn_chirho == DeprecationWarningsChirho::NoDeprecationWarningsChirho
            || name_chirho.is_local_or_from_chirho(self.module_chirho())
        {
            return;
        }
        self.warn_export_deprecated_chirho(gre_chirho);
        if warn_chirho == DeprecationWarningsChirho::AllDeprecationWarningsChirho {
            self.warn_decl_deprecated_chirho(gre_chirho);
        }
    }

    /// `warnIfDeclDeprecated`.
    fn warn_decl_deprecated_chirho(self, gre_chirho: &GreChirho) {
        let name_chirho = gre_chirho.gre_name_chirho;
        let (Some(import_chirho), Some(module_chirho)) = (
            gre_chirho.gre_imp_chirho.first(),
            name_chirho.module_chirho(),
        ) else {
            return;
        };
        let Some(names_chirho) = module_names_chirho(module_chirho) else {
            return;
        };
        let warning_chirho = names_chirho
            .decl_warning_chirho(gre_chirho.occ_chirho())
            .or_else(|| names_chirho.decl_warning_chirho(gre_chirho.gre_par_chirho?.occ_chirho()));
        if let Some(warning_chirho) = warning_chirho {
            self.warn_pragma_chirho(
                PragmaWarningInfoChirho::NameChirho {
                    occ_chirho: gre_chirho.occ_chirho(),
                    imported_from_chirho: import_chirho.is_decl_chirho.is_mod_chirho.name_chirho,
                    defined_in_chirho: module_chirho.name_chirho,
                },
                warning_chirho,
            );
        }
    }

    /// `warnIfExportDeprecated`: only when every import of the name has a warning.
    fn warn_export_deprecated_chirho(self, gre_chirho: &GreChirho) {
        let warnings_chirho: Option<Vec<_>> = gre_chirho
            .gre_imp_chirho
            .iter()
            .map(|import_chirho| {
                let module_chirho = import_chirho.is_decl_chirho.is_mod_chirho;
                let names_chirho = module_names_chirho(module_chirho)?;
                let warning_chirho = names_chirho
                    .mi_export_warns_chirho
                    .get(&gre_chirho.gre_name_chirho)?;
                Some((module_chirho.name_chirho, warning_chirho.clone()))
            })
            .collect();
        for (imported_from_chirho, warning_chirho) in warnings_chirho.unwrap_or_default() {
            self.warn_pragma_chirho(
                PragmaWarningInfoChirho::ExportChirho {
                    occ_chirho: gre_chirho.occ_chirho(),
                    imported_from_chirho,
                },
                &warning_chirho,
            );
        }
    }

    /// Whether warnings of the pragma's category are wanted.
    pub fn warns_pragma_chirho(self, warning_chirho: &WarningTxtChirho) -> bool {
        let category_chirho = match warning_chirho {
            WarningTxtChirho::WarningTxtChirho {
                category_chirho: Some(category_chirho),
                ..
            } => category_chirho.text_chirho(),
            _ => DEPRECATIONS_CHIRHO,
        };
        self.top_chirho
            .warnings_chirho
            .category_chirho(category_chirho)
    }

    /// Gives the warning of a `WARNING` or `DEPRECATED` pragma.
    pub fn warn_pragma_chirho(
        self,
        info_chirho: PragmaWarningInfoChirho,
        warning_chirho: &WarningTxtChirho,
    ) {
        if self.warns_pragma_chirho(warning_chirho) {
            self.add_rn_warning_at_chirho(
                self.lcl_chirho.tcl_loc_chirho,
                RnMessageChirho::PragmaWarningChirho(info_chirho, warning_chirho.clone()),
            );
        }
    }
}
