// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The small types every part of the tree uses: places, and GHC's flags and pragmas from
//! `compiler/GHC/Types/Basic.hs`, `GHC/Types/InlinePragma.hs`, `GHC/Types/SrcLoc.hs`,
//! `GHC/Types/ForeignCall.hs` and `GHC/Unit/Module/Warnings.hs`.

use haskelujah_span_chirho::SpanChirho;

use super::literal_chirho::HsTextChirho;
use super::symbol_chirho::SymbolChirho;

/// A node and its place: GHC's `L`. A node nothing in the source stands for has the span
/// [`SpanChirho::DUMMY_CHIRHO`].
#[derive(Clone, Copy, Debug)]
pub struct LChirho<T> {
    pub span_chirho: SpanChirho,
    pub node_chirho: T,
}

/// A node that holds nodes of its own kind.
pub type BoxLChirho<T> = Box<LChirho<T>>;

impl<T> LChirho<T> {
    pub fn new_chirho(span_chirho: SpanChirho, node_chirho: T) -> Self {
        Self {
            span_chirho,
            node_chirho,
        }
    }

    pub fn boxed_chirho(span_chirho: SpanChirho, node_chirho: T) -> BoxLChirho<T> {
        Box::new(Self::new_chirho(span_chirho, node_chirho))
    }

    /// `noLoc`.
    pub fn no_place_chirho(node_chirho: T) -> Self {
        Self::new_chirho(SpanChirho::DUMMY_CHIRHO, node_chirho)
    }

    pub fn map_chirho<U>(self, change_chirho: impl FnOnce(T) -> U) -> LChirho<U> {
        LChirho {
            span_chirho: self.span_chirho,
            node_chirho: change_chirho(self.node_chirho),
        }
    }

    pub fn as_ref_chirho(&self) -> LChirho<&T> {
        LChirho {
            span_chirho: self.span_chirho,
            node_chirho: &self.node_chirho,
        }
    }
}

/// `combineSrcSpans`: the span over both, where a node without a place counts for nothing.
pub fn cover_chirho(left_chirho: SpanChirho, right_chirho: SpanChirho) -> SpanChirho {
    if left_chirho == SpanChirho::DUMMY_CHIRHO {
        return right_chirho;
    }
    if right_chirho == SpanChirho::DUMMY_CHIRHO {
        return left_chirho;
    }
    left_chirho
        .merge_chirho(right_chirho)
        .unwrap_or(left_chirho)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum BoxityChirho {
    BoxedChirho,
    UnboxedChirho,
}

/// Whether a constructor in a type was written with a tick.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PromotionFlagChirho {
    NotPromotedChirho,
    IsPromotedChirho,
}

/// How a declaration's left-hand side was written.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LexicalFixityChirho {
    PrefixChirho,
    InfixChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FixityDirectionChirho {
    InfixLChirho,
    InfixRChirho,
    InfixNChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FixityChirho {
    /// -1 for the function arrow, 0 to 9 in sources, more inside the compiler.
    pub precedence_chirho: i32,
    pub direction_chirho: FixityDirectionChirho,
}

impl FixityChirho {
    pub const MAX_PRECEDENCE_CHIRHO: i32 = 9;

    pub const fn new_chirho(
        precedence_chirho: i32,
        direction_chirho: FixityDirectionChirho,
    ) -> Self {
        Self {
            precedence_chirho,
            direction_chirho,
        }
    }

    /// `defaultFixity`.
    pub const DEFAULT_CHIRHO: Self = Self::new_chirho(9, FixityDirectionChirho::InfixLChirho);
    /// `negateFixity`.
    pub const NEGATE_CHIRHO: Self = Self::new_chirho(6, FixityDirectionChirho::InfixLChirho);
    /// `funTyFixity`.
    pub const FUN_TY_CHIRHO: Self = Self::new_chirho(-1, FixityDirectionChirho::InfixRChirho);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SrcStrictnessChirho {
    SrcLazyChirho,
    SrcStrictChirho,
    NoSrcStrictChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SrcUnpackednessChirho {
    SrcUnpackChirho,
    SrcNoUnpackChirho,
    NoSrcUnpackChirho,
}

/// Whether a type application can give the variable: `forall a.` or `forall {a}.`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum SpecificityChirho {
    InferredChirho,
    SpecifiedChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OverlapModeChirho {
    NoOverlapChirho,
    OverlappableChirho,
    OverlappingChirho,
    OverlapsChirho,
    IncoherentChirho,
    NonCanonicalChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum RoleChirho {
    NominalChirho,
    RepresentationalChirho,
    PhantomChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TopLevelFlagChirho {
    TopLevelChirho,
    NotTopLevelChirho,
}

/// Whether a source, or an import, is an `hs-boot` file.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum IsBootChirho {
    NotBootChirho,
    IsBootChirho,
}

/// In which phases of the optimiser a pragma holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ActivationChirho {
    AlwaysActiveChirho,
    ActiveBeforeChirho(u32),
    ActiveAfterChirho(u32),
    FinalActiveChirho,
    NeverActiveChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RuleMatchInfoChirho {
    ConLikeChirho,
    FunLikeChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum InlineSpecChirho {
    InlineChirho,
    InlinableChirho,
    NoInlineChirho,
    OpaqueChirho,
    NoUserInlinePragChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InlinePragmaChirho {
    pub spec_chirho: InlineSpecChirho,
    pub activation_chirho: ActivationChirho,
    pub rule_chirho: RuleMatchInfoChirho,
}

impl InlinePragmaChirho {
    /// `defaultInlinePragma`.
    pub const DEFAULT_CHIRHO: Self = Self {
        spec_chirho: InlineSpecChirho::NoUserInlinePragChirho,
        activation_chirho: ActivationChirho::AlwaysActiveChirho,
        rule_chirho: RuleMatchInfoChirho::FunLikeChirho,
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CCallConvChirho {
    CCallChirho,
    CApiChirho,
    StdCallChirho,
    PrimCallChirho,
    JavaScriptCallChirho,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SafetyChirho {
    PlaySafeChirho,
    PlayInterruptibleChirho,
    PlayRiskyChirho,
}

/// What a foreign import names.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CImportSpecChirho {
    /// `&name`: the address of the thing.
    CLabelChirho(SymbolChirho),
    CFunctionChirho {
        name_chirho: SymbolChirho,
        /// Off when the import gives a value and not a function (`capi "value x"`).
        is_function_chirho: bool,
    },
    DynamicChirho,
    CWrapperChirho,
}

/// `{-# CTYPE "header" "name" #-}`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CTypeChirho {
    pub header_chirho: Option<HsTextChirho>,
    pub name_chirho: HsTextChirho,
}

/// The text of a `WARNING` or `DEPRECATED` pragma.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum WarningTxtChirho {
    WarningTxtChirho {
        category_chirho: Option<SymbolChirho>,
        lines_chirho: Vec<HsTextChirho>,
    },
    DeprecatedTxtChirho(Vec<HsTextChirho>),
}

/// `BooleanFormula`: what a `MINIMAL` pragma asks for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BooleanFormulaChirho<T> {
    VarChirho(T),
    AndChirho(Vec<BooleanFormulaChirho<T>>),
    OrChirho(Vec<BooleanFormulaChirho<T>>),
}

/// One argument of a type or function application.
#[derive(Clone, Debug)]
pub enum HsArgChirho<Tm, Ty> {
    HsValArgChirho(Tm),
    /// `@ty`.
    HsTypeArgChirho(Ty),
    /// A pair of parentheses around everything before it.
    HsArgParChirho,
}

/// The arguments of a constructor, in a pattern, a declaration or a pattern synonym.
#[derive(Clone, Debug)]
pub enum HsConDetailsChirho<Arg, Rec> {
    PrefixConChirho(Vec<Arg>),
    RecConChirho(Rec),
    InfixConChirho(Arg, Arg),
}
