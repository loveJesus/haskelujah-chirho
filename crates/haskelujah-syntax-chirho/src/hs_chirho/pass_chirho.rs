// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! What each stage adds to the tree: GHC's "trees that grow"
//! (`compiler/Language/Haskell/Syntax/Extension.hs`). One set of types describes the
//! source as parsed and as renamed; where a stage knows more than the one before it, the
//! node carries one of the types below. The parser fills all of them with nothing. GHC's
//! third pass, the checked source, is a tree of its own here.
//!
//! The types that carry them write `<P as PassChirho>::…` in full: from `P::…` the standard
//! derives make a bound of their own, and for a stage whose additions contain expressions
//! that bound would need itself.
//!
//! Only the points that a stage fills are here. GHC has one for each constructor, most of
//! them for tools that print a source back exactly.

use std::convert::Infallible;
use std::fmt::Debug;

use super::basic_chirho::{LChirho, SrcStrictnessChirho, SrcUnpackednessChirho};
use super::rdr_name_chirho::RdrNameChirho;
use super::type_chirho::{HsConDeclRecFieldChirho, LHsTypeChirho};

pub trait PassChirho: Clone + Debug + 'static {
    /// A name where it is bound: `IdP`.
    type IdChirho: Clone + Debug + 'static;
    /// A name where it is used: `IdOccP`.
    type OccurrenceChirho: Clone + Debug + 'static;
    /// A constructor or pattern synonym in a pattern or a record: `ConLikeP`.
    type ConLikeChirho: Clone + Debug + 'static;
    /// An operation notation stands for, such as `>>=` in a `do`: `SyntaxExpr`.
    type SyntaxChirho: Clone + Debug + 'static;

    /// The function an overloaded literal goes through.
    type XOverLitChirho: Clone + Debug + 'static;
    /// The fixity an operator application was grouped by.
    type XOpAppChirho: Clone + Debug + 'static;
    /// What a field label was written as.
    type XFieldOccChirho: Clone + Debug + 'static;
    /// The records a record update may be of.
    type XRecUpdLabelsChirho: Clone + Debug + 'static;
    /// Names of wildcards in a signature: `XHsWC`.
    type XWildCardsChirho: Clone + Debug + 'static;
    /// Names a signature in a pattern binds: `XHsPS`.
    type XPatSigChirho: Clone + Debug + 'static;
    /// Names a type pattern binds: `XHsTP`.
    type XTyPatChirho: Clone + Debug + 'static;
    /// Kind variables a declaration's binders bind without saying so: `XHsQTvs`.
    type XQTvsChirho: Clone + Debug + 'static;
    /// Type variables a signature binds without saying so: `XHsOuterImplicit`.
    type XOuterImplicitChirho: Clone + Debug + 'static;
    /// The free variables of a binding.
    type XBindChirho: Clone + Debug + 'static;
    /// Bindings in dependency order: `XXValBindsLR`.
    type XValBindsChirho: Clone + Debug + 'static;
    /// The function a `SPECIALISE` pragma with an expression is for: `XSpecSigE`.
    type XSpecSigEChirho: Clone + Debug + 'static;
    /// The free variables of a type or class declaration.
    type XTyClChirho: Clone + Debug + 'static;
    /// The declarations a group of type declarations needs.
    type XTyClGroupChirho: Clone + Debug + 'static;
    /// The free variables of a rewrite rule.
    type XRuleChirho: Clone + Debug + 'static;
    /// The free variables of a `static` form.
    type XStaticChirho: Clone + Debug + 'static;
    /// The splices waiting inside a quotation.
    type XBracketChirho: Clone + Debug + 'static;
    /// What a splice was run to.
    type XSpliceChirho: Clone + Debug + 'static;
    /// Splices only this pass has: `XXUntypedSplice`.
    type XUntypedSpliceChirho: Clone + Debug + 'static;
    /// The operations a command is made of: `CmdSyntaxTable`.
    type XCmdTopChirho: Clone + Debug + 'static;
    /// The fixity of a control operator between its arguments.
    type XCmdArrFormChirho: Clone + Debug + 'static;
    /// The way back through a view pattern.
    type XViewPatChirho: Clone + Debug + 'static;
    /// Expressions only this pass has.
    type XExprChirho: Clone + Debug + 'static;
    /// Patterns only this pass has.
    type XPatChirho: Clone + Debug + 'static;
    /// Statements only this pass has.
    type XStmtChirho: Clone + Debug + 'static;
    /// Types only this pass has.
    type XTypeChirho: Clone + Debug + 'static;
}

/// The source as parsed: `GhcPs`.
#[derive(Clone, Debug)]
pub enum PsChirho {}

/// `HsTypeGhcPsExt`: what can stand where a type stands until the declaration around it is
/// understood.
#[derive(Clone, Debug)]
pub enum HsTypePsExtChirho {
    /// `!t`, `~t`, `{-# UNPACK #-} t`: a constructor field.
    HsBangTyChirho(HsBangChirho, LHsTypeChirho<PsChirho>),
    /// `{ x :: t }`: the fields of a record constructor.
    HsRecTyChirho(Vec<LChirho<HsConDeclRecFieldChirho<PsChirho>>>),
}

/// `HsSrcBang`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HsBangChirho {
    pub unpackedness_chirho: SrcUnpackednessChirho,
    pub strictness_chirho: SrcStrictnessChirho,
}

impl PassChirho for PsChirho {
    type IdChirho = RdrNameChirho;
    type OccurrenceChirho = RdrNameChirho;
    type ConLikeChirho = RdrNameChirho;
    type SyntaxChirho = ();
    type XOverLitChirho = ();
    type XOpAppChirho = ();
    type XFieldOccChirho = ();
    type XRecUpdLabelsChirho = ();
    type XWildCardsChirho = ();
    type XPatSigChirho = ();
    type XTyPatChirho = ();
    type XQTvsChirho = ();
    type XOuterImplicitChirho = ();
    type XBindChirho = ();
    type XValBindsChirho = Infallible;
    type XSpecSigEChirho = ();
    type XTyClChirho = ();
    type XTyClGroupChirho = ();
    type XRuleChirho = ();
    type XStaticChirho = ();
    type XBracketChirho = ();
    type XSpliceChirho = ();
    type XUntypedSpliceChirho = Infallible;
    type XCmdTopChirho = ();
    type XCmdArrFormChirho = ();
    type XViewPatChirho = ();
    type XExprChirho = Infallible;
    type XPatChirho = Infallible;
    type XStmtChirho = Infallible;
    type XTypeChirho = HsTypePsExtChirho;
}
