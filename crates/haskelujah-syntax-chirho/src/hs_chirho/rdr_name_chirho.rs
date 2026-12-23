// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names as a source writes them: GHC's `RdrName` (`compiler/GHC/Types/Name/Reader.hs`).

use std::fmt;

use super::builtin_chirho::WiredThingChirho;
use super::name_chirho::{
    ModuleChirho, ModuleNameChirho, NameChirho, NameSpaceChirho, OccNameChirho,
};
use super::symbol_chirho::SymbolChirho;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

impl RdrNameChirho {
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
