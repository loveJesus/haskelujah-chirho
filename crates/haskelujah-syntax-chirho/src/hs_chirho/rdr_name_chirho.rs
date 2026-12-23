// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names as a source writes them: GHC's `RdrName` (`compiler/GHC/Types/Name/Reader.hs`).

use std::fmt;
use std::hash::{Hash, Hasher};

use super::builtin_chirho::WiredThingChirho;
use super::name_chirho::{
    ModuleChirho, ModuleNameChirho, NameChirho, NameSpaceChirho, OccNameChirho,
};
use super::symbol_chirho::SymbolChirho;

/// The exact name of a thing a module defines equals the thing's original name.
#[derive(Clone, Copy)]
pub enum RdrNameChirho {
    /// `x`.
    UnqualChirho(OccNameChirho),
    /// `M.x`, by the name the import gave the module.
    QualChirho(ModuleNameChirho, OccNameChirho),
    /// The thing a known module defines, whether or not it is in scope.
    OrigChirho(ModuleChirho, OccNameChirho),
    /// A name already found: built-in syntax, or a name Template Haskell made.
    ExactChirho(NameChirho),
}

/// What two names must have in common to be equal: GHC's `Eq RdrName`, with `nukeExact`.
#[derive(PartialEq, Eq, Hash)]
#[allow(
    clippy::enum_variant_names,
    reason = "every variant carries the project's Chirho suffix"
)]
enum RdrNameKeyChirho {
    UnqualChirho(OccNameChirho),
    QualChirho(ModuleNameChirho, OccNameChirho),
    OrigChirho(ModuleChirho, OccNameChirho),
    LocalChirho(NameChirho),
}

impl PartialEq for RdrNameChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.key_chirho() == other_chirho.key_chirho()
    }
}

impl Eq for RdrNameChirho {}

impl Hash for RdrNameChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.key_chirho().hash(state_chirho);
    }
}

impl RdrNameChirho {
    fn key_chirho(self) -> RdrNameKeyChirho {
        match self {
            Self::UnqualChirho(occ_chirho) => RdrNameKeyChirho::UnqualChirho(occ_chirho),
            Self::QualChirho(module_chirho, occ_chirho) => {
                RdrNameKeyChirho::QualChirho(module_chirho, occ_chirho)
            }
            Self::OrigChirho(module_chirho, occ_chirho) => {
                RdrNameKeyChirho::OrigChirho(module_chirho, occ_chirho)
            }
            Self::ExactChirho(name_chirho) => match name_chirho.module_chirho() {
                Some(module_chirho) => {
                    RdrNameKeyChirho::OrigChirho(module_chirho, name_chirho.occ_chirho())
                }
                None => RdrNameKeyChirho::LocalChirho(name_chirho),
            },
        }
    }

    pub fn unqual_chirho(
        space_chirho: NameSpaceChirho,
        text_chirho: impl Into<SymbolChirho>,
    ) -> Self {
        Self::UnqualChirho(OccNameChirho::new_chirho(space_chirho, text_chirho))
    }

    pub fn qual_chirho(
        space_chirho: NameSpaceChirho,
        (module_chirho, text_chirho): (SymbolChirho, SymbolChirho),
    ) -> Self {
        Self::QualChirho(
            ModuleNameChirho(module_chirho),
            OccNameChirho::new_chirho(space_chirho, text_chirho),
        )
    }

    pub fn wired_chirho(thing_chirho: WiredThingChirho) -> Self {
        Self::ExactChirho(thing_chirho.name_chirho())
    }

    /// `rdrNameOcc`.
    pub fn occ_chirho(self) -> OccNameChirho {
        match self {
            Self::UnqualChirho(occ_chirho)
            | Self::QualChirho(_, occ_chirho)
            | Self::OrigChirho(_, occ_chirho) => occ_chirho,
            Self::ExactChirho(name_chirho) => name_chirho.occ_chirho(),
        }
    }

    pub fn space_chirho(self) -> NameSpaceChirho {
        self.occ_chirho().space_chirho
    }

    pub fn text_chirho(self) -> &'static str {
        self.occ_chirho().text_chirho.text_chirho()
    }

    pub fn is_unqual_chirho(self) -> bool {
        matches!(self, Self::UnqualChirho(_))
    }

    pub fn is_qual_chirho(self) -> bool {
        matches!(self, Self::QualChirho(..))
    }

    /// `isSrcRdrName`: as a source writes it.
    pub fn is_source_chirho(self) -> bool {
        self.is_unqual_chirho() || self.is_qual_chirho()
    }

    /// `isExact_maybe`.
    pub fn exact_chirho(self) -> Option<NameChirho> {
        match self {
            Self::ExactChirho(name_chirho) => Some(name_chirho),
            _ => None,
        }
    }

    /// `isOrig_maybe`.
    pub fn orig_chirho(self) -> Option<(ModuleChirho, OccNameChirho)> {
        match self {
            Self::OrigChirho(module_chirho, occ_chirho) => Some((module_chirho, occ_chirho)),
            _ => None,
        }
    }

    /// The same name of a source, spelled in another space; no other sort of name moves.
    fn moved_chirho(
        self,
        move_chirho: impl FnOnce(OccNameChirho) -> Option<OccNameChirho>,
    ) -> Option<Self> {
        match self {
            Self::UnqualChirho(occ_chirho) => move_chirho(occ_chirho).map(Self::UnqualChirho),
            Self::QualChirho(module_chirho, occ_chirho) => move_chirho(occ_chirho)
                .map(|occ_chirho| Self::QualChirho(module_chirho, occ_chirho)),
            Self::OrigChirho(..) | Self::ExactChirho(_) => None,
        }
    }

    /// `demoteRdrName`: the name of a term, for one written among types.
    pub fn demote_chirho(self) -> Option<Self> {
        self.moved_chirho(|occ_chirho| {
            let space_chirho = occ_chirho.space_chirho.demote_chirho()?;
            Some(occ_chirho.in_space_chirho(space_chirho))
        })
    }

    /// `demoteRdrNameTcCls`.
    pub fn demote_tc_cls_chirho(self) -> Option<Self> {
        self.moved_chirho(|occ_chirho| {
            let space_chirho = occ_chirho.space_chirho.demote_tc_cls_chirho()?;
            Some(occ_chirho.in_space_chirho(space_chirho))
        })
    }

    /// `demoteRdrNameTv`.
    pub fn demote_tv_chirho(self) -> Option<Self> {
        self.moved_chirho(|occ_chirho| {
            let space_chirho = occ_chirho.space_chirho.demote_tv_chirho()?;
            Some(occ_chirho.in_space_chirho(space_chirho))
        })
    }

    /// `promoteRdrName`.
    pub fn promote_chirho(self) -> Option<Self> {
        self.moved_chirho(OccNameChirho::promote_chirho)
    }

    pub fn is_data_con_chirho(self) -> bool {
        self.space_chirho().is_data_con_chirho()
    }

    pub fn is_type_var_chirho(self) -> bool {
        self.space_chirho().is_tv_chirho()
    }

    pub fn is_type_con_chirho(self) -> bool {
        self.space_chirho().is_tc_cls_chirho()
    }

    /// `isRdrDataCon` of a name that is an operator.
    pub fn is_symbol_chirho(self) -> bool {
        self.occ_chirho().is_symbol_chirho()
    }

    /// Whether the name is one piece of built-in notation.
    pub fn is_wired_chirho(self, thing_chirho: WiredThingChirho) -> bool {
        matches!(self, Self::ExactChirho(name_chirho)
            if name_chirho.wired_thing_chirho() == Some(thing_chirho))
    }

    /// `setRdrNameSpace`: the same name in another space, as when a type turns out to
    /// declare a constructor.
    pub fn in_space_chirho(self, space_chirho: NameSpaceChirho) -> Self {
        match self {
            Self::UnqualChirho(occ_chirho) => {
                Self::UnqualChirho(occ_chirho.in_space_chirho(space_chirho))
            }
            Self::QualChirho(module_chirho, occ_chirho) => {
                Self::QualChirho(module_chirho, occ_chirho.in_space_chirho(space_chirho))
            }
            Self::OrigChirho(module_chirho, occ_chirho) => {
                Self::OrigChirho(module_chirho, occ_chirho.in_space_chirho(space_chirho))
            }
            Self::ExactChirho(name_chirho) => exact_in_space_chirho(name_chirho, space_chirho),
        }
    }
}

/// `setRdrNameSpace` of an exact name, with `setWiredInNameSpace`: a tuple type becomes the
/// tuple's constructor and the list type becomes the empty list, and back.
fn exact_in_space_chirho(name_chirho: NameChirho, space_chirho: NameSpaceChirho) -> RdrNameChirho {
    let occ_chirho = name_chirho.occ_chirho().in_space_chirho(space_chirho);
    if let Some(thing_chirho) = name_chirho.wired_thing_chirho() {
        if name_chirho.occ_chirho().space_chirho == space_chirho {
            return RdrNameChirho::ExactChirho(name_chirho);
        }
        use WiredThingChirho as T;
        return match thing_chirho {
            T::TupleTyConChirho(boxity_chirho, arity_chirho) => {
                RdrNameChirho::wired_chirho(T::TupleDataConChirho(boxity_chirho, arity_chirho))
            }
            T::TupleDataConChirho(boxity_chirho, arity_chirho) => {
                RdrNameChirho::wired_chirho(T::TupleTyConChirho(boxity_chirho, arity_chirho))
            }
            T::ListTyConChirho => RdrNameChirho::wired_chirho(T::NilDataConChirho),
            T::NilDataConChirho => RdrNameChirho::wired_chirho(T::ListTyConChirho),
            _ => RdrNameChirho::UnqualChirho(occ_chirho),
        };
    }
    match name_chirho.module_chirho() {
        Some(module_chirho) => RdrNameChirho::OrigChirho(module_chirho, occ_chirho),
        None => RdrNameChirho::ExactChirho(NameChirho::system_chirho(
            occ_chirho,
            name_chirho.span_chirho(),
        )),
    }
}

impl From<NameChirho> for RdrNameChirho {
    /// `nameRdrName`.
    fn from(name_chirho: NameChirho) -> Self {
        Self::ExactChirho(name_chirho)
    }
}

impl fmt::Display for RdrNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnqualChirho(occ_chirho) => write!(f_chirho, "{occ_chirho}"),
            Self::QualChirho(module_chirho, occ_chirho) => {
                write!(f_chirho, "{module_chirho}.{occ_chirho}")
            }
            Self::OrigChirho(module_chirho, occ_chirho) => {
                write!(f_chirho, "{}.{occ_chirho}", module_chirho.name_chirho)
            }
            Self::ExactChirho(name_chirho) => write!(f_chirho, "{name_chirho}"),
        }
    }
}

impl fmt::Debug for RdrNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnqualChirho(occ_chirho) => write!(f_chirho, "{occ_chirho:?}"),
            Self::QualChirho(module_chirho, occ_chirho) => {
                write!(f_chirho, "{module_chirho}.{occ_chirho:?}")
            }
            Self::OrigChirho(module_chirho, occ_chirho) => {
                write!(f_chirho, "Orig({module_chirho}.{occ_chirho:?})")
            }
            Self::ExactChirho(name_chirho) => write!(f_chirho, "Exact({name_chirho:?})"),
        }
    }
}

/// `WithUserRdr`: a name, and how the source wrote it.
#[derive(Clone, Copy, Debug)]
pub struct WithUserRdrChirho {
    pub rdr_chirho: RdrNameChirho,
    pub name_chirho: NameChirho,
}

impl WithUserRdrChirho {
    pub fn new_chirho(rdr_chirho: RdrNameChirho, name_chirho: NameChirho) -> Self {
        Self {
            rdr_chirho,
            name_chirho,
        }
    }

    /// `noUserRdr`: for a name the source did not write.
    pub fn generated_chirho(name_chirho: NameChirho) -> Self {
        Self::new_chirho(RdrNameChirho::ExactChirho(name_chirho), name_chirho)
    }
}
