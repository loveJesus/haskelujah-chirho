// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! A module as written, with its imports and exports: `compiler/Language/Haskell/Syntax.hs`
//! and `Language/Haskell/Syntax/ImpExp.hs`.

use super::basic_chirho::{IsBootChirho, LChirho, WarningTxtChirho};
use super::declaration_chirho::LHsDeclChirho;
use super::name_chirho::ModuleNameChirho;
use super::pass_chirho::PassChirho;
use super::symbol_chirho::SymbolChirho;
use super::type_chirho::LIdChirho;

pub type LImportDeclChirho<P> = LChirho<ImportDeclChirho<P>>;
pub type LIEChirho<P> = LChirho<IEChirho<P>>;
pub type LIEWrappedNameChirho<P> = LChirho<IEWrappedNameChirho<P>>;

#[derive(Clone, Debug)]
pub struct HsModuleChirho<P: PassChirho> {
    /// Absent when the source has no `module` header, and so is `Main`.
    pub name_chirho: Option<LChirho<ModuleNameChirho>>,
    pub deprecation_chirho: Option<LChirho<WarningTxtChirho>>,
    pub exports_chirho: Option<LChirho<Vec<LIEChirho<P>>>>,
    pub imports_chirho: Vec<LImportDeclChirho<P>>,
    pub declarations_chirho: Vec<LHsDeclChirho<P>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImportQualifiedChirho {
    NotQualifiedChirho,
    QualifiedPreChirho,
    QualifiedPostChirho,
}

/// `import splice` and `import quote`: at which stage the names may be used.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImportLevelChirho {
    NormalLevelChirho,
    QuoteLevelChirho,
    SpliceLevelChirho,
}

#[derive(Clone, Debug)]
pub struct ImportDeclChirho<P: PassChirho> {
    /// Added by the compiler, as the import of `Prelude` is.
    pub implicit_chirho: bool,
    pub name_chirho: LChirho<ModuleNameChirho>,
    /// `import "package" M`.
    pub package_chirho: Option<SymbolChirho>,
    pub source_chirho: IsBootChirho,
    pub level_chirho: ImportLevelChirho,
    pub safe_chirho: bool,
    pub qualified_chirho: ImportQualifiedChirho,
    pub as_chirho: Option<LChirho<ModuleNameChirho>>,
    pub list_chirho: Option<(ImportListChirho, LChirho<Vec<LIEChirho<P>>>)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImportListChirho {
    ExactlyChirho,
    /// `hiding`.
    EverythingButChirho,
}

/// One item of an import or export list.
#[derive(Clone, Debug)]
pub enum IEChirho<P: PassChirho> {
    IEVarChirho(Option<LChirho<WarningTxtChirho>>, LIEWrappedNameChirho<P>),
    /// `T`.
    IEThingAbsChirho(Option<LChirho<WarningTxtChirho>>, LIEWrappedNameChirho<P>),
    /// `T(..)`.
    IEThingAllChirho(Option<LChirho<WarningTxtChirho>>, LIEWrappedNameChirho<P>),
    IEThingWithChirho {
        warning_chirho: Option<LChirho<WarningTxtChirho>>,
        name_chirho: LIEWrappedNameChirho<P>,
        /// Before which of the names a `..` stands.
        wildcard_chirho: Option<usize>,
        with_chirho: Vec<LIEWrappedNameChirho<P>>,
    },
    IEModuleContentsChirho(Option<LChirho<WarningTxtChirho>>, LChirho<ModuleNameChirho>),
}

#[derive(Clone, Debug)]
pub enum IEWrappedNameChirho<P: PassChirho> {
    IENameChirho(LIdChirho<P>),
    /// `default C`.
    IEDefaultChirho(LIdChirho<P>),
    /// `pattern P`.
    IEPatternChirho(LIdChirho<P>),
    /// `type (+)`.
    IETypeChirho(LIdChirho<P>),
    /// `data P`.
    IEDataChirho(LIdChirho<P>),
}

impl<P: PassChirho> IEWrappedNameChirho<P> {
    /// `ieLWrappedName`.
    pub fn name_chirho(&self) -> &LIdChirho<P> {
        match self {
            Self::IENameChirho(name_chirho)
            | Self::IEDefaultChirho(name_chirho)
            | Self::IEPatternChirho(name_chirho)
            | Self::IETypeChirho(name_chirho)
            | Self::IEDataChirho(name_chirho) => name_chirho,
        }
    }
}
