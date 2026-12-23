// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Binding names in a scope, and checks on what is bound together.
//! `compiler/GHC/Rename/Utils.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;
use std::hash::Hash;

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    HsForAllTelescopeChirho, HsOuterTyVarBndrsChirho, HsSigTypeChirho, HsTypeChirho, LChirho,
    LHsTypeChirho, NameChirho, OccNameChirho, PsChirho, RdrNameChirho, SpecificityChirho,
    cover_chirho,
};

use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::rename_chirho::environment_chirho::RnResultChirho;
use crate::rename_chirho::message_chirho::{
    HsDocContextChirho, NestedForallsContextsInChirho, RnMessageChirho,
    ShadowedNameProvenanceChirho,
};
use crate::rename_chirho::pass_chirho::RnChirho;
use crate::rename_chirho::reader_chirho::{
    FieldsOrSelectorsChirho, FreeVarsChirho, GreChirho, NameSetChirho, WhichGresChirho,
};
use crate::rename_chirho::type_chirho::ignore_type_parens_chirho;

/// `removeDupsOn`: the groups of things with the same key, of those with more than one, in
/// the order of the source.
pub fn dups_on_chirho<T, K: Eq + Hash>(
    things_chirho: &[T],
    key_chirho: impl Fn(&T) -> K,
) -> Vec<Vec<&T>> {
    let mut places_chirho: HashMap<K, usize> = HashMap::new();
    let mut groups_chirho: Vec<Vec<&T>> = Vec::new();
    for thing_chirho in things_chirho {
        let place_chirho = *places_chirho
            .entry(key_chirho(thing_chirho))
            .or_insert_with(|| {
                groups_chirho.push(Vec::new());
                groups_chirho.len() - 1
            });
        groups_chirho[place_chirho].push(thing_chirho);
    }
    groups_chirho.retain(|group_chirho| group_chirho.len() > 1);
    groups_chirho
}

/// `mapFvRn`.
pub fn map_fv_chirho<T, U>(
    things_chirho: impl IntoIterator<Item = T>,
    mut action_chirho: impl FnMut(T) -> RnResultChirho<U>,
) -> RnResultChirho<Vec<U>> {
    let mut fvs_chirho = NameSetChirho::new_chirho();
    let mut results_chirho = Vec::new();
    for thing_chirho in things_chirho {
        let (result_chirho, own_chirho) = action_chirho(thing_chirho)?;
        fvs_chirho.append_chirho(own_chirho);
        results_chirho.push(result_chirho);
    }
    Ok((results_chirho, fvs_chirho))
}

/// `mapMaybeFvRn`.
pub fn map_maybe_fv_chirho<T, U>(
    thing_chirho: Option<T>,
    action_chirho: impl FnOnce(T) -> RnResultChirho<U>,
) -> RnResultChirho<Option<U>> {
    Ok(match thing_chirho {
        Some(thing_chirho) => {
            let (result_chirho, fvs_chirho) = action_chirho(thing_chirho)?;
            (Some(result_chirho), fvs_chirho)
        }
        None => (None, NameSetChirho::new_chirho()),
    })
}

impl TcMChirho<'_> {
    /// `newLocalBndrRn`.
    pub fn new_local_bndr_chirho(self, binder_chirho: LChirho<RdrNameChirho>) -> NameChirho {
        let rdr_chirho = binder_chirho.node_chirho;
        // A name made by Template Haskell is the name already.
        if let RdrNameChirho::ExactChirho(name_chirho) = rdr_chirho {
            return name_chirho;
        }
        if !rdr_chirho.is_unqual_chirho() {
            self.add_rn_err_at_chirho(
                binder_chirho.span_chirho,
                RnMessageChirho::QualifiedBinderChirho(rdr_chirho),
            );
        }
        NameChirho::internal_chirho(rdr_chirho.occ_chirho(), binder_chirho.span_chirho)
    }

    /// `newLocalBndrsRn`.
    pub fn new_local_bndrs_chirho(
        self,
        binders_chirho: &[LChirho<RdrNameChirho>],
    ) -> Vec<NameChirho> {
        binders_chirho
            .iter()
            .map(|binder_chirho| self.new_local_bndr_chirho(*binder_chirho))
            .collect()
    }

    /// `bindLocalNames`.
    pub fn bind_local_names_chirho<T>(
        self,
        names_chirho: &[NameChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        if names_chirho.is_empty() {
            return action_chirho(self);
        }
        self.with_lcl_chirho(
            |lcl_chirho| {
                let rn_chirho = &mut lcl_chirho.tcl_rn_chirho;
                rn_chirho.tcl_rdr_chirho = std::mem::take(&mut rn_chirho.tcl_rdr_chirho)
                    .with_names_chirho(names_chirho, rn_chirho.tcl_th_ctxt_chirho.index_chirho());
            },
            action_chirho,
        )
    }

    /// `bindLocalNamesFV`: the names are not free outside.
    pub fn bind_local_names_fv_chirho<T>(
        self,
        names_chirho: &[NameChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> RnResultChirho<T>,
    ) -> RnResultChirho<T> {
        let (result_chirho, fvs_chirho) =
            self.bind_local_names_chirho(names_chirho, action_chirho)?;
        Ok((result_chirho, fvs_chirho.without_chirho(names_chirho)))
    }

    /// `delLocalNames`.
    pub fn del_local_names_chirho<T>(
        self,
        names_chirho: &[NameChirho],
        action_chirho: impl FnOnce(TcMChirho<'_>) -> T,
    ) -> T {
        self.with_lcl_chirho(
            |lcl_chirho| {
                let rn_chirho = &mut lcl_chirho.tcl_rn_chirho;
                rn_chirho.tcl_rdr_chirho = std::mem::take(&mut rn_chirho.tcl_rdr_chirho)
                    .hiding_chirho(
                        names_chirho
                            .iter()
                            .map(|name_chirho| name_chirho.occ_chirho()),
                    );
            },
            action_chirho,
        )
    }

    /// `checkDupRdrNames`.
    pub fn check_dup_rdr_names_chirho(self, binders_chirho: &[LChirho<RdrNameChirho>]) {
        for group_chirho in
            dups_on_chirho(binders_chirho, |binder_chirho| binder_chirho.node_chirho)
        {
            self.dup_names_err_chirho(
                group_chirho[0].node_chirho,
                group_chirho
                    .iter()
                    .map(|binder_chirho| binder_chirho.span_chirho)
                    .collect(),
            );
        }
    }

    /// `checkDupNames`.
    pub fn check_dup_names_chirho(self, names_chirho: &[NameChirho]) {
        let names_chirho: Vec<NameChirho> = names_chirho
            .iter()
            .copied()
            .filter(|name_chirho| !name_chirho.is_system_chirho())
            .collect();
        for group_chirho in dups_on_chirho(&names_chirho, |name_chirho| name_chirho.occ_chirho()) {
            self.dup_names_err_chirho(
                RdrNameChirho::from(*group_chirho[0]),
                group_chirho
                    .iter()
                    .map(|name_chirho| name_chirho.span_chirho())
                    .collect(),
            );
        }
    }

    /// `dupNamesErr`.
    fn dup_names_err_chirho(self, rdr_chirho: RdrNameChirho, spans_chirho: Vec<SpanChirho>) {
        let whole_chirho = spans_chirho
            .iter()
            .copied()
            .reduce(cover_chirho)
            .unwrap_or(SpanChirho::DUMMY_CHIRHO);
        self.add_rn_err_at_chirho(
            whole_chirho,
            RnMessageChirho::BindingNameConflictChirho(rdr_chirho, spans_chirho),
        );
    }

    /// `checkShadowedRdrNames`.
    pub fn check_shadowed_rdr_names_chirho(self, binders_chirho: &[LChirho<RdrNameChirho>]) {
        for binder_chirho in binders_chirho {
            if binder_chirho.node_chirho.exact_chirho().is_none() {
                self.check_shadowed_chirho(
                    binder_chirho.span_chirho,
                    binder_chirho.node_chirho.occ_chirho(),
                );
            }
        }
    }

    /// `checkDupAndShadowedNames`, with the environments of here.
    pub fn check_dup_and_shadowed_names_chirho(self, names_chirho: &[NameChirho]) {
        self.check_dup_names_chirho(names_chirho);
        for name_chirho in names_chirho {
            if !name_chirho.is_system_chirho() {
                self.check_shadowed_chirho(name_chirho.span_chirho(), name_chirho.occ_chirho());
            }
        }
    }

    /// `checkShadowedOccs`, of one.
    fn check_shadowed_chirho(self, span_chirho: SpanChirho, occ_chirho: OccNameChirho) {
        let flag_chirho = WarningFlagChirho::NameShadowingChirho;
        if !self.wopt_chirho(flag_chirho) || occ_chirho.starts_with_underscore_chirho() {
            return;
        }
        let provenance_chirho =
            if let Some(name_chirho) = self.local_rdr_chirho().lookup_occ_chirho(occ_chirho) {
                ShadowedNameProvenanceChirho::LocalChirho(name_chirho.span_chirho())
            } else {
                // With puns and wildcards a field is hidden on purpose.
                let fields_hidden_chirho = self.xopt_chirho(ExtensionChirho::NamedFieldPunsChirho)
                    || self.xopt_chirho(ExtensionChirho::RecordWildCardsChirho);
                let gres_chirho: Vec<GreChirho> = self
                    .global_rdr_chirho()
                    .lookup_rdr_chirho(
                        RdrNameChirho::UnqualChirho(occ_chirho),
                        WhichGresChirho::relevant_chirho(FieldsOrSelectorsChirho::WantNormalChirho),
                    )
                    .into_iter()
                    .filter(|gre_chirho| !(fields_hidden_chirho && gre_chirho.is_field_chirho()))
                    .collect();
                if gres_chirho.is_empty() {
                    return;
                }
                ShadowedNameProvenanceChirho::GlobalChirho(gres_chirho)
            };
        self.warn_at_chirho(
            flag_chirho,
            span_chirho,
            RnMessageChirho::ShadowedNameChirho(occ_chirho, provenance_chirho),
        );
    }

    /// `checkInferredVars`: `{a}` in a signature of something that is not inferred.
    pub fn check_inferred_vars_chirho(
        self,
        ctxt_chirho: &HsDocContextChirho,
        type_chirho: &HsSigTypeChirho<PsChirho>,
    ) {
        if let HsOuterTyVarBndrsChirho::HsOuterExplicitChirho(binders_chirho) =
            &type_chirho.binders_chirho
            && binders_chirho.iter().any(|binder_chirho| {
                binder_chirho.node_chirho.flag_chirho == SpecificityChirho::InferredChirho
            })
        {
            self.add_rn_err_chirho(
                RnMessageChirho::IllegalInferredTyVarsChirho.in_chirho(ctxt_chirho),
            );
        }
    }

    /// `addNoNestedForallsContextsErr`.
    pub fn add_no_nested_foralls_chirho(
        self,
        ctxt_chirho: &HsDocContextChirho,
        what_chirho: NestedForallsContextsInChirho,
        type_chirho: &LHsTypeChirho<RnChirho>,
    ) {
        if let Some((span_chirho, message_chirho)) = nested_foralls_chirho(what_chirho, type_chirho)
        {
            self.add_rn_err_at_chirho(span_chirho, message_chirho.in_chirho(ctxt_chirho));
        }
    }
}

impl RnMessageChirho {
    /// `TcRnWithHsDocContext`.
    #[must_use]
    pub fn in_chirho(self, ctxt_chirho: &HsDocContextChirho) -> Self {
        Self::WithDocContextChirho(Box::new(ctxt_chirho.clone()), Box::new(self))
    }
}

/// `noNestedForallsContextsErr`.
pub fn nested_foralls_chirho(
    what_chirho: NestedForallsContextsInChirho,
    type_chirho: &LHsTypeChirho<RnChirho>,
) -> Option<(SpanChirho, RnMessageChirho)> {
    let type_chirho = ignore_type_parens_chirho(type_chirho);
    let message_chirho = match &type_chirho.node_chirho {
        HsTypeChirho::HsForAllTyChirho {
            telescope_chirho: HsForAllTelescopeChirho::HsForAllVisChirho(_),
            ..
        } => RnMessageChirho::VdqInTermTypeChirho,
        HsTypeChirho::HsForAllTyChirho { .. } | HsTypeChirho::HsQualTyChirho { .. } => {
            RnMessageChirho::NestedForallsContextsChirho(what_chirho)
        }
        _ => return None,
    };
    Some((type_chirho.span_chirho, message_chirho))
}

/// `addFvRn`.
pub fn add_fvs_chirho<T>(
    fvs_chirho: FreeVarsChirho,
    result_chirho: TcResultChirho<(T, FreeVarsChirho)>,
) -> RnResultChirho<T> {
    let (result_chirho, own_chirho) = result_chirho?;
    Ok((result_chirho, own_chirho.plus_chirho(fvs_chirho)))
}
