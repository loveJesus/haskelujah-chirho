// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Import lists: `filterImports` of `compiler/GHC/Rename/Names.hs`, with its messages.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;
use std::rc::Rc;

use haskelujah_flags_chirho::warning_chirho::WarningFlagChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    IEChirho, IEWrappedNameChirho, ImportListChirho, LChirho, LIEChirho, LIEWrappedNameChirho,
    NameChirho, NameSpaceChirho, PsChirho, RdrNameChirho, SymbolChirho, WarningTxtChirho,
};

use crate::checker_chirho::monad_chirho::TcMChirho;
use crate::rename_chirho::import_chirho::ModNamesChirho;
use crate::rename_chirho::message_chirho::{PragmaWarningInfoChirho, RnMessageChirho};
use crate::rename_chirho::pass_chirho::RnChirho;
use crate::rename_chirho::reader_chirho::{
    AvailInfoChirho, FieldsOrSelectorsChirho, GlobalRdrEnvChirho, GreChirho, ImpDeclSpecChirho,
    ImpItemSpecChirho, ImportSpecChirho, NameSetChirho, WhichGresChirho,
};

type ImportItemsChirho<P> = Option<(ImportListChirho, LChirho<Vec<LIEChirho<P>>>)>;

/// `gresFromAvails`, of an import.
pub fn gres_from_avails_chirho<'a>(
    spec_chirho: &ImportSpecChirho,
    avails_chirho: impl IntoIterator<Item = &'a AvailInfoChirho>,
) -> Vec<GreChirho> {
    avails_chirho
        .into_iter()
        .flat_map(|avail_chirho| gres_from_avail_chirho(spec_chirho, avail_chirho))
        .collect()
}

fn gres_from_avail_chirho(
    spec_chirho: &ImportSpecChirho,
    avail_chirho: &AvailInfoChirho,
) -> impl Iterator<Item = GreChirho> {
    avail_chirho.names_chirho().iter().map(|name_chirho| {
        GreChirho::imported_chirho(
            spec_chirho.clone(),
            avail_chirho.parent_of_chirho(*name_chirho),
            *name_chirho,
        )
    })
}

/// `ImpOccItem`: something that an import list can name.
struct ImpOccItemChirho {
    item_chirho: GreChirho,
    /// What an export of it brings with it, if it was exported with something.
    bundled_chirho: Vec<GreChirho>,
    is_parent_chirho: bool,
}

impl ImpOccItemChirho {
    /// `combine` of `mkImportOccEnv`: the same name exported twice.
    fn combined_chirho(self, other_chirho: Self) -> Self {
        let is_field_chirho =
            self.item_chirho.is_field_chirho() || other_chirho.item_chirho.is_field_chirho();
        if (self.is_parent_chirho || other_chirho.is_parent_chirho) && !is_field_chirho {
            // `C(C, T)` and `T(T)`: the second says more of `T`, the first who its parent is.
            let (mut kept_chirho, dropped_chirho) = if self.is_parent_chirho {
                (self, other_chirho)
            } else {
                (other_chirho, self)
            };
            kept_chirho
                .item_chirho
                .absorb_chirho(dropped_chirho.item_chirho);
            return kept_chirho;
        }
        if self.bundled_chirho.is_empty() {
            other_chirho
        } else {
            self
        }
    }
}

/// `IsSubordinateError`.
enum SubordinateErrorChirho {
    IsNotSubordinateChirho,
    IsSubordinateErrorChirho {
        parent_chirho: NameChirho,
        unavailable_chirho: Vec<SymbolChirho>,
        nontype_chirho: Vec<NameChirho>,
        nondata_chirho: Vec<NameChirho>,
    },
}

/// `IELookupError`.
enum LookupErrorChirho {
    QualImportErrorChirho(RdrNameChirho),
    BadImportChirho(RdrNameChirho, SubordinateErrorChirho),
    IllegalImportChirho,
}

/// `IELookupWarning`.
enum LookupWarningChirho {
    BadImportWChirho(RdrNameChirho, SubordinateErrorChirho),
    MissingImportListChirho,
    DodgyImportChirho(NameChirho),
    DeprecatedExportChirho(NameChirho, WarningTxtChirho),
}

/// An item with everything it brings.
type FoundItemChirho = (IEChirho<RnChirho>, Vec<GreChirho>);

/// One import declaration with a list.
struct ImportFilterChirho<'a> {
    module_chirho: &'a ModNamesChirho,
    spec_chirho: &'a Rc<ImpDeclSpecChirho>,
    is_hiding_chirho: bool,
    /// `mkImportOccEnv`.
    items_chirho: HashMap<SymbolChirho, Vec<ImpOccItemChirho>>,
}

impl TcMChirho<'_> {
    /// `filterImports`: the names an import brings into scope, and its list.
    pub(super) fn filter_imports_chirho(
        self,
        module_chirho: &ModNamesChirho,
        spec_chirho: &Rc<ImpDeclSpecChirho>,
        list_chirho: &ImportItemsChirho<PsChirho>,
    ) -> (ImportItemsChirho<RnChirho>, GlobalRdrEnvChirho) {
        let everything_chirho = ImportSpecChirho {
            is_decl_chirho: Rc::clone(spec_chirho),
            is_item_chirho: ImpItemSpecChirho::ImpAllChirho,
        };
        let Some((what_chirho, items_chirho)) = list_chirho else {
            let gres_chirho =
                gres_from_avails_chirho(&everything_chirho, &module_chirho.mi_exports_chirho);
            return (None, GlobalRdrEnvChirho::new_chirho(gres_chirho));
        };
        let is_hiding_chirho = *what_chirho == ImportListChirho::EverythingButChirho;
        let filter_chirho = ImportFilterChirho {
            module_chirho,
            spec_chirho,
            is_hiding_chirho,
            items_chirho: import_items_chirho(&everything_chirho, module_chirho),
        };
        let found_chirho: Vec<LChirho<FoundItemChirho>> = items_chirho
            .node_chirho
            .iter()
            .flat_map(|item_chirho| {
                self.lookup_import_item_chirho(&filter_chirho, item_chirho)
                    .into_iter()
                    .map(|found_chirho| LChirho::new_chirho(item_chirho.span_chirho, found_chirho))
            })
            .collect();
        let names_chirho = if is_hiding_chirho {
            let hidden_chirho: NameSetChirho = found_chirho
                .iter()
                .flat_map(|found_chirho| &found_chirho.node_chirho.1)
                .map(|gre_chirho| gre_chirho.gre_name_chirho)
                .collect();
            GlobalRdrEnvChirho::new_chirho(
                gres_from_avails_chirho(&everything_chirho, &module_chirho.mi_exports_chirho)
                    .into_iter()
                    .filter(|gre_chirho| {
                        !hidden_chirho.contains_chirho(gre_chirho.gre_name_chirho)
                    }),
            )
        } else {
            GlobalRdrEnvChirho::new_chirho(
                found_chirho
                    .iter()
                    .flat_map(|found_chirho| gres_from_item_chirho(spec_chirho, found_chirho)),
            )
        };
        let list_chirho = LChirho::new_chirho(
            items_chirho.span_chirho,
            found_chirho
                .into_iter()
                .map(|found_chirho| found_chirho.map_chirho(|(item_chirho, _)| item_chirho))
                .collect(),
        );
        (Some((*what_chirho, list_chirho)), names_chirho)
    }

    /// `lookup_lie`.
    fn lookup_import_item_chirho(
        self,
        filter_chirho: &ImportFilterChirho<'_>,
        item_chirho: &LIEChirho<PsChirho>,
    ) -> Vec<FoundItemChirho> {
        self.set_src_span_chirho(item_chirho.span_chirho, |tcm_chirho| {
            match filter_chirho.lookup_ie_or_warn_chirho(&item_chirho.node_chirho) {
                Ok((found_chirho, warnings_chirho)) => {
                    for warning_chirho in warnings_chirho {
                        tcm_chirho.warn_import_item_chirho(filter_chirho, warning_chirho);
                    }
                    found_chirho
                }
                Err(error_chirho) => {
                    let messages_chirho = match error_chirho {
                        LookupErrorChirho::QualImportErrorChirho(rdr_chirho) => {
                            vec![RnMessageChirho::ImportLookupQualifiedChirho(rdr_chirho)]
                        }
                        LookupErrorChirho::IllegalImportChirho => {
                            vec![RnMessageChirho::ImportLookupIllegalChirho]
                        }
                        LookupErrorChirho::BadImportChirho(rdr_chirho, why_chirho) => {
                            filter_chirho.bad_item_chirho(rdr_chirho, why_chirho)
                        }
                    };
                    for message_chirho in messages_chirho {
                        tcm_chirho.add_rn_err_chirho(message_chirho);
                    }
                    Vec::new()
                }
            }
        })
    }

    /// `warning_msg` of `lookup_lie`.
    fn warn_import_item_chirho(
        self,
        filter_chirho: &ImportFilterChirho<'_>,
        warning_chirho: LookupWarningChirho,
    ) {
        match warning_chirho {
            LookupWarningChirho::DodgyImportChirho(name_chirho) => self.warn_chirho(
                WarningFlagChirho::DodgyImportsChirho,
                RnMessageChirho::DodgyImportsEmptyParentChirho(name_chirho),
            ),
            LookupWarningChirho::MissingImportListChirho => self.warn_chirho(
                WarningFlagChirho::MissingImportListChirho,
                RnMessageChirho::MissingImportListChirho,
            ),
            LookupWarningChirho::BadImportWChirho(rdr_chirho, why_chirho) => {
                let reason_chirho = filter_chirho
                    .bad_item_chirho(rdr_chirho, why_chirho)
                    .swap_remove(0);
                self.warn_chirho(
                    WarningFlagChirho::DodgyImportsChirho,
                    RnMessageChirho::DodgyImportsHidingChirho(Box::new(reason_chirho)),
                );
            }
            LookupWarningChirho::DeprecatedExportChirho(name_chirho, text_chirho) => self
                .warn_pragma_chirho(
                    PragmaWarningInfoChirho::ExportChirho {
                        occ_chirho: name_chirho.occ_chirho(),
                        imported_from_chirho: filter_chirho
                            .module_chirho
                            .mi_module_chirho
                            .name_chirho,
                    },
                    &text_chirho,
                ),
        }
    }
}

/// `mkImportOccEnv`.
fn import_items_chirho(
    spec_chirho: &ImportSpecChirho,
    module_chirho: &ModNamesChirho,
) -> HashMap<SymbolChirho, Vec<ImpOccItemChirho>> {
    let mut items_chirho: HashMap<SymbolChirho, Vec<ImpOccItemChirho>> = HashMap::new();
    for avail_chirho in &module_chirho.mi_exports_chirho {
        let gres_chirho: Vec<GreChirho> =
            gres_from_avail_chirho(spec_chirho, avail_chirho).collect();
        for gre_chirho in &gres_chirho {
            let (is_parent_chirho, bundled_chirho) = match avail_chirho {
                AvailInfoChirho::AvailTcChirho(parent_chirho, _)
                    if *parent_chirho == gre_chirho.gre_name_chirho =>
                {
                    (true, gres_chirho[1..].to_vec())
                }
                AvailInfoChirho::AvailTcChirho(..) => (false, gres_chirho.clone()),
                AvailInfoChirho::AvailChirho(_) => (false, Vec::new()),
            };
            let item_chirho = ImpOccItemChirho {
                item_chirho: gre_chirho.clone(),
                bundled_chirho,
                is_parent_chirho,
            };
            let same_chirho = items_chirho
                .entry(gre_chirho.occ_chirho().text_chirho)
                .or_default();
            match same_chirho.iter().position(|known_chirho| {
                known_chirho.item_chirho.gre_name_chirho == gre_chirho.gre_name_chirho
            }) {
                Some(place_chirho) => {
                    let known_chirho = same_chirho.remove(place_chirho);
                    same_chirho.insert(place_chirho, known_chirho.combined_chirho(item_chirho));
                }
                None => same_chirho.push(item_chirho),
            }
        }
    }
    items_chirho
}

/// `replaceWrappedName`.
pub(super) fn replace_wrapped_name_chirho(
    wrapped_chirho: &LIEWrappedNameChirho<PsChirho>,
    name_chirho: NameChirho,
) -> LIEWrappedNameChirho<RnChirho> {
    use IEWrappedNameChirho as I;
    let located_chirho = LChirho::new_chirho(
        wrapped_chirho.node_chirho.name_chirho().span_chirho,
        name_chirho,
    );
    LChirho::new_chirho(
        wrapped_chirho.span_chirho,
        match &wrapped_chirho.node_chirho {
            I::IENameChirho(_) => I::IENameChirho(located_chirho),
            I::IEDefaultChirho(_) => I::IEDefaultChirho(located_chirho),
            I::IEPatternChirho(_) => I::IEPatternChirho(located_chirho),
            I::IETypeChirho(_) => I::IETypeChirho(located_chirho),
            I::IEDataChirho(_) => I::IEDataChirho(located_chirho),
        },
    )
}

/// `to_ie_post_rn`.
pub fn wrap_name_chirho(name_chirho: LChirho<NameChirho>) -> LIEWrappedNameChirho<RnChirho> {
    let occ_chirho = name_chirho.node_chirho.occ_chirho();
    LChirho::new_chirho(
        name_chirho.span_chirho,
        if occ_chirho.space_chirho.is_tc_cls_chirho() && occ_chirho.is_symbol_chirho() {
            IEWrappedNameChirho::IETypeChirho(name_chirho)
        } else {
            IEWrappedNameChirho::IENameChirho(name_chirho)
        },
    )
}

fn rdr_of_chirho(wrapped_chirho: &LIEWrappedNameChirho<PsChirho>) -> RdrNameChirho {
    wrapped_chirho.node_chirho.name_chirho().node_chirho
}

/// `gresFromIE`: what one item imports, with that as its import.
fn gres_from_item_chirho(
    spec_chirho: &Rc<ImpDeclSpecChirho>,
    found_chirho: &LChirho<FoundItemChirho>,
) -> Vec<GreChirho> {
    let (item_chirho, gres_chirho) = &found_chirho.node_chirho;
    gres_chirho
        .iter()
        .map(|gre_chirho| {
            // In `T(..)` only `T` is written.
            let is_explicit_chirho = match item_chirho {
                IEChirho::IEThingAllChirho(_, name_chirho) => {
                    gre_chirho.gre_name_chirho == name_chirho.node_chirho.name_chirho().node_chirho
                }
                _ => true,
            };
            let mut gre_chirho = gre_chirho.clone();
            gre_chirho.gre_imp_chirho = vec![ImportSpecChirho {
                is_decl_chirho: Rc::clone(spec_chirho),
                is_item_chirho: ImpItemSpecChirho::ImpSomeChirho {
                    is_explicit_chirho,
                    is_iloc_chirho: found_chirho.span_chirho,
                },
            }];
            gre_chirho
        })
        .collect()
}

type LookupResultChirho<T> = Result<T, LookupErrorChirho>;

impl ImportFilterChirho<'_> {
    /// `lookup_names`: what an item means; several things only if it is a field.
    fn lookup_names_chirho(
        &self,
        rdr_chirho: RdrNameChirho,
    ) -> LookupResultChirho<Vec<&ImpOccItemChirho>> {
        if rdr_chirho.is_qual_chirho() {
            return Err(LookupErrorChirho::QualImportErrorChirho(rdr_chirho));
        }
        let which_chirho =
            WhichGresChirho::relevant_chirho(FieldsOrSelectorsChirho::WantNormalChirho);
        let occ_chirho = rdr_chirho.occ_chirho();
        let found_chirho: Vec<_> = self
            .items_chirho
            .get(&occ_chirho.text_chirho)
            .into_iter()
            .flatten()
            .filter(|item_chirho| {
                which_chirho.is_relevant_chirho(occ_chirho.space_chirho, &item_chirho.item_chirho)
            })
            .collect();
        if found_chirho.is_empty() {
            return Err(LookupErrorChirho::BadImportChirho(
                rdr_chirho,
                SubordinateErrorChirho::IsNotSubordinateChirho,
            ));
        }
        Ok(found_chirho)
    }

    /// `lookup_parent`.
    fn lookup_parent_chirho(
        &self,
        rdr_chirho: RdrNameChirho,
    ) -> LookupResultChirho<&ImpOccItemChirho> {
        Ok(self.lookup_names_chirho(rdr_chirho)?[0])
    }

    /// `mk_depr_export_warning`, for what is imported rather than hidden.
    fn export_warnings_chirho(&self, gres_chirho: &[GreChirho]) -> Vec<LookupWarningChirho> {
        if self.is_hiding_chirho {
            return Vec::new();
        }
        gres_chirho
            .iter()
            .filter_map(|gre_chirho| {
                let name_chirho = gre_chirho.gre_name_chirho;
                self.module_chirho
                    .mi_export_warns_chirho
                    .get(&name_chirho)
                    .map(|text_chirho| {
                        LookupWarningChirho::DeprecatedExportChirho(
                            name_chirho,
                            text_chirho.clone(),
                        )
                    })
            })
            .collect()
    }

    /// `handle_bad_import`: hiding something that is not there is worth only a warning.
    fn lookup_ie_or_warn_chirho(
        &self,
        item_chirho: &IEChirho<PsChirho>,
    ) -> LookupResultChirho<(Vec<FoundItemChirho>, Vec<LookupWarningChirho>)> {
        match self.lookup_ie_chirho(item_chirho) {
            Err(LookupErrorChirho::BadImportChirho(rdr_chirho, why_chirho))
                if self.is_hiding_chirho =>
            {
                Ok((
                    Vec::new(),
                    vec![LookupWarningChirho::BadImportWChirho(
                        rdr_chirho, why_chirho,
                    )],
                ))
            }
            result_chirho => result_chirho,
        }
    }

    /// `lookup_ie`.
    fn lookup_ie_chirho(
        &self,
        item_chirho: &IEChirho<PsChirho>,
    ) -> LookupResultChirho<(Vec<FoundItemChirho>, Vec<LookupWarningChirho>)> {
        match item_chirho {
            IEChirho::IEVarChirho(_, wrapped_chirho) => {
                let gres_chirho: Vec<GreChirho> = self
                    .lookup_names_chirho(rdr_of_chirho(wrapped_chirho))?
                    .into_iter()
                    .map(|item_chirho| item_chirho.item_chirho.clone())
                    .collect();
                let warnings_chirho = self.export_warnings_chirho(&gres_chirho);
                let found_chirho = gres_chirho
                    .into_iter()
                    .map(|gre_chirho| {
                        let name_chirho =
                            replace_wrapped_name_chirho(wrapped_chirho, gre_chirho.gre_name_chirho);
                        (IEChirho::IEVarChirho(None, name_chirho), vec![gre_chirho])
                    })
                    .collect();
                Ok((found_chirho, warnings_chirho))
            }
            IEChirho::IEThingAllChirho(_, wrapped_chirho) => {
                let found_chirho = self.lookup_parent_chirho(rdr_of_chirho(wrapped_chirho))?;
                let gre_chirho = found_chirho.item_chirho.clone();
                let name_chirho = gre_chirho.gre_name_chirho;
                let children_chirho: &[GreChirho] = if found_chirho.is_parent_chirho {
                    &found_chirho.bundled_chirho
                } else {
                    &[]
                };
                let mut warnings_chirho = Vec::new();
                if children_chirho.is_empty() {
                    warnings_chirho.push(LookupWarningChirho::DodgyImportChirho(name_chirho));
                } else if !self.spec_chirho.is_qual_chirho {
                    warnings_chirho.push(LookupWarningChirho::MissingImportListChirho);
                }
                warnings_chirho
                    .extend(self.export_warnings_chirho(std::slice::from_ref(&gre_chirho)));
                let mut gres_chirho = vec![gre_chirho];
                gres_chirho.extend_from_slice(children_chirho);
                let item_chirho = IEChirho::IEThingAllChirho(
                    None,
                    replace_wrapped_name_chirho(wrapped_chirho, name_chirho),
                );
                Ok((vec![(item_chirho, gres_chirho)], warnings_chirho))
            }
            IEChirho::IEThingAbsChirho(_, wrapped_chirho) => {
                let rdr_chirho = rdr_of_chirho(wrapped_chirho);
                let as_abs_chirho = |gre_chirho: &GreChirho| {
                    let name_chirho =
                        replace_wrapped_name_chirho(wrapped_chirho, gre_chirho.gre_name_chirho);
                    (
                        IEChirho::IEThingAbsChirho(None, name_chirho),
                        vec![gre_chirho.clone()],
                    )
                };
                if self.is_hiding_chirho {
                    // `hiding (C)` hides a type, class or constructor of that name.
                    let found_chirho: Vec<_> = [
                        rdr_chirho,
                        rdr_chirho.in_space_chirho(NameSpaceChirho::DataNameChirho),
                    ]
                    .into_iter()
                    .filter_map(|rdr_chirho| self.lookup_parent_chirho(rdr_chirho).ok())
                    .map(|item_chirho| as_abs_chirho(&item_chirho.item_chirho))
                    .collect();
                    if found_chirho.is_empty() {
                        return Err(LookupErrorChirho::BadImportChirho(
                            rdr_chirho,
                            SubordinateErrorChirho::IsNotSubordinateChirho,
                        ));
                    }
                    return Ok((found_chirho, Vec::new()));
                }
                let gre_chirho = &self.lookup_parent_chirho(rdr_chirho)?.item_chirho;
                Ok((
                    vec![as_abs_chirho(gre_chirho)],
                    self.export_warnings_chirho(std::slice::from_ref(gre_chirho)),
                ))
            }
            IEChirho::IEThingWithChirho {
                name_chirho: wrapped_chirho,
                wildcard_chirho,
                with_chirho,
                ..
            } => {
                let rdr_chirho = rdr_of_chirho(wrapped_chirho);
                let found_chirho = self.lookup_parent_chirho(rdr_chirho)?;
                let parent_chirho = found_chirho.item_chirho.gre_name_chirho;
                let (why_chirho, children_chirho) = lookup_children_chirho(
                    parent_chirho,
                    &found_chirho.bundled_chirho,
                    with_chirho,
                );
                let mut warnings_chirho = Vec::new();
                if let Some(why_chirho) = why_chirho {
                    if !self.is_hiding_chirho {
                        return Err(LookupErrorChirho::BadImportChirho(rdr_chirho, why_chirho));
                    }
                    warnings_chirho.push(LookupWarningChirho::BadImportWChirho(
                        rdr_chirho, why_chirho,
                    ));
                }
                let mut gres_chirho = vec![found_chirho.item_chirho.clone()];
                let with_chirho = children_chirho
                    .into_iter()
                    .map(|child_chirho| {
                        let name_chirho = child_chirho.node_chirho.gre_name_chirho;
                        gres_chirho.push(child_chirho.node_chirho);
                        wrap_name_chirho(LChirho::new_chirho(child_chirho.span_chirho, name_chirho))
                    })
                    .collect();
                warnings_chirho.extend(self.export_warnings_chirho(&gres_chirho));
                let item_chirho = IEChirho::IEThingWithChirho {
                    warning_chirho: None,
                    name_chirho: replace_wrapped_name_chirho(wrapped_chirho, parent_chirho),
                    wildcard_chirho: *wildcard_chirho,
                    with_chirho,
                };
                Ok((vec![(item_chirho, gres_chirho)], warnings_chirho))
            }
            IEChirho::IEModuleContentsChirho(..) => Err(LookupErrorChirho::IllegalImportChirho),
        }
    }

    /// `badImportItemErr`: at least one reason why the module does not give this.
    fn bad_item_chirho(
        &self,
        rdr_chirho: RdrNameChirho,
        why_chirho: SubordinateErrorChirho,
    ) -> Vec<RnMessageChirho> {
        let module_chirho = self.spec_chirho.is_mod_chirho.name_chirho;
        let text_chirho = rdr_chirho.occ_chirho().text_chirho;
        // The first name spelled like this in each export of a type or class.
        let spelled_chirho = || {
            self.module_chirho.mi_exports_chirho.iter().filter_map(
                |avail_chirho| match avail_chirho {
                    AvailInfoChirho::AvailTcChirho(_, names_chirho) => names_chirho
                        .iter()
                        .find(|name_chirho| name_chirho.occ_chirho().text_chirho == text_chirho)
                        .map(|name_chirho| (avail_chirho.name_chirho(), *name_chirho)),
                    AvailInfoChirho::AvailChirho(_) => None,
                },
            )
        };
        if spelled_chirho()
            .any(|(_, name_chirho)| name_chirho.occ_chirho().space_chirho.is_tc_cls_chirho())
        {
            return match why_chirho {
                SubordinateErrorChirho::IsNotSubordinateChirho => {
                    vec![RnMessageChirho::BadImportAvailTyConChirho(
                        module_chirho,
                        rdr_chirho,
                    )]
                }
                SubordinateErrorChirho::IsSubordinateErrorChirho {
                    parent_chirho,
                    unavailable_chirho,
                    nontype_chirho,
                    nondata_chirho,
                } => {
                    let mut messages_chirho = Vec::new();
                    if !unavailable_chirho.is_empty() {
                        messages_chirho.push(
                            RnMessageChirho::BadImportNotExportedSubordinatesChirho(
                                module_chirho,
                                parent_chirho,
                                unavailable_chirho,
                            ),
                        );
                    }
                    if !nontype_chirho.is_empty() {
                        messages_chirho.push(RnMessageChirho::BadImportNonTypeSubordinatesChirho(
                            module_chirho,
                            parent_chirho,
                            nontype_chirho,
                        ));
                    }
                    if !nondata_chirho.is_empty() {
                        messages_chirho.push(RnMessageChirho::BadImportNonDataSubordinatesChirho(
                            module_chirho,
                            parent_chirho,
                            nondata_chirho,
                        ));
                    }
                    messages_chirho
                }
            };
        }
        let is_variable_chirho = self
            .module_chirho
            .mi_exports_chirho
            .iter()
            .any(|avail_chirho| {
                matches!(avail_chirho, AvailInfoChirho::AvailChirho(name_chirho)
                if name_chirho.occ_chirho().text_chirho == text_chirho
                    && (name_chirho.occ_chirho().space_chirho.is_var_chirho()
                        || name_chirho.occ_chirho().space_chirho.is_field_chirho()))
            });
        if is_variable_chirho {
            return vec![RnMessageChirho::BadImportAvailVarChirho(
                module_chirho,
                rdr_chirho,
            )];
        }
        let constructor_chirho = spelled_chirho()
            .find(|(_, name_chirho)| name_chirho.occ_chirho().space_chirho.is_data_con_chirho());
        vec![match constructor_chirho {
            Some((parent_chirho, _)) => RnMessageChirho::BadImportAvailDataConChirho(
                module_chirho,
                rdr_chirho,
                parent_chirho.occ_chirho(),
            ),
            None => RnMessageChirho::BadImportNotExportedChirho(module_chirho, rdr_chirho),
        }]
    }
}

/// `lookupChildren`: which of the parent's children an item names, and what is wrong with
/// the others.
fn lookup_children_chirho(
    parent_chirho: NameChirho,
    all_chirho: &[GreChirho],
    items_chirho: &[LIEWrappedNameChirho<PsChirho>],
) -> (Option<SubordinateErrorChirho>, Vec<LChirho<GreChirho>>) {
    let mut unavailable_chirho = Vec::new();
    let mut nontype_chirho = Vec::new();
    let mut nondata_chirho = Vec::new();
    let mut found_chirho = Vec::new();
    for item_chirho in items_chirho {
        let text_chirho = rdr_of_chirho(item_chirho).occ_chirho().text_chirho;
        // `T(foo)` may name several fields, of the instances of a data family.
        let (values_chirho, types_chirho): (Vec<&GreChirho>, Vec<&GreChirho>) = all_chirho
            .iter()
            .filter(|gre_chirho| gre_chirho.occ_chirho().text_chirho == text_chirho)
            .partition(|gre_chirho| gre_chirho.space_chirho().is_value_level_chirho());
        let kids_chirho = match (
            &item_chirho.node_chirho,
            values_chirho.as_slice(),
            types_chirho.as_slice(),
        ) {
            (IEWrappedNameChirho::IETypeChirho(_), _, [_, ..]) => types_chirho,
            (IEWrappedNameChirho::IETypeChirho(_), [value_chirho, ..], _) => {
                nontype_chirho.push(value_chirho.gre_name_chirho);
                continue;
            }
            (IEWrappedNameChirho::IEDataChirho(_), [], [type_chirho, ..]) => {
                nondata_chirho.push(type_chirho.gre_name_chirho);
                continue;
            }
            (_, [_, ..], _) => values_chirho,
            (_, _, [_, ..]) => types_chirho,
            _ => {
                unavailable_chirho.push(text_chirho);
                continue;
            }
        };
        found_chirho.extend(
            kids_chirho
                .into_iter()
                .map(|gre_chirho| LChirho::new_chirho(item_chirho.span_chirho, gre_chirho.clone())),
        );
    }
    let is_clean_chirho =
        unavailable_chirho.is_empty() && nontype_chirho.is_empty() && nondata_chirho.is_empty();
    let why_chirho =
        (!is_clean_chirho).then_some(SubordinateErrorChirho::IsSubordinateErrorChirho {
            parent_chirho,
            unavailable_chirho,
            nontype_chirho,
            nondata_chirho,
        });
    (why_chirho, found_chirho)
}
