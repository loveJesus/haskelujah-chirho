// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names Haskell's own notation stands for: tuples, sums, lists and arrows, spelled as
//! `compiler/GHC/Builtin/Types.hs` spells them (`mkTupleStr'`, `mkSumDataConOcc`).
//!
//! The parser writes these names for `()`, `(,)`, `[]` and their relatives. Which of them a
//! name is can be read off its module and its text, so an interface that mentions one gets
//! the same name.

use std::fmt::Write as _;

use super::basic_chirho::BoxityChirho;
use super::name_chirho::{
    ModuleChirho, NameChirho, NameSpaceChirho, OccNameChirho, SyntaxOriginChirho,
    external_name_chirho,
};

pub const INTERNAL_UNIT_CHIRHO: &str = "ghc-internal";
const TYPES_CHIRHO: &str = "GHC.Internal.Types";
const TUPLE_CHIRHO: &str = "GHC.Internal.Tuple";

/// `mAX_TUPLE_SIZE`, the largest tuple GHC has, boxed or unboxed.
pub const MAX_TUPLE_SIZE_CHIRHO: usize = 64;
/// `mAX_SUM_SIZE`.
pub const MAX_SUM_SIZE_CHIRHO: usize = 63;

/// Which piece of notation a name is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WiredThingChirho {
    TupleTyConChirho(BoxityChirho, usize),
    TupleDataConChirho(BoxityChirho, usize),
    SumTyConChirho(usize),
    /// The constructor of one alternative, counted from zero, and how many there are.
    SumDataConChirho(usize, usize),
    ListTyConChirho,
    NilDataConChirho,
    ConsDataConChirho,
    FunTyConChirho,
}

impl WiredThingChirho {
    pub fn syntax_chirho(self) -> SyntaxOriginChirho {
        match self {
            Self::TupleDataConChirho(_, arity_chirho) if arity_chirho != 1 => {
                SyntaxOriginChirho::BuiltInSyntaxChirho
            }
            Self::TupleTyConChirho(..)
            | Self::TupleDataConChirho(..)
            | Self::SumTyConChirho(_)
            | Self::ListTyConChirho => SyntaxOriginChirho::UserSyntaxChirho,
            Self::SumDataConChirho(..)
            | Self::NilDataConChirho
            | Self::ConsDataConChirho
            | Self::FunTyConChirho => SyntaxOriginChirho::BuiltInSyntaxChirho,
        }
    }

    fn module_chirho(self) -> ModuleChirho {
        let name_chirho = match self {
            Self::TupleTyConChirho(BoxityChirho::BoxedChirho, _)
            | Self::TupleDataConChirho(BoxityChirho::BoxedChirho, _) => TUPLE_CHIRHO,
            _ => TYPES_CHIRHO,
        };
        ModuleChirho::new_chirho(INTERNAL_UNIT_CHIRHO, name_chirho)
    }

    fn space_chirho(self) -> NameSpaceChirho {
        match self {
            Self::TupleTyConChirho(..)
            | Self::SumTyConChirho(_)
            | Self::ListTyConChirho
            | Self::FunTyConChirho => NameSpaceChirho::TcClsNameChirho,
            Self::TupleDataConChirho(..)
            | Self::SumDataConChirho(..)
            | Self::NilDataConChirho
            | Self::ConsDataConChirho => NameSpaceChirho::DataNameChirho,
        }
    }

    fn text_chirho(self) -> String {
        match self {
            Self::TupleTyConChirho(boxity_chirho, arity_chirho) => {
                let mark_chirho = match boxity_chirho {
                    BoxityChirho::BoxedChirho => "",
                    BoxityChirho::UnboxedChirho => "#",
                };
                match arity_chirho {
                    0 => format!("Unit{mark_chirho}"),
                    1 => format!("Solo{mark_chirho}"),
                    _ => format!("Tuple{arity_chirho}{mark_chirho}"),
                }
            }
            Self::TupleDataConChirho(BoxityChirho::BoxedChirho, 1) => "MkSolo".into(),
            Self::TupleDataConChirho(BoxityChirho::UnboxedChirho, 1) => "MkSolo#".into(),
            Self::TupleDataConChirho(boxity_chirho, arity_chirho) => {
                let commas_chirho = ",".repeat(arity_chirho.saturating_sub(1));
                match boxity_chirho {
                    BoxityChirho::BoxedChirho => format!("({commas_chirho})"),
                    BoxityChirho::UnboxedChirho => format!("(#{commas_chirho}#)"),
                }
            }
            Self::SumTyConChirho(arity_chirho) => format!("Sum{arity_chirho}#"),
            Self::SumDataConChirho(alternative_chirho, arity_chirho) => {
                let bars_chirho = |count_chirho: usize| vec!["|"; count_chirho].join(" ");
                let mut text_chirho = format!("(# {}_", bars_chirho(alternative_chirho));
                let after_chirho = bars_chirho(arity_chirho - alternative_chirho - 1);
                // Writing to a string cannot fail.
                let _ = write!(text_chirho, "{after_chirho} #)");
                text_chirho
            }
            Self::ListTyConChirho => "List".into(),
            Self::NilDataConChirho => "[]".into(),
            Self::ConsDataConChirho => ":".into(),
            Self::FunTyConChirho => "->".into(),
        }
    }

    pub fn name_chirho(self) -> NameChirho {
        let occ_chirho = OccNameChirho::new_chirho(self.space_chirho(), &*self.text_chirho());
        external_name_chirho(self.module_chirho(), occ_chirho)
    }
}

/// The notation a name of `ghc-internal` is, if it is one.
pub(super) fn wired_thing_chirho(
    module_chirho: ModuleChirho,
    occ_chirho: OccNameChirho,
) -> Option<WiredThingChirho> {
    if &*module_chirho.unit_chirho.0 != INTERNAL_UNIT_CHIRHO {
        return None;
    }
    let boxity_chirho = match module_chirho.name_chirho.0.text_chirho() {
        TUPLE_CHIRHO => BoxityChirho::BoxedChirho,
        TYPES_CHIRHO => BoxityChirho::UnboxedChirho,
        _ => return None,
    };
    let text_chirho = occ_chirho.text_chirho.text_chirho();
    let thing_chirho = match occ_chirho.space_chirho {
        NameSpaceChirho::TcClsNameChirho => type_thing_chirho(text_chirho, boxity_chirho)?,
        NameSpaceChirho::DataNameChirho => data_thing_chirho(text_chirho, boxity_chirho)?,
        _ => return None,
    };
    // Reading the text was only a guess at what it says; writing it settles the matter.
    (thing_chirho.text_chirho() == text_chirho && thing_chirho.module_chirho() == module_chirho)
        .then_some(thing_chirho)
}

fn type_thing_chirho(text_chirho: &str, boxity_chirho: BoxityChirho) -> Option<WiredThingChirho> {
    let plain_chirho = text_chirho.trim_end_matches('#');
    Some(match text_chirho {
        "List" => WiredThingChirho::ListTyConChirho,
        "->" => WiredThingChirho::FunTyConChirho,
        "Unit" | "Unit#" => WiredThingChirho::TupleTyConChirho(boxity_chirho, 0),
        "Solo" | "Solo#" => WiredThingChirho::TupleTyConChirho(boxity_chirho, 1),
        _ => {
            if let Some(arity_chirho) = plain_chirho.strip_prefix("Tuple") {
                WiredThingChirho::TupleTyConChirho(boxity_chirho, arity_chirho.parse().ok()?)
            } else {
                let arity_chirho = plain_chirho.strip_prefix("Sum")?;
                WiredThingChirho::SumTyConChirho(arity_chirho.parse().ok()?)
            }
        }
    })
}

fn data_thing_chirho(text_chirho: &str, boxity_chirho: BoxityChirho) -> Option<WiredThingChirho> {
    let commas_chirho = text_chirho.matches(',').count();
    Some(match text_chirho {
        "[]" => WiredThingChirho::NilDataConChirho,
        ":" => WiredThingChirho::ConsDataConChirho,
        "()" | "(##)" => WiredThingChirho::TupleDataConChirho(boxity_chirho, 0),
        "MkSolo" | "MkSolo#" => WiredThingChirho::TupleDataConChirho(boxity_chirho, 1),
        _ if commas_chirho > 0 => {
            WiredThingChirho::TupleDataConChirho(boxity_chirho, commas_chirho + 1)
        }
        _ => {
            let (before_chirho, after_chirho) = text_chirho.split_once('_')?;
            let before_chirho = before_chirho.matches('|').count();
            let after_chirho = after_chirho.matches('|').count();
            WiredThingChirho::SumDataConChirho(before_chirho, before_chirho + after_chirho + 1)
        }
    })
}
