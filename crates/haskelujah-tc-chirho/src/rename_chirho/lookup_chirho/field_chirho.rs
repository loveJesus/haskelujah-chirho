// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Record fields where they are used: `lookupRecFieldOcc` and `lookupRecUpdFields` of
//! `compiler/GHC/Rename/Env.hs`.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use haskelujah_flags_chirho::extension_chirho::ExtensionChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    LChirho, NameChirho, OccNameChirho, RdrNameChirho, SymbolChirho, WithUserRdrChirho,
};

use super::unbound_chirho::{WhatLookingChirho, WhereLookingChirho};
use super::used_chirho::DeprecationWarningsChirho;
use crate::checker_chirho::monad_chirho::{TcMChirho, TcResultChirho};
use crate::rename_chirho::message_chirho::RnMessageChirho;
use crate::rename_chirho::pass_chirho::RnRecUpdParentChirho;
use crate::rename_chirho::reader_chirho::{
    ConLikeNameChirho, FieldsOrSelectorsChirho, GreChirho, GreInfoChirho, WhichGresChirho,
    pick_chirho,
};

impl TcMChirho<'_> {
    /// `lookupRecFieldOcc`: a field of this constructor, or, without one, any field. After
    /// a constructor the label need not be in scope unqualified.
    pub fn lookup_rec_field_occ_chirho(
        self,
        con_chirho: Option<WithUserRdrChirho>,
        rdr_chirho: RdrNameChirho,
    ) -> TcResultChirho<NameChirho> {
        let Some(con_chirho) = con_chirho else {
            if let Some(gre_chirho) = self.lookup_exact_or_orig_chirho(rdr_chirho) {
                return Ok(gre_chirho.gre_name_chirho);
            }
            let found_chirho = self.lookup_gre_chirho(
                WhichGresChirho::relevant_chirho(FieldsOrSelectorsChirho::WantFieldChirho),
                rdr_chirho,
            );
            return Ok(found_chirho.map_or_else(
                || {
                    self.unbound_name_chirho(
                        WhatLookingChirho::RecFieldChirho,
                        WhereLookingChirho::GlobalChirho,
                        rdr_chirho,
                    )
                },
                |gre_chirho| gre_chirho.gre_name_chirho,
            ));
        };
        let con_name_chirho = con_chirho.name_chirho;
        let label_chirho = rdr_chirho.occ_chirho().text_chirho;
        let unbound_chirho = || {
            NameChirho::unbound_chirho(OccNameChirho::field_chirho(
                con_name_chirho.occ_chirho().text_chirho,
                label_chirho,
            ))
        };
        if con_name_chirho.is_unbound_chirho() {
            return Ok(unbound_chirho());
        }
        let found_chirho = match self.lookup_exact_or_orig_chirho(rdr_chirho) {
            Some(gre_chirho) => gre_chirho
                .is_field_chirho()
                .then_some(gre_chirho.gre_name_chirho),
            None => {
                let info_chirho = self.lookup_constructor_info_chirho(con_chirho)?;
                let gre_chirho = info_chirho
                    .fields_chirho()
                    .iter()
                    .find(|field_chirho| field_chirho.fl_label_chirho() == label_chirho)
                    .and_then(|field_chirho| {
                        self.global_rdr_chirho()
                            .lookup_field_label_chirho(field_chirho)
                    })
                    .and_then(|gre_chirho| {
                        if rdr_chirho.is_qual_chirho() {
                            pick_chirho(rdr_chirho, gre_chirho)
                        } else {
                            Some(gre_chirho.clone())
                        }
                    });
                gre_chirho.map(|gre_chirho| {
                    self.add_used_gre_chirho(
                        DeprecationWarningsChirho::AllDeprecationWarningsChirho,
                        &gre_chirho,
                    );
                    gre_chirho.gre_name_chirho
                })
            }
        };
        Ok(found_chirho.unwrap_or_else(|| {
            self.add_rn_err_chirho(RnMessageChirho::InvalidRecordFieldChirho(
                con_name_chirho,
                label_chirho,
            ));
            unbound_chirho()
        }))
    }

    /// `lookupFieldGREs`: every field a record update may mean by this name.
    fn lookup_field_gres_chirho(
        self,
        field_chirho: &LChirho<RdrNameChirho>,
    ) -> TcResultChirho<Vec<GreChirho>> {
        let rdr_chirho = field_chirho.node_chirho;
        self.set_src_span_chirho(field_chirho.span_chirho, |tcm_chirho| {
            let fields_chirho = match tcm_chirho.lookup_exact_or_orig_chirho(rdr_chirho) {
                Some(gre_chirho) => gre_chirho
                    .is_field_chirho()
                    .then_some(gre_chirho)
                    .into_iter()
                    .collect(),
                None => {
                    // Fields without a selector function count here, and so do variables,
                    // which make the update ambiguous in Haskell 2010.
                    let (fields_chirho, others_chirho): (Vec<_>, Vec<_>) = tcm_chirho
                        .global_rdr_chirho()
                        .lookup_rdr_chirho(
                            rdr_chirho,
                            WhichGresChirho::relevant_chirho(
                                FieldsOrSelectorsChirho::WantBothChirho,
                            ),
                        )
                        .into_iter()
                        .partition(GreChirho::is_field_chirho);
                    if fields_chirho.len() + others_chirho.len() >= 2
                        && !tcm_chirho.xopt_chirho(ExtensionChirho::DisambiguateRecordFieldsChirho)
                    {
                        tcm_chirho.add_rn_err_chirho(
                            RnMessageChirho::AmbiguousFieldInUpdateChirho(
                                fields_chirho
                                    .iter()
                                    .chain(&others_chirho)
                                    .cloned()
                                    .collect(),
                            ),
                        );
                    }
                    fields_chirho
                }
            };
            if fields_chirho.is_empty() {
                return tcm_chirho
                    .fail_rn_chirho(RnMessageChirho::NotARecordFieldChirho(rdr_chirho));
            }
            Ok(fields_chirho)
        })
    }

    /// `lookupRecUpdFields`: the ways to read the fields of a record update such that some
    /// constructor has all of them. The names come in the order of the update.
    pub fn lookup_rec_upd_fields_chirho(
        self,
        fields_chirho: &[LChirho<RdrNameChirho>],
    ) -> TcResultChirho<Vec<RnRecUpdParentChirho>> {
        let choices_chirho = fields_chirho
            .iter()
            .map(|field_chirho| self.lookup_field_gres_chirho(field_chirho))
            .collect::<TcResultChirho<Vec<_>>>()?;
        let parents_chirho = intersect_by_cons_chirho(&choices_chirho);
        if parents_chirho.is_empty() {
            return self.fail_rn_chirho(self.bad_fields_upd_chirho(fields_chirho, &choices_chirho));
        }
        Ok(parents_chirho)
    }

    /// `badFieldsUpd`: a pair of fields, or a few, that no constructor has together.
    fn bad_fields_upd_chirho(
        self,
        fields_chirho: &[LChirho<RdrNameChirho>],
        choices_chirho: &[Vec<GreChirho>],
    ) -> RnMessageChirho {
        // The fields of each constructor that has the first field.
        let con_fields_chirho: Vec<Vec<SymbolChirho>> = choices_chirho
            .first()
            .into_iter()
            .flatten()
            .flat_map(field_cons_chirho)
            .map(
                |con_chirho| match self.lookup_info_chirho(con_chirho.name_chirho()) {
                    GreInfoChirho::IAmConLikeChirho(info_chirho) => info_chirho
                        .fields_chirho()
                        .iter()
                        .filter(|label_chirho| {
                            self.global_rdr_chirho()
                                .lookup_field_label_chirho(label_chirho)
                                .is_some()
                        })
                        .map(|label_chirho| label_chirho.fl_label_chirho())
                        .collect(),
                    _ => Vec::new(),
                },
            )
            .collect();
        let mut membership_chirho: Vec<(SymbolChirho, Vec<bool>)> = fields_chirho
            .iter()
            .map(|field_chirho| {
                let label_chirho = field_chirho.node_chirho.occ_chirho().text_chirho;
                (
                    label_chirho,
                    con_fields_chirho
                        .iter()
                        .map(|own_chirho| own_chirho.contains(&label_chirho))
                        .collect(),
                )
            })
            .collect();
        membership_chirho.sort_by_key(|(_, row_chirho)| {
            row_chirho.iter().filter(|has_chirho| **has_chirho).count()
        });
        let (members_chirho, others_chirho): (Vec<_>, Vec<_>) = membership_chirho
            .iter()
            .partition(|(_, row_chirho)| row_chirho.contains(&true));
        let conflicting_chirho = match (members_chirho.first(), others_chirho.first()) {
            (Some((member_chirho, _)), Some((other_chirho, _))) => {
                vec![*member_chirho, *other_chirho]
            }
            _ => {
                // The fields at which the set of constructors that are left shrinks.
                let mut left_chirho: Option<Vec<bool>> = None;
                let mut shrinks_chirho = Vec::new();
                for (label_chirho, row_chirho) in &membership_chirho {
                    let next_chirho: Vec<bool> = match &left_chirho {
                        None => row_chirho.clone(),
                        Some(before_chirho) => before_chirho
                            .iter()
                            .zip(row_chirho)
                            .map(|(a_chirho, b_chirho)| *a_chirho && *b_chirho)
                            .collect(),
                    };
                    if left_chirho.as_ref() != Some(&next_chirho) {
                        shrinks_chirho.push(*label_chirho);
                    }
                    left_chirho = Some(next_chirho);
                }
                shrinks_chirho
            }
        };
        RnMessageChirho::NoConstructorHasAllFieldsChirho(conflicting_chirho)
    }
}

fn field_cons_chirho(gre_chirho: &GreChirho) -> Vec<ConLikeNameChirho> {
    gre_chirho
        .field_info_chirho()
        .map(|info_chirho| info_chirho.rec_field_cons_chirho.clone())
        .unwrap_or_default()
}

/// `intersect_by_cons`.
fn intersect_by_cons_chirho(choices_chirho: &[Vec<GreChirho>]) -> Vec<RnRecUpdParentChirho> {
    let Some((first_chirho, rest_chirho)) = choices_chirho.split_first() else {
        return Vec::new();
    };
    if rest_chirho.is_empty() {
        return first_chirho
            .iter()
            .map(|field_chirho| RnRecUpdParentChirho {
                rn_rec_upd_labels_chirho: vec![field_chirho.clone()],
                rn_rec_upd_cons_chirho: field_cons_chirho(field_chirho),
            })
            .collect();
    }
    let others_chirho = intersect_by_cons_chirho(rest_chirho);
    let mut parents_chirho = Vec::new();
    for field_chirho in first_chirho {
        let own_cons_chirho = field_cons_chirho(field_chirho);
        for other_chirho in &others_chirho {
            let both_chirho: Vec<ConLikeNameChirho> = other_chirho
                .rn_rec_upd_cons_chirho
                .iter()
                .filter(|con_chirho| own_cons_chirho.contains(con_chirho))
                .copied()
                .collect();
            if !both_chirho.is_empty() {
                let mut labels_chirho = vec![field_chirho.clone()];
                labels_chirho.extend(other_chirho.rn_rec_upd_labels_chirho.iter().cloned());
                parents_chirho.push(RnRecUpdParentChirho {
                    rn_rec_upd_labels_chirho: labels_chirho,
                    rn_rec_upd_cons_chirho: both_chirho,
                });
            }
        }
    }
    parents_chirho
}
