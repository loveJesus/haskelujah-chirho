// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names: GHC's `Module`, `NameSpace`, `OccName` and `Name`
//! (`compiler/GHC/Types/Name.hs`, `GHC/Types/Name/Occurrence.hs`, `GHC/Unit/Types.hs`),
//! and its original-name cache (`GHC/Types/Name/Cache.hs`).
//!
//! A [`NameChirho`] is one pointer and equal by its unique. An external name has one
//! unique for its module and occurrence, whoever asks for it first: a source that mentions
//! it, an interface that declares it, or the parser for built-in syntax.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{self, AtomicU32};
use std::sync::{LazyLock, Mutex, PoisonError};

use haskelujah_span_chirho::SpanChirho;

use super::builtin_chirho::{WiredThingChirho, wired_thing_chirho};
use super::symbol_chirho::SymbolChirho;

/// A module name as written, dots included.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModuleNameChirho(pub SymbolChirho);

/// A package unit, such as `base` or `main`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitIdChirho(pub SymbolChirho);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModuleChirho {
    pub unit_chirho: UnitIdChirho,
    pub name_chirho: ModuleNameChirho,
}

impl ModuleChirho {
    pub fn new_chirho(unit_chirho: &str, name_chirho: &str) -> Self {
        Self {
            unit_chirho: UnitIdChirho(unit_chirho.into()),
            name_chirho: ModuleNameChirho(name_chirho.into()),
        }
    }
}

/// What kind of thing an occurrence names. A record field lives in the space of the first
/// constructor that has it, so two records of a module can share a field name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum NameSpaceChirho {
    VarNameChirho,
    FldNameChirho { parent_chirho: SymbolChirho },
    DataNameChirho,
    TvNameChirho,
    TcClsNameChirho,
}

impl NameSpaceChirho {
    pub fn is_data_con_chirho(self) -> bool {
        self == Self::DataNameChirho
    }

    pub fn is_tc_cls_chirho(self) -> bool {
        self == Self::TcClsNameChirho
    }

    pub fn is_tv_chirho(self) -> bool {
        self == Self::TvNameChirho
    }

    pub fn is_field_chirho(self) -> bool {
        matches!(self, Self::FldNameChirho { .. })
    }

    /// A type-level space: type variables, type constructors and classes.
    pub fn is_type_level_chirho(self) -> bool {
        matches!(self, Self::TvNameChirho | Self::TcClsNameChirho)
    }

    /// `isVarNameSpace`: type variables count, as in GHC.
    pub fn is_var_chirho(self) -> bool {
        matches!(self, Self::TvNameChirho | Self::VarNameChirho)
    }

    /// `isValNameSpace`.
    pub fn is_value_level_chirho(self) -> bool {
        !self.is_type_level_chirho()
    }

    /// `isTermVarOrFieldNameSpace`.
    pub fn is_term_var_or_field_chirho(self) -> bool {
        matches!(self, Self::VarNameChirho | Self::FldNameChirho { .. })
    }

    /// `demoteNameSpace`: the term-level space beside a type-level one.
    pub fn demote_chirho(self) -> Option<Self> {
        self.demote_tc_cls_chirho()
            .or_else(|| self.demote_tv_chirho())
    }

    /// `demoteTcClsNameSpace`.
    pub fn demote_tc_cls_chirho(self) -> Option<Self> {
        self.is_tc_cls_chirho().then_some(Self::DataNameChirho)
    }

    /// `demoteTvNameSpace`.
    pub fn demote_tv_chirho(self) -> Option<Self> {
        self.is_tv_chirho().then_some(Self::VarNameChirho)
    }

    /// `promoteNameSpace`.
    pub fn promote_chirho(self) -> Option<Self> {
        match self {
            Self::DataNameChirho => Some(Self::TcClsNameChirho),
            Self::VarNameChirho => Some(Self::TvNameChirho),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OccNameChirho {
    pub space_chirho: NameSpaceChirho,
    pub text_chirho: SymbolChirho,
}

impl OccNameChirho {
    pub fn new_chirho(space_chirho: NameSpaceChirho, text_chirho: impl Into<SymbolChirho>) -> Self {
        Self {
            space_chirho,
            text_chirho: text_chirho.into(),
        }
    }

    pub fn var_chirho(text_chirho: impl Into<SymbolChirho>) -> Self {
        Self::new_chirho(NameSpaceChirho::VarNameChirho, text_chirho)
    }

    pub fn data_chirho(text_chirho: impl Into<SymbolChirho>) -> Self {
        Self::new_chirho(NameSpaceChirho::DataNameChirho, text_chirho)
    }

    pub fn tv_chirho(text_chirho: impl Into<SymbolChirho>) -> Self {
        Self::new_chirho(NameSpaceChirho::TvNameChirho, text_chirho)
    }

    pub fn tc_chirho(text_chirho: impl Into<SymbolChirho>) -> Self {
        Self::new_chirho(NameSpaceChirho::TcClsNameChirho, text_chirho)
    }

    pub fn in_space_chirho(self, space_chirho: NameSpaceChirho) -> Self {
        Self {
            space_chirho,
            ..self
        }
    }

    /// `promoteOccName`: an operator of terms is a type constructor among types.
    pub fn promote_chirho(self) -> Option<Self> {
        let space_chirho = self.space_chirho.promote_chirho()?;
        let is_operator_chirho =
            space_chirho.is_tv_chirho() && is_var_symbol_chirho(&self.text_chirho);
        Some(self.in_space_chirho(if is_operator_chirho {
            NameSpaceChirho::TcClsNameChirho
        } else {
            space_chirho
        }))
    }

    /// `mkRecFieldOccFS`, and `varToRecFieldOcc` of a variable: the field of the record
    /// whose first constructor has this name.
    pub fn field_chirho(con_chirho: SymbolChirho, text_chirho: SymbolChirho) -> Self {
        Self::new_chirho(
            NameSpaceChirho::FldNameChirho {
                parent_chirho: con_chirho,
            },
            text_chirho,
        )
    }

    /// `recFieldToVarOcc`.
    #[must_use]
    pub fn field_to_var_chirho(self) -> Self {
        self.in_space_chirho(NameSpaceChirho::VarNameChirho)
    }

    /// `isSymOcc`: written between operands without backquotes.
    pub fn is_symbol_chirho(self) -> bool {
        is_symbolic_text_chirho(&self.text_chirho)
    }

    /// `startsWithUnderscore`.
    pub fn starts_with_underscore_chirho(self) -> bool {
        self.text_chirho.starts_with('_')
    }
}

/// `isLexSym`: the text is an operator, of a constructor or of a variable.
pub fn is_symbolic_text_chirho(text_chirho: &str) -> bool {
    let Some(first_chirho) = text_chirho.chars().next() else {
        return false;
    };
    if first_chirho.is_ascii() {
        return "!#$%&*+./<=>?@\\^|~-:".contains(first_chirho);
    }
    !first_chirho.is_alphabetic() && !matches!(first_chirho, '\u{2018}'..='\u{201f}')
}

/// `isLexVarSym`: an operator that is no constructor.
pub fn is_var_symbol_chirho(text_chirho: &str) -> bool {
    is_symbolic_text_chirho(text_chirho) && !text_chirho.starts_with(':')
}

/// Whether GHC's own notation spells the name, so that no source can bind or hide it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SyntaxOriginChirho {
    BuiltInSyntaxChirho,
    UserSyntaxChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NameSortChirho {
    ExternalChirho(ModuleChirho),
    WiredInChirho(ModuleChirho, WiredThingChirho),
    /// Bound inside a declaration.
    InternalChirho,
    /// Made by the compiler, never written.
    SystemChirho,
}

struct NameDataChirho {
    unique_chirho: u32,
    occ_chirho: OccNameChirho,
    sort_chirho: NameSortChirho,
    span_chirho: SpanChirho,
}

#[derive(Clone, Copy)]
pub struct NameChirho(&'static NameDataChirho);

static NEXT_UNIQUE_CHIRHO: AtomicU32 = AtomicU32::new(1);

/// `unboundKey`: the unique that all names for things not in scope share.
const UNBOUND_UNIQUE_CHIRHO: u32 = 0;

/// `newUnique`.
pub fn new_unique_chirho() -> u32 {
    NEXT_UNIQUE_CHIRHO.fetch_add(1, atomic::Ordering::Relaxed)
}

type NameCacheChirho = HashMap<(ModuleChirho, OccNameChirho), NameChirho>;

static NAME_CACHE_CHIRHO: LazyLock<Mutex<NameCacheChirho>> = LazyLock::new(Mutex::default);

fn leak_name_chirho(data_chirho: NameDataChirho) -> NameChirho {
    NameChirho(Box::leak(Box::new(data_chirho)))
}

fn cached_name_chirho(
    module_chirho: ModuleChirho,
    occ_chirho: OccNameChirho,
    binding_chirho: Option<SpanChirho>,
) -> NameChirho {
    let mut cache_chirho = NAME_CACHE_CHIRHO
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let known_chirho = cache_chirho.get(&(module_chirho, occ_chirho)).copied();
    let name_chirho = match (known_chirho, binding_chirho) {
        (Some(name_chirho), None) => return name_chirho,
        // A mention met before its binding takes the place of the binding.
        (Some(name_chirho), Some(span_chirho)) => leak_name_chirho(NameDataChirho {
            unique_chirho: name_chirho.0.unique_chirho,
            sort_chirho: name_chirho.0.sort_chirho,
            occ_chirho,
            span_chirho,
        }),
        (None, _) => leak_name_chirho(NameDataChirho {
            unique_chirho: new_unique_chirho(),
            sort_chirho: match wired_thing_chirho(module_chirho, occ_chirho) {
                Some(thing_chirho) => NameSortChirho::WiredInChirho(module_chirho, thing_chirho),
                None => NameSortChirho::ExternalChirho(module_chirho),
            },
            occ_chirho,
            span_chirho: binding_chirho.unwrap_or(SpanChirho::DUMMY_CHIRHO),
        }),
    };
    cache_chirho.insert((module_chirho, occ_chirho), name_chirho);
    name_chirho
}

/// `lookupOrig`: the one name of a thing a module defines.
pub fn external_name_chirho(module_chirho: ModuleChirho, occ_chirho: OccNameChirho) -> NameChirho {
    cached_name_chirho(module_chirho, occ_chirho, None)
}

/// `newGlobalBinder`: the same name, at the place that binds it.
pub fn global_binder_chirho(
    module_chirho: ModuleChirho,
    occ_chirho: OccNameChirho,
    span_chirho: SpanChirho,
) -> NameChirho {
    cached_name_chirho(module_chirho, occ_chirho, Some(span_chirho))
}

impl NameChirho {
    /// `mkInternalName` with a new unique.
    pub fn internal_chirho(occ_chirho: OccNameChirho, span_chirho: SpanChirho) -> Self {
        leak_name_chirho(NameDataChirho {
            unique_chirho: new_unique_chirho(),
            occ_chirho,
            sort_chirho: NameSortChirho::InternalChirho,
            span_chirho,
        })
    }

    /// `mkSystemNameAt` with a new unique.
    pub fn system_chirho(occ_chirho: OccNameChirho, span_chirho: SpanChirho) -> Self {
        leak_name_chirho(NameDataChirho {
            unique_chirho: new_unique_chirho(),
            occ_chirho,
            sort_chirho: NameSortChirho::SystemChirho,
            span_chirho,
        })
    }

    /// `mkUnboundName`: what a name that is not in scope is renamed to, so that the rest can
    /// still be looked at. All of them are equal.
    pub fn unbound_chirho(occ_chirho: OccNameChirho) -> Self {
        leak_name_chirho(NameDataChirho {
            unique_chirho: UNBOUND_UNIQUE_CHIRHO,
            occ_chirho,
            sort_chirho: NameSortChirho::InternalChirho,
            span_chirho: SpanChirho::DUMMY_CHIRHO,
        })
    }

    /// `isUnboundName`.
    pub fn is_unbound_chirho(self) -> bool {
        self.0.unique_chirho == UNBOUND_UNIQUE_CHIRHO
    }

    /// `externaliseName`: an internal name as one that the module defines.
    #[must_use]
    pub fn externalise_chirho(self, module_chirho: ModuleChirho) -> Self {
        let name_chirho = leak_name_chirho(NameDataChirho {
            unique_chirho: self.0.unique_chirho,
            occ_chirho: self.0.occ_chirho,
            sort_chirho: NameSortChirho::ExternalChirho(module_chirho),
            span_chirho: self.0.span_chirho,
        });
        NAME_CACHE_CHIRHO
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((module_chirho, self.0.occ_chirho), name_chirho);
        name_chirho
    }

    /// `tidyNameOcc`: the same name, spelled otherwise. A system name becomes an internal
    /// one, because somebody will read it.
    #[must_use]
    pub fn tidy_occ_chirho(self, occ_chirho: OccNameChirho) -> Self {
        let sort_chirho = match self.0.sort_chirho {
            NameSortChirho::SystemChirho => NameSortChirho::InternalChirho,
            sort_chirho => sort_chirho,
        };
        if occ_chirho == self.0.occ_chirho && sort_chirho == self.0.sort_chirho {
            return self;
        }
        leak_name_chirho(NameDataChirho {
            unique_chirho: self.0.unique_chirho,
            occ_chirho,
            sort_chirho,
            span_chirho: self.0.span_chirho,
        })
    }

    pub fn unique_chirho(self) -> u32 {
        self.0.unique_chirho
    }

    pub fn occ_chirho(self) -> OccNameChirho {
        self.0.occ_chirho
    }

    pub fn text_chirho(self) -> &'static str {
        self.0.occ_chirho.text_chirho.text_chirho()
    }

    pub fn sort_chirho(self) -> NameSortChirho {
        self.0.sort_chirho
    }

    pub fn span_chirho(self) -> SpanChirho {
        self.0.span_chirho
    }

    /// `nameModule_maybe`.
    pub fn module_chirho(self) -> Option<ModuleChirho> {
        match self.0.sort_chirho {
            NameSortChirho::ExternalChirho(module_chirho)
            | NameSortChirho::WiredInChirho(module_chirho, _) => Some(module_chirho),
            NameSortChirho::InternalChirho | NameSortChirho::SystemChirho => None,
        }
    }

    /// `isExternalName`: wired-in names are external too.
    pub fn is_external_chirho(self) -> bool {
        self.module_chirho().is_some()
    }

    pub fn is_system_chirho(self) -> bool {
        self.0.sort_chirho == NameSortChirho::SystemChirho
    }

    /// `isBuiltInSyntax`.
    pub fn is_builtin_syntax_chirho(self) -> bool {
        self.wired_thing_chirho().is_some_and(|thing_chirho| {
            thing_chirho.syntax_chirho() == SyntaxOriginChirho::BuiltInSyntaxChirho
        })
    }

    pub fn wired_thing_chirho(self) -> Option<WiredThingChirho> {
        match self.0.sort_chirho {
            NameSortChirho::WiredInChirho(_, thing_chirho) => Some(thing_chirho),
            _ => None,
        }
    }

    /// `nameIsLocalOrFrom`.
    pub fn is_local_or_from_chirho(self, module_chirho: ModuleChirho) -> bool {
        self.module_chirho()
            .is_none_or(|own_chirho| own_chirho == module_chirho)
    }

    /// `stableNameCmp`: an order that does not depend on which name was made first.
    pub fn stable_cmp_chirho(self, other_chirho: Self) -> Ordering {
        (self.module_chirho(), self.occ_chirho())
            .cmp(&(other_chirho.module_chirho(), other_chirho.occ_chirho()))
            .then_with(|| self.unique_chirho().cmp(&other_chirho.unique_chirho()))
    }
}

impl PartialEq for NameChirho {
    fn eq(&self, other_chirho: &Self) -> bool {
        self.0.unique_chirho == other_chirho.0.unique_chirho
    }
}

impl Eq for NameChirho {}

impl Hash for NameChirho {
    fn hash<H: Hasher>(&self, state_chirho: &mut H) {
        self.0.unique_chirho.hash(state_chirho);
    }
}

impl Ord for NameChirho {
    fn cmp(&self, other_chirho: &Self) -> Ordering {
        self.0.unique_chirho.cmp(&other_chirho.0.unique_chirho)
    }
}

impl PartialOrd for NameChirho {
    fn partial_cmp(&self, other_chirho: &Self) -> Option<Ordering> {
        Some(self.cmp(other_chirho))
    }
}

impl fmt::Display for ModuleNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f_chirho)
    }
}

impl fmt::Debug for ModuleNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f_chirho, "{}", self.0)
    }
}

impl fmt::Debug for UnitIdChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f_chirho, "{}", self.0)
    }
}

impl fmt::Display for ModuleChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f_chirho, "{}:{}", self.unit_chirho.0, self.name_chirho)
    }
}

impl fmt::Debug for ModuleChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f_chirho)
    }
}

impl fmt::Display for OccNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(&self.text_chirho)
    }
}

impl fmt::Debug for OccNameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        let space_chirho = match self.space_chirho {
            NameSpaceChirho::VarNameChirho => "v",
            NameSpaceChirho::FldNameChirho { .. } => "fld",
            NameSpaceChirho::DataNameChirho => "d",
            NameSpaceChirho::TvNameChirho => "tv",
            NameSpaceChirho::TcClsNameChirho => "tc",
        };
        write!(f_chirho, "{}{{{space_chirho}}}", self.text_chirho)
    }
}

impl fmt::Display for NameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        f_chirho.write_str(self.text_chirho())
    }
}

impl fmt::Debug for NameChirho {
    fn fmt(&self, f_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.module_chirho() {
            Some(module_chirho) => {
                write!(
                    f_chirho,
                    "{}.{:?}",
                    module_chirho.name_chirho,
                    self.occ_chirho()
                )
            }
            None => write!(f_chirho, "{:?}_{}", self.occ_chirho(), self.unique_chirho()),
        }
    }
}
