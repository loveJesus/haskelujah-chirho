// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Warnings about names nobody uses: `compiler/GHC/Rename/Utils.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{NameChirho, OccNameChirho};

use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::environment_chirho::HscSourceChirho;
use crate::rename_chirho::lookup_chirho::DeprecationWarningsChirho;
use crate::rename_chirho::message_chirho::{RnMessageChirho, UnusedNameProvChirho};
use crate::rename_chirho::reader_chirho::{FreeVarsChirho, GreChirho};

impl TcMChirho<'_> {
    /// `warnUnusedTopBinds`.
    pub fn warn_unused_top_binds_chirho(self, gres_chirho: &[&GreChirho]) {
        let is_boot_chirho =
            self.rn_gbl_chirho().tcg_src_chirho == HscSourceChirho::HsBootFileChirho;
        for gre_chirho in gres_chirho {
            // In a boot file nobody can say that a constructor is exported.
            if !is_boot_chirho || gre_chirho.gre_par_chirho.is_none() {
                self.warn_unused_gre_chirho(gre_chirho);
            }
        }
    }

    /// `warnUnusedGRE`.
    fn warn_unused_gre_chirho(self, gre_chirho: &GreChirho) {
        let name_chirho = gre_chirho.gre_name_chirho;
        if gre_chirho.gre_lcl_chirho {
            self.warn_unused_name_chirho(UnusedNameProvChirho::TopDeclChirho, name_chirho);
        } else if is_reportable_chirho(name_chirho) {
            for import_chirho in &gre_chirho.gre_imp_chirho {
                self.warn_unused_at_chirho(
                    UnusedNameProvChirho::ImportedChirho(
                        import_chirho.is_decl_chirho.is_mod_chirho.name_chirho,
                    ),
                    import_chirho.span_chirho(),
                    gre_chirho.occ_chirho(),
                );
            }
        }
    }

    /// `warnUnusedLocalBinds`, `warnUnusedMatches` and `warnUnusedTypePatterns`: of the
    /// names bound, those that are not free in the body.
    pub fn warn_unused_chirho(
        self,
        provenance_chirho: UnusedNameProvChirho,
        bound_chirho: &[NameChirho],
        used_chirho: &FreeVarsChirho,
    ) {
        for name_chirho in bound_chirho {
            if !used_chirho.contains_chirho(*name_chirho) {
                self.warn_unused_name_chirho(provenance_chirho, *name_chirho);
            }
        }
    }

    /// `warnUnused1`.
    fn warn_unused_name_chirho(
        self,
        provenance_chirho: UnusedNameProvChirho,
        name_chirho: NameChirho,
    ) {
        if is_reportable_chirho(name_chirho) {
            self.warn_unused_at_chirho(
                provenance_chirho,
                name_chirho.span_chirho(),
                name_chirho.occ_chirho(),
            );
        }
    }

    fn warn_unused_at_chirho(
        self,
        provenance_chirho: UnusedNameProvChirho,
        span_chirho: SpanChirho,
        occ_chirho: OccNameChirho,
    ) {
        self.warn_at_chirho(
            provenance_chirho.flag_chirho(),
            span_chirho,
            RnMessageChirho::UnusedNameChirho(occ_chirho, provenance_chirho),
        );
    }

    /// `checkUnusedRecordWildcard`: the `..` at this place binds, for each field, these
    /// names; no fields is a wildcard that says nothing.
    pub fn check_unused_record_wildcard_chirho(
        self,
        span_chirho: SpanChirho,
        used_chirho: &FreeVarsChirho,
        fields_chirho: &[(NameChirho, Vec<NameChirho>)],
    ) {
        let bound_chirho: Vec<NameChirho> = fields_chirho
            .iter()
            .flat_map(|(_, names_chirho)| names_chirho.iter().copied())
            .collect();
        if bound_chirho.is_empty() {
            self.warn_at_chirho(
                WarningFlagChirho::RedundantRecordWildcardsChirho,
                span_chirho,
                RnMessageChirho::RedundantRecordWildcardChirho,
            );
            return;
        }
        if !bound_chirho
            .iter()
            .any(|name_chirho| used_chirho.contains_chirho(*name_chirho))
        {
            self.warn_at_chirho(
                WarningFlagChirho::UnusedRecordWildcardsChirho,
                span_chirho,
                RnMessageChirho::UnusedRecordWildcardChirho(bound_chirho),
            );
        }
        // `deprecateUsedRecordWildcard`.
        for (field_chirho, names_chirho) in fields_chirho {
            if names_chirho
                .iter()
                .any(|name_chirho| used_chirho.contains_chirho(*name_chirho))
                && let Some(gre_chirho) = self.global_rdr_chirho().lookup_name_chirho(*field_chirho)
            {
                self.set_src_span_chirho(span_chirho, |tcm_chirho| {
                    tcm_chirho.warn_if_deprecated_chirho(
                        DeprecationWarningsChirho::AllDeprecationWarningsChirho,
                        gre_chirho,
                    );
                });
            }
        }
    }
}

/// `reportable`.
fn is_reportable_chirho(name_chirho: NameChirho) -> bool {
    name_chirho.wired_thing_chirho().is_none()
        && !name_chirho.occ_chirho().starts_with_underscore_chirho()
}
