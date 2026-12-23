// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! One thing in scope at the top level and how it came to be: `GlobalRdrElt`, with the
//! import specifications (`compiler/GHC/Types/Name/Reader.hs`).
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use std::cell::OnceCell;
use std::cmp::Ordering;
use std::rc::Rc;

use haskelujah_span_chirho::SpanChirho;
use haskelujah_syntax_chirho::hs_chirho::{
    ImportLevelChirho, IsBootChirho, ModuleChirho, ModuleNameChirho, NameChirho, NameSpaceChirho,
    OccNameChirho, RdrNameChirho, UnitIdChirho,
};

use super::info_chirho::{
    ConInfoChirho, ConLikeNameChirho, GreInfoChirho, RecFieldInfoChirho, imported_info_chirho,
};
use crate::checker_chirho::things_chirho::{FieldLabelChirho, TyConFlavourChirho};

/// `ThLevelIndex`: how many quotations deep a thing is, a splice counting back.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct ThLevelIndexChirho(pub i32);

impl ThLevelIndexChirho {
    pub const TOP_CHIRHO: Self = Self(0);

    /// `incThLevelIndex`.
    #[must_use]
    pub fn quoted_chirho(self) -> Self {
        Self(self.0 + 1)
    }

    /// `decThLevelIndex`.
    #[must_use]
    pub fn spliced_chirho(self) -> Self {
        Self(self.0 - 1)
    }
}

impl From<ImportLevelChirho> for ThLevelIndexChirho {
    /// `thLevelIndexFromImportLevel`.
    fn from(level_chirho: ImportLevelChirho) -> Self {
        match level_chirho {
            ImportLevelChirho::NormalLevelChirho => Self::TOP_CHIRHO,
            ImportLevelChirho::SpliceLevelChirho => Self::TOP_CHIRHO.spliced_chirho(),
            ImportLevelChirho::QuoteLevelChirho => Self::TOP_CHIRHO.quoted_chirho(),
        }
    }
}

/// `PkgQual`: the package an import names.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PkgQualChirho {
    NoPkgQualChirho,
    ThisPkgChirho(UnitIdChirho),
    OtherPkgChirho(UnitIdChirho),
}

/// `ImpDeclSpec`: an import declaration as far as the names it brings are concerned.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ImpDeclSpecChirho {
    pub is_mod_chirho: ModuleChirho,
    /// The name that qualifies: that after `as`, or the module's.
    pub is_as_chirho: ModuleNameChirho,
    pub is_pkg_qual_chirho: PkgQualChirho,
    /// `import qualified`: there is no unqualified name.
    pub is_qual_chirho: bool,
    pub is_dloc_chirho: SpanChirho,
    pub is_isboot_chirho: IsBootChirho,
    pub is_level_chirho: ImportLevelChirho,
}

/// `ImpItemSpec`: how an import brings a name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ImpItemSpecChirho {
    /// No list, or a `hiding` list without the name.
    ImpAllChirho,
    /// An item of the list. Not explicit is what `T(..)` brings beside `T`.
    ImpSomeChirho {
        is_explicit_chirho: bool,
        is_iloc_chirho: SpanChirho,
    },
}

/// `ImportSpec`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ImportSpecChirho {
    pub is_decl_chirho: Rc<ImpDeclSpecChirho>,
    pub is_item_chirho: ImpItemSpecChirho,
}

impl ImportSpecChirho {
    /// `importSpecLoc`.
    pub fn span_chirho(&self) -> SpanChirho {
        match self.is_item_chirho {
            ImpItemSpecChirho::ImpAllChirho => self.is_decl_chirho.is_dloc_chirho,
            ImpItemSpecChirho::ImpSomeChirho { is_iloc_chirho, .. } => is_iloc_chirho,
        }
    }

    /// `unQualSpecOK`.
    pub fn unqual_ok_chirho(&self) -> bool {
        !self.is_decl_chirho.is_qual_chirho
    }

    /// `qualSpecOK`.
    pub fn qual_ok_chirho(&self, module_chirho: ModuleNameChirho) -> bool {
        self.is_decl_chirho.is_as_chirho == module_chirho
    }

    /// `isExplicitItem`.
    pub fn is_explicit_chirho(&self) -> bool {
        matches!(
            self.is_item_chirho,
            ImpItemSpecChirho::ImpSomeChirho {
                is_explicit_chirho: true,
                ..
            }
        )
    }
}

/// `bestImport`: the import to name when one is enough. One that gives the unqualified name
/// comes first, then one without a list, then the first of the source.
///
/// # Panics
///
/// If there is none.
pub fn best_import_chirho(specs_chirho: &[ImportSpecChirho]) -> &ImportSpecChirho {
    let item_rank_chirho = |spec_chirho: &ImportSpecChirho| match spec_chirho.is_item_chirho {
        ImpItemSpecChirho::ImpAllChirho => 0,
        ImpItemSpecChirho::ImpSomeChirho {
            is_explicit_chirho, ..
        } => 1 + u8::from(is_explicit_chirho),
    };
    specs_chirho
        .iter()
        .min_by(|a_chirho, b_chirho| {
            a_chirho
                .is_decl_chirho
                .is_qual_chirho
                .cmp(&b_chirho.is_decl_chirho.is_qual_chirho)
                .then_with(|| item_rank_chirho(a_chirho).cmp(&item_rank_chirho(b_chirho)))
                .then_with(|| {
                    leftmost_smallest_chirho(
                        a_chirho.is_decl_chirho.is_dloc_chirho,
                        b_chirho.is_decl_chirho.is_dloc_chirho,
                    )
                })
        })
        .expect("a name that is imported has an import")
}

/// `leftmost_smallest`: by where a span begins, then by where it ends.
pub fn leftmost_smallest_chirho(a_chirho: SpanChirho, b_chirho: SpanChirho) -> Ordering {
    a_chirho
        .start_chirho()
        .cmp(&b_chirho.start_chirho())
        .then_with(|| a_chirho.end_chirho().cmp(&b_chirho.end_chirho()))
}

/// `GlobalRdrElt`.
#[derive(Clone, Debug)]
pub struct GreChirho {
    pub gre_name_chirho: NameChirho,
    /// `Parent`: the type or class whose `(..)` has the name. Nothing is `NoParent`.
    pub gre_par_chirho: Option<NameChirho>,
    /// Declared in this module.
    pub gre_lcl_chirho: bool,
    pub gre_imp_chirho: Vec<ImportSpecChirho>,
    /// Of an imported name, found when it is first asked for.
    pub(super) info_chirho: Rc<OnceCell<GreInfoChirho>>,
}

impl GreChirho {
    fn new_chirho(
        gre_name_chirho: NameChirho,
        gre_par_chirho: Option<NameChirho>,
        gre_lcl_chirho: bool,
        gre_imp_chirho: Vec<ImportSpecChirho>,
        info_chirho: OnceCell<GreInfoChirho>,
    ) -> Self {
        Self {
            gre_name_chirho,
            gre_par_chirho,
            gre_lcl_chirho,
            gre_imp_chirho,
            info_chirho: Rc::new(info_chirho),
        }
    }

    /// `mkGRE` of a name that an import brings.
    pub fn imported_chirho(
        spec_chirho: ImportSpecChirho,
        parent_chirho: Option<NameChirho>,
        name_chirho: NameChirho,
    ) -> Self {
        Self::new_chirho(
            name_chirho,
            parent_chirho,
            false,
            vec![spec_chirho],
            OnceCell::new(),
        )
    }

    /// `mkExactGRE`: a name that is not found by its spelling.
    pub fn exact_chirho(name_chirho: NameChirho, info_chirho: GreInfoChirho) -> Self {
        Self::new_chirho(
            name_chirho,
            None,
            false,
            Vec::new(),
            OnceCell::from(info_chirho),
        )
    }

    /// `mkExactGRE` of a name another module defines.
    pub fn exact_imported_chirho(name_chirho: NameChirho) -> Self {
        Self::new_chirho(name_chirho, None, false, Vec::new(), OnceCell::new())
    }

    /// `mkLocalGRE`.
    pub fn local_chirho(
        info_chirho: GreInfoChirho,
        parent_chirho: Option<NameChirho>,
        name_chirho: NameChirho,
    ) -> Self {
        Self::new_chirho(
            name_chirho,
            parent_chirho,
            true,
            Vec::new(),
            OnceCell::from(info_chirho),
        )
    }

    /// `mkLocalVanillaGRE`.
    pub fn local_vanilla_chirho(
        parent_chirho: Option<NameChirho>,
        name_chirho: NameChirho,
    ) -> Self {
        Self::local_chirho(GreInfoChirho::VanillaChirho, parent_chirho, name_chirho)
    }

    /// `mkLocalTyConGRE`.
    pub fn local_ty_con_chirho(
        flavour_chirho: TyConFlavourChirho<NameChirho>,
        name_chirho: NameChirho,
    ) -> Self {
        let parent_chirho = match flavour_chirho {
            TyConFlavourChirho::OpenFamilyFlavourChirho(_, parent_chirho) => parent_chirho,
            _ => None,
        };
        Self::local_chirho(
            GreInfoChirho::IAmTyConChirho(flavour_chirho),
            parent_chirho,
            name_chirho,
        )
    }

    /// `mkLocalConLikeGRE`.
    pub fn local_con_like_chirho(
        parent_chirho: Option<NameChirho>,
        (con_chirho, info_chirho): (ConLikeNameChirho, ConInfoChirho),
    ) -> Self {
        Self::local_chirho(
            GreInfoChirho::IAmConLikeChirho(info_chirho),
            parent_chirho,
            con_chirho.name_chirho(),
        )
    }

    /// `greInfo`.
    pub fn info_chirho(&self) -> &GreInfoChirho {
        self.info_chirho
            .get_or_init(|| imported_info_chirho(self.gre_name_chirho))
    }

    /// `greOccName`.
    pub fn occ_chirho(&self) -> OccNameChirho {
        self.gre_name_chirho.occ_chirho()
    }

    pub fn space_chirho(&self) -> NameSpaceChirho {
        self.occ_chirho().space_chirho
    }

    /// `isImportedGRE`.
    pub fn is_imported_chirho(&self) -> bool {
        !self.gre_imp_chirho.is_empty()
    }

    /// `isRecFldGRE`.
    pub fn is_field_chirho(&self) -> bool {
        self.space_chirho().is_field_chirho()
    }

    /// `recFieldInfo_maybe`.
    pub fn field_info_chirho(&self) -> Option<&RecFieldInfoChirho> {
        match self.info_chirho() {
            GreInfoChirho::IAmRecFieldChirho(info_chirho) => Some(info_chirho),
            _ => None,
        }
    }

    /// `greFieldLabel_maybe`.
    pub fn field_label_chirho(&self) -> Option<FieldLabelChirho> {
        if !self.is_field_chirho() {
            return None;
        }
        self.field_info_chirho()
            .map(|info_chirho| info_chirho.rec_field_label_chirho)
    }

    /// `recFieldConLike_maybe`.
    pub fn con_info_chirho(&self) -> Option<&ConInfoChirho> {
        match self.info_chirho() {
            GreInfoChirho::IAmConLikeChirho(info_chirho) => Some(info_chirho),
            _ => None,
        }
    }

    /// `isDuplicateRecFldGRE`.
    pub fn is_duplicate_field_chirho(&self) -> bool {
        self.field_label_chirho()
            .is_some_and(|label_chirho| label_chirho.fl_has_duplicate_record_fields_chirho)
    }

    /// `isNoFieldSelectorGRE`.
    pub fn is_field_without_selector_chirho(&self) -> bool {
        self.field_label_chirho()
            .is_some_and(|label_chirho| !label_chirho.fl_has_field_selector_chirho)
    }

    /// `isFieldSelectorGRE`.
    pub fn is_field_selector_chirho(&self) -> bool {
        self.field_label_chirho()
            .is_some_and(|label_chirho| label_chirho.fl_has_field_selector_chirho)
    }

    /// `greLevels`.
    pub fn levels_chirho(&self) -> Vec<ImportLevelChirho> {
        if self.gre_lcl_chirho {
            return vec![ImportLevelChirho::NormalLevelChirho];
        }
        let mut levels_chirho: Vec<ImportLevelChirho> = Vec::new();
        for spec_chirho in &self.gre_imp_chirho {
            let level_chirho = spec_chirho.is_decl_chirho.is_level_chirho;
            if !levels_chirho.contains(&level_chirho) {
                levels_chirho.push(level_chirho);
            }
        }
        levels_chirho
    }

    /// `pickLevelZeroGRE`.
    pub fn is_at_level_zero_chirho(&self) -> bool {
        self.levels_chirho()
            .contains(&ImportLevelChirho::NormalLevelChirho)
    }

    /// `greRdrNames`: every way to write the name.
    pub fn rdr_names_chirho(&self) -> Vec<RdrNameChirho> {
        let occ_chirho = self.occ_chirho();
        let mut names_chirho = Vec::new();
        if self.gre_lcl_chirho {
            names_chirho.push(RdrNameChirho::UnqualChirho(occ_chirho));
        }
        for spec_chirho in &self.gre_imp_chirho {
            if spec_chirho.unqual_ok_chirho() {
                names_chirho.push(RdrNameChirho::UnqualChirho(occ_chirho));
            }
            names_chirho.push(RdrNameChirho::QualChirho(
                spec_chirho.is_decl_chirho.is_as_chirho,
                occ_chirho,
            ));
        }
        names_chirho
    }

    /// `greSrcSpan`: where the name is declared, or the import that brings it.
    pub fn span_chirho(&self) -> SpanChirho {
        if self.gre_lcl_chirho {
            return self.gre_name_chirho.span_chirho();
        }
        self.gre_imp_chirho
            .first()
            .map_or(SpanChirho::DUMMY_CHIRHO, |spec_chirho| {
                spec_chirho.is_decl_chirho.is_dloc_chirho
            })
    }

    /// `unQualOK`.
    pub fn unqual_ok_chirho(&self) -> bool {
        self.gre_lcl_chirho
            || self
                .gre_imp_chirho
                .iter()
                .any(ImportSpecChirho::unqual_ok_chirho)
    }

    /// `pickUnqualGRE`: with only the imports that give the unqualified name.
    pub fn pick_unqual_chirho(&self) -> Option<Self> {
        self.picked_chirho(self.gre_lcl_chirho, ImportSpecChirho::unqual_ok_chirho)
    }

    /// `pickQualGRE`: with only the imports that give the name so qualified.
    pub fn pick_qual_chirho(&self, module_chirho: ModuleNameChirho) -> Option<Self> {
        let is_from_chirho = self
            .gre_name_chirho
            .module_chirho()
            .is_some_and(|own_chirho| own_chirho.name_chirho == module_chirho);
        self.picked_chirho(self.gre_lcl_chirho && is_from_chirho, |spec_chirho| {
            spec_chirho.qual_ok_chirho(module_chirho)
        })
    }

    fn picked_chirho(
        &self,
        gre_lcl_chirho: bool,
        keep_chirho: impl Fn(&ImportSpecChirho) -> bool,
    ) -> Option<Self> {
        let gre_imp_chirho: Vec<_> = self
            .gre_imp_chirho
            .iter()
            .filter(|spec_chirho| keep_chirho(spec_chirho))
            .cloned()
            .collect();
        if !gre_lcl_chirho && gre_imp_chirho.is_empty() {
            return None;
        }
        Some(Self {
            gre_lcl_chirho,
            gre_imp_chirho,
            info_chirho: Rc::clone(&self.info_chirho),
            ..*self
        })
    }

    /// `pickBothGRE`: in scope with the qualifier and without, as `module M` in an export
    /// list asks.
    pub fn pick_both_chirho(&self, module_chirho: ModuleNameChirho) -> Option<(Self, Self)> {
        if self.gre_name_chirho.is_builtin_syntax_chirho() {
            return None;
        }
        Some((
            self.pick_qual_chirho(module_chirho)?,
            self.pick_unqual_chirho()?,
        ))
    }

    /// `plusGRE`: the same thing, come in two ways.
    pub fn absorb_chirho(&mut self, other_chirho: Self) {
        self.gre_lcl_chirho |= other_chirho.gre_lcl_chirho;
        self.gre_par_chirho = self.gre_par_chirho.or(other_chirho.gre_par_chirho);
        for spec_chirho in other_chirho.gre_imp_chirho {
            self.gre_imp_chirho.push(spec_chirho);
        }
        // `plusGREInfo` keeps the second, which is the newer.
        if other_chirho.info_chirho.get().is_some() {
            self.info_chirho = other_chirho.info_chirho;
        }
    }
}

/// `mkLocalFieldGREs`: the fields of a declaration's constructors, each once, with the
/// constructors that have it.
pub fn local_field_gres_chirho(
    parent_chirho: Option<NameChirho>,
    cons_chirho: &[(ConLikeNameChirho, ConInfoChirho)],
) -> Vec<GreChirho> {
    let mut fields_chirho: Vec<RecFieldInfoChirho> = Vec::new();
    for (con_chirho, info_chirho) in cons_chirho {
        for label_chirho in info_chirho.fields_chirho() {
            let known_chirho = fields_chirho.iter_mut().find(|known_chirho| {
                known_chirho.rec_field_label_chirho.fl_selector_chirho
                    == label_chirho.fl_selector_chirho
            });
            match known_chirho {
                Some(known_chirho) => {
                    if !known_chirho.rec_field_cons_chirho.contains(con_chirho) {
                        known_chirho.rec_field_cons_chirho.push(*con_chirho);
                    }
                }
                None => fields_chirho.push(RecFieldInfoChirho {
                    rec_field_label_chirho: *label_chirho,
                    rec_field_cons_chirho: vec![*con_chirho],
                }),
            }
        }
    }
    fields_chirho
        .into_iter()
        .map(|info_chirho| {
            let name_chirho = info_chirho.rec_field_label_chirho.fl_selector_chirho;
            GreChirho::local_chirho(
                GreInfoChirho::IAmRecFieldChirho(info_chirho),
                parent_chirho,
                name_chirho,
            )
        })
        .collect()
}
