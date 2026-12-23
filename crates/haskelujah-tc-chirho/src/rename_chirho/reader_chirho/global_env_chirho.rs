// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What is in scope at the top level, how a name is looked up there, and which names a new
//! one clashes with or hides: `GlobalRdrEnv` (`compiler/GHC/Types/Name/Reader.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::rc::Rc;

use haskelujah_syntax_chirho::hs_chirho::{
    ImportLevelChirho, IsBootChirho, ModuleNameChirho, NameChirho, NameSpaceChirho, OccNameChirho,
    RdrNameChirho, SymbolChirho,
};

use super::gre_chirho::{
    GreChirho, ImpDeclSpecChirho, ImpItemSpecChirho, ImportSpecChirho, PkgQualChirho,
};
use super::info_chirho::GreInfoChirho;
use crate::checker_chirho::things_chirho::{FieldLabelChirho, TyConFlavourChirho};

/// `FieldsOrSelectors`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldsOrSelectorsChirho {
    /// A field counts only if there is a function to select it.
    WantNormalChirho,
    /// Whatever has the name.
    WantBothChirho,
    /// Nothing but fields.
    WantFieldChirho,
}

impl FieldsOrSelectorsChirho {
    /// `allowGRE`.
    pub fn allows_chirho(self, gre_chirho: &GreChirho) -> bool {
        match self {
            Self::WantBothChirho => true,
            Self::WantNormalChirho => {
                !gre_chirho.is_field_chirho() || gre_chirho.is_field_selector_chirho()
            }
            Self::WantFieldChirho => gre_chirho.is_field_chirho(),
        }
    }
}

/// `WhichGREs`: which name spaces beside the asked one answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhichGresChirho {
    SameNameSpaceChirho,
    RelevantGresChirho {
        include_field_selectors_chirho: FieldsOrSelectorsChirho,
        /// A field that is asked for may be a variable.
        lookup_variables_for_fields_chirho: bool,
        /// A name of a term may be a type constructor.
        lookup_ty_cons_as_well_chirho: bool,
    },
}

impl WhichGresChirho {
    /// `AllRelevantGREs`.
    pub const ALL_RELEVANT_CHIRHO: Self = Self::RelevantGresChirho {
        include_field_selectors_chirho: FieldsOrSelectorsChirho::WantBothChirho,
        lookup_variables_for_fields_chirho: true,
        lookup_ty_cons_as_well_chirho: true,
    };

    /// `RelevantGREsFOS`.
    pub fn relevant_chirho(fields_chirho: FieldsOrSelectorsChirho) -> Self {
        Self::RelevantGresChirho {
            include_field_selectors_chirho: fields_chirho,
            lookup_variables_for_fields_chirho: fields_chirho
                == FieldsOrSelectorsChirho::WantBothChirho,
            lookup_ty_cons_as_well_chirho: false,
        }
    }

    /// `greIsRelevant`.
    pub fn is_relevant_chirho(self, space_chirho: NameSpaceChirho, gre_chirho: &GreChirho) -> bool {
        let other_chirho = gre_chirho.space_chirho();
        if space_chirho == other_chirho {
            return true;
        }
        let Self::RelevantGresChirho {
            include_field_selectors_chirho,
            lookup_variables_for_fields_chirho,
            lookup_ty_cons_as_well_chirho,
        } = self
        else {
            return false;
        };
        let is_field_chirho = || {
            other_chirho.is_field_chirho()
                && include_field_selectors_chirho.allows_chirho(gre_chirho)
        };
        let is_ty_con_chirho = lookup_ty_cons_as_well_chirho && other_chirho.is_tc_cls_chirho();
        match space_chirho {
            NameSpaceChirho::VarNameChirho => is_field_chirho() || is_ty_con_chirho,
            NameSpaceChirho::FldNameChirho { .. } => {
                lookup_variables_for_fields_chirho
                    && (other_chirho == NameSpaceChirho::VarNameChirho
                        || is_field_chirho()
                        || is_ty_con_chirho)
            }
            NameSpaceChirho::DataNameChirho => is_ty_con_chirho,
            NameSpaceChirho::TvNameChirho | NameSpaceChirho::TcClsNameChirho => false,
        }
    }
}

/// `ParentGRE`: a type or class whose children are looked for.
#[derive(Clone, Debug)]
pub struct ParentGreChirho {
    pub parent_name_chirho: NameChirho,
    pub parent_info_chirho: GreInfoChirho,
}

impl ParentGreChirho {
    /// `childGREPriority`: whether the name could be a child of this parent, and how well it
    /// fits, the smaller the better.
    fn priority_chirho(
        &self,
        wanted_chirho: NameSpaceChirho,
        child_chirho: &GreChirho,
    ) -> Option<(i8, i8)> {
        let space_chirho = child_chirho.space_chirho();
        let is_class_chirho = matches!(
            self.parent_info_chirho,
            GreInfoChirho::IAmTyConChirho(TyConFlavourChirho::ClassFlavourChirho)
        );
        // A `type data` constructor is a type constructor and still a constructor.
        let is_data_chirho = space_chirho.is_data_con_chirho()
            || space_chirho.is_tc_cls_chirho()
                && matches!(
                    child_chirho.info_chirho(),
                    GreInfoChirho::IAmConLikeChirho(_)
                        | GreInfoChirho::IAmTyConChirho(
                            TyConFlavourChirho::PromotedDataConFlavourChirho
                        )
                );
        let same_space_chirho = space_chirho == wanted_chirho
            && (!space_chirho.is_tc_cls_chirho() || is_class_chirho || is_data_chirho);
        let both_terms_chirho = wanted_chirho.is_term_var_or_field_chirho()
            && space_chirho.is_term_var_or_field_chirho();
        let space_priority_chirho = if same_space_chirho || both_terms_chirho {
            0
        } else if wanted_chirho.is_value_level_chirho()
            && is_class_chirho
            && space_chirho.is_tc_cls_chirho()
        {
            1
        } else if wanted_chirho.is_tc_cls_chirho() && is_data_chirho {
            if is_class_chirho { 1 } else { -1 }
        } else {
            return None;
        };
        let parent_priority_chirho = match child_chirho.gre_par_chirho {
            Some(other_chirho) if other_chirho != self.parent_name_chirho => 1,
            _ => 0,
        };
        Some((parent_priority_chirho, space_priority_chirho))
    }
}

/// `highestPriorityGREs`: those that fit best, all equally well.
pub fn highest_priority_chirho<T, P: Ord>(
    candidates_chirho: impl IntoIterator<Item = T>,
    priority_chirho: impl Fn(&T) -> Option<P>,
) -> Vec<T> {
    let mut best_chirho: Option<P> = None;
    let mut found_chirho = Vec::new();
    for candidate_chirho in candidates_chirho {
        let Some(rank_chirho) = priority_chirho(&candidate_chirho) else {
            continue;
        };
        match &best_chirho {
            Some(known_chirho) if rank_chirho > *known_chirho => continue,
            Some(known_chirho) if rank_chirho == *known_chirho => {}
            _ => {
                found_chirho.clear();
                best_chirho = Some(rank_chirho);
            }
        }
        found_chirho.push(candidate_chirho);
    }
    found_chirho
}

type ByTextChirho =
    HashMap<SymbolChirho, Vec<GreChirho>, BuildHasherDefault<std::hash::DefaultHasher>>;

/// `GlobalRdrEnv`: things in scope by their spelling, whatever their name space. Each name
/// is there once, with every import that brings it.
#[derive(Clone, Debug, Default)]
pub struct GlobalRdrEnvChirho {
    by_text_chirho: ByTextChirho,
}

impl GlobalRdrEnvChirho {
    /// `mkGlobalRdrEnv`.
    pub fn new_chirho(gres_chirho: impl IntoIterator<Item = GreChirho>) -> Self {
        let mut env_chirho = Self::default();
        for gre_chirho in gres_chirho {
            env_chirho.insert_chirho(gre_chirho);
        }
        env_chirho
    }

    /// `extendGlobalRdrEnv`, with `insertGRE`.
    pub fn insert_chirho(&mut self, gre_chirho: GreChirho) {
        let gres_chirho = self
            .by_text_chirho
            .entry(gre_chirho.occ_chirho().text_chirho)
            .or_default();
        match gres_chirho
            .iter_mut()
            .find(|known_chirho| known_chirho.gre_name_chirho == gre_chirho.gre_name_chirho)
        {
            Some(known_chirho) => known_chirho.absorb_chirho(gre_chirho),
            None => gres_chirho.push(gre_chirho),
        }
    }

    /// `plusGlobalRdrEnv`.
    #[must_use]
    pub fn plus_chirho(mut self, other_chirho: Self) -> Self {
        if self.by_text_chirho.is_empty() {
            return other_chirho;
        }
        for gre_chirho in other_chirho.by_text_chirho.into_values().flatten() {
            self.insert_chirho(gre_chirho);
        }
        self
    }

    /// `globalRdrEnvElts`, in the order of their names.
    pub fn elements_chirho(&self) -> Vec<&GreChirho> {
        let mut gres_chirho: Vec<_> = self.by_text_chirho.values().flatten().collect();
        gres_chirho.sort_by(|a_chirho, b_chirho| {
            a_chirho
                .gre_name_chirho
                .stable_cmp_chirho(b_chirho.gre_name_chirho)
        });
        gres_chirho
    }

    /// Those with this spelling, of every name space.
    fn spelled_chirho(&self, text_chirho: SymbolChirho) -> &[GreChirho] {
        self.by_text_chirho
            .get(&text_chirho)
            .map_or(&[], Vec::as_slice)
    }

    /// `lookupGRE` of a `LookupOccName`.
    pub fn lookup_occ_chirho(
        &self,
        occ_chirho: OccNameChirho,
        which_chirho: WhichGresChirho,
    ) -> Vec<GreChirho> {
        self.spelled_chirho(occ_chirho.text_chirho)
            .iter()
            .filter(|gre_chirho| {
                which_chirho.is_relevant_chirho(occ_chirho.space_chirho, gre_chirho)
            })
            .cloned()
            .collect()
    }

    /// `lookupGRE` of a `LookupRdrName`: what the name as written can stand for, with only
    /// the imports that let it be written so.
    pub fn lookup_rdr_chirho(
        &self,
        rdr_chirho: RdrNameChirho,
        which_chirho: WhichGresChirho,
    ) -> Vec<GreChirho> {
        let occ_chirho = rdr_chirho.occ_chirho();
        self.spelled_chirho(occ_chirho.text_chirho)
            .iter()
            .filter_map(|gre_chirho| pick_chirho(rdr_chirho, gre_chirho))
            .filter(|gre_chirho| {
                which_chirho.is_relevant_chirho(occ_chirho.space_chirho, gre_chirho)
            })
            .collect()
    }

    /// `lookupGRE` of a `LookupExactName` in the name's own space: `lookupGRE_Name`.
    pub fn lookup_name_chirho(&self, name_chirho: NameChirho) -> Option<&GreChirho> {
        self.spelled_chirho(name_chirho.occ_chirho().text_chirho)
            .iter()
            .find(|gre_chirho| gre_chirho.gre_name_chirho == name_chirho)
    }

    /// `lookupGRE_FieldLabel`.
    pub fn lookup_field_label_chirho(&self, label_chirho: &FieldLabelChirho) -> Option<&GreChirho> {
        self.lookup_name_chirho(label_chirho.fl_selector_chirho)
    }

    /// `lookupGRE` of a `LookupChildren`.
    pub fn lookup_children_chirho(
        &self,
        parent_chirho: &ParentGreChirho,
        child_chirho: OccNameChirho,
    ) -> Vec<GreChirho> {
        highest_priority_chirho(
            self.spelled_chirho(child_chirho.text_chirho),
            |gre_chirho| parent_chirho.priority_chirho(child_chirho.space_chirho, gre_chirho),
        )
        .into_iter()
        .cloned()
        .collect()
    }

    /// `getGRE_NameQualifier_maybes`: whether the name is in scope, and the modules that
    /// qualify it if it is imported.
    pub fn qualifiers_chirho(&self, name_chirho: NameChirho) -> Option<Vec<ModuleNameChirho>> {
        let gre_chirho = self.lookup_name_chirho(name_chirho)?;
        if gre_chirho.gre_lcl_chirho {
            return None;
        }
        Some(
            gre_chirho
                .gre_imp_chirho
                .iter()
                .map(|spec_chirho| spec_chirho.is_decl_chirho.is_as_chirho)
                .collect(),
        )
    }

    /// `shadowNames`: inside a quotation, what it declares hides what was in scope. The
    /// hidden names can still be written with their module, unless the hiding is of the
    /// quotation's own names among each other.
    ///
    /// With `drop_only_qualified`, a name that is left only with its module goes altogether.
    #[must_use]
    pub fn shadow_chirho(mut self, drop_only_qualified_chirho: bool, news_chirho: &Self) -> Self {
        for (text_chirho, new_chirho) in &news_chirho.by_text_chirho {
            let Some(olds_chirho) = self.by_text_chirho.get_mut(text_chirho) else {
                continue;
            };
            let shadow_chirho = new_chirho.iter().map(ShadowedGresChirho::by_chirho).fold(
                ShadowedGresChirho::default(),
                ShadowedGresChirho::plus_chirho,
            );
            *olds_chirho = std::mem::take(olds_chirho)
                .into_iter()
                .filter_map(|old_chirho| {
                    if shadow_chirho.shadows_chirho(&old_chirho) {
                        hidden_chirho(old_chirho, drop_only_qualified_chirho)
                    } else {
                        Some(old_chirho)
                    }
                })
                .collect();
        }
        self.by_text_chirho
            .retain(|_, gres_chirho| !gres_chirho.is_empty());
        self
    }
}

/// `pickGREs`.
pub fn pick_chirho(rdr_chirho: RdrNameChirho, gre_chirho: &GreChirho) -> Option<GreChirho> {
    match rdr_chirho {
        RdrNameChirho::UnqualChirho(_) => gre_chirho.pick_unqual_chirho(),
        RdrNameChirho::QualChirho(module_chirho, _) => gre_chirho.pick_qual_chirho(module_chirho),
        RdrNameChirho::OrigChirho(..) | RdrNameChirho::ExactChirho(_) => None,
    }
}

/// `shadow` of `shadowNames`: only the qualified ways to the name are left.
fn hidden_chirho(old_chirho: GreChirho, drop_only_qualified_chirho: bool) -> Option<GreChirho> {
    let Some(module_chirho) = old_chirho.gre_name_chirho.module_chirho() else {
        return Some(old_chirho);
    };
    let mut specs_chirho = Vec::new();
    if old_chirho.gre_lcl_chirho {
        specs_chirho.push(ImportSpecChirho {
            is_decl_chirho: Rc::new(ImpDeclSpecChirho {
                is_mod_chirho: module_chirho,
                is_as_chirho: module_chirho.name_chirho,
                is_pkg_qual_chirho: PkgQualChirho::NoPkgQualChirho,
                is_qual_chirho: true,
                is_dloc_chirho: old_chirho.gre_name_chirho.span_chirho(),
                is_isboot_chirho: IsBootChirho::NotBootChirho,
                is_level_chirho: ImportLevelChirho::NormalLevelChirho,
            }),
            is_item_chirho: ImpItemSpecChirho::ImpAllChirho,
        });
    }
    for spec_chirho in &old_chirho.gre_imp_chirho {
        specs_chirho.push(ImportSpecChirho {
            is_decl_chirho: Rc::new(ImpDeclSpecChirho {
                is_qual_chirho: true,
                ..(*spec_chirho.is_decl_chirho).clone()
            }),
            is_item_chirho: spec_chirho.is_item_chirho,
        });
    }
    if specs_chirho.is_empty() || drop_only_qualified_chirho {
        return None;
    }
    Some(GreChirho {
        gre_lcl_chirho: false,
        gre_imp_chirho: specs_chirho,
        ..old_chirho
    })
}

/// `greClashesWith`: whether both cannot be declared in one module.
pub fn gre_clashes_with_chirho(new_chirho: &GreChirho, old_chirho: &GreChirho) -> bool {
    ShadowedGresChirho::by_chirho(new_chirho).shadows_chirho(old_chirho)
}

/// `ShadowedGREs`: the name spaces in which a new name takes the place of an old one.
#[derive(Default)]
struct ShadowedGresChirho {
    non_field_spaces_chirho: Vec<NameSpaceChirho>,
    fields_chirho: ShadowedFieldsChirho,
}

/// `ShadowedFieldGREs`.
enum ShadowedFieldsChirho {
    AllChirho,
    /// Fields that are functions too, and those of these records.
    SelectorsAndChirho(Vec<NameSpaceChirho>),
    SpacesChirho(Vec<NameSpaceChirho>),
}

impl Default for ShadowedFieldsChirho {
    fn default() -> Self {
        Self::SpacesChirho(Vec::new())
    }
}

impl ShadowedGresChirho {
    /// `greShadowedNameSpaces`.
    fn by_chirho(gre_chirho: &GreChirho) -> Self {
        let space_chirho = gre_chirho.space_chirho();
        let is_field_chirho = space_chirho.is_field_chirho();
        Self {
            non_field_spaces_chirho: if !is_field_chirho {
                vec![space_chirho]
            } else if gre_chirho.is_field_selector_chirho() {
                vec![NameSpaceChirho::VarNameChirho]
            } else {
                Vec::new()
            },
            fields_chirho: if space_chirho == NameSpaceChirho::VarNameChirho {
                ShadowedFieldsChirho::SelectorsAndChirho(Vec::new())
            } else if !is_field_chirho {
                ShadowedFieldsChirho::default()
            } else if gre_chirho.is_duplicate_field_chirho() {
                ShadowedFieldsChirho::SpacesChirho(vec![space_chirho])
            } else {
                ShadowedFieldsChirho::AllChirho
            },
        }
    }

    fn plus_chirho(mut self, mut other_chirho: Self) -> Self {
        use ShadowedFieldsChirho as F;
        self.non_field_spaces_chirho
            .append(&mut other_chirho.non_field_spaces_chirho);
        let fields_chirho = match (self.fields_chirho, other_chirho.fields_chirho) {
            (F::AllChirho, _) | (_, F::AllChirho) => F::AllChirho,
            (F::SpacesChirho(mut a_chirho), F::SpacesChirho(mut b_chirho)) => {
                a_chirho.append(&mut b_chirho);
                F::SpacesChirho(a_chirho)
            }
            (
                F::SelectorsAndChirho(mut a_chirho) | F::SpacesChirho(mut a_chirho),
                F::SelectorsAndChirho(mut b_chirho) | F::SpacesChirho(mut b_chirho),
            ) => {
                a_chirho.append(&mut b_chirho);
                F::SelectorsAndChirho(a_chirho)
            }
        };
        Self {
            non_field_spaces_chirho: self.non_field_spaces_chirho,
            fields_chirho,
        }
    }

    /// `greIsShadowed`.
    fn shadows_chirho(&self, old_chirho: &GreChirho) -> bool {
        let space_chirho = old_chirho.space_chirho();
        if !space_chirho.is_field_chirho() {
            return self.non_field_spaces_chirho.contains(&space_chirho);
        }
        match &self.fields_chirho {
            ShadowedFieldsChirho::AllChirho => true,
            ShadowedFieldsChirho::SelectorsAndChirho(spaces_chirho) => {
                spaces_chirho.contains(&space_chirho) || old_chirho.is_field_selector_chirho()
            }
            ShadowedFieldsChirho::SpacesChirho(spaces_chirho) => {
                spaces_chirho.contains(&space_chirho)
            }
        }
    }
}
