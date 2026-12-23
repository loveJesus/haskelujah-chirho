// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Patterns as written: `compiler/Language/Haskell/Syntax/Pat.hs`.

use super::basic_chirho::{BoxLChirho, BoxityChirho, HsConDetailsChirho, LChirho};
use super::expression_chirho::{HsOverLitChirho, HsUntypedSpliceChirho, LHsExprChirho};
use super::literal_chirho::HsLitChirho;
use super::pass_chirho::PassChirho;
use super::type_chirho::{FieldOccChirho, HsPatSigTypeChirho, HsTyPatChirho, LIdChirho};

pub type LPatChirho<P> = BoxLChirho<PatChirho<P>>;
pub type HsConPatDetailsChirho<P> =
    HsConDetailsChirho<LPatChirho<P>, HsRecFieldsChirho<P, LPatChirho<P>>>;

#[derive(Clone, Debug)]
pub enum PatChirho<P: PassChirho> {
    WildPatChirho,
    VarPatChirho(LIdChirho<P>),
    LazyPatChirho(LPatChirho<P>),
    AsPatChirho(LIdChirho<P>, LPatChirho<P>),
    ParPatChirho(LPatChirho<P>),
    BangPatChirho(LPatChirho<P>),
    ListPatChirho(Vec<LPatChirho<P>>),
    TuplePatChirho(Vec<LPatChirho<P>>, BoxityChirho),
    OrPatChirho(Vec<LPatChirho<P>>),
    SumPatChirho {
        pattern_chirho: LPatChirho<P>,
        /// Which alternative, counted from one.
        tag_chirho: usize,
        arity_chirho: usize,
    },
    ConPatChirho {
        con_chirho: LChirho<<P as PassChirho>::ConLikeChirho>,
        args_chirho: HsConPatDetailsChirho<P>,
    },
    ViewPatChirho(
        <P as PassChirho>::XViewPatChirho,
        LHsExprChirho<P>,
        LPatChirho<P>,
    ),
    SplicePatChirho(<P as PassChirho>::XSpliceChirho, HsUntypedSpliceChirho<P>),
    LitPatChirho(HsLitChirho),
    /// An overloaded literal, `-` before it kept apart.
    NPatChirho {
        literal_chirho: LChirho<HsOverLitChirho<P>>,
        negate_chirho: Option<<P as PassChirho>::SyntaxChirho>,
        equal_chirho: <P as PassChirho>::SyntaxChirho,
    },
    NPlusKPatChirho {
        var_chirho: LIdChirho<P>,
        literal_chirho: LChirho<HsOverLitChirho<P>>,
        greater_equal_chirho: <P as PassChirho>::SyntaxChirho,
        minus_chirho: <P as PassChirho>::SyntaxChirho,
    },
    SigPatChirho(LPatChirho<P>, HsPatSigTypeChirho<P>),
    /// `type t`.
    EmbTyPatChirho(HsTyPatChirho<P>),
    /// `@t`.
    InvisPatChirho(HsTyPatChirho<P>),
    XPatChirho(<P as PassChirho>::XPatChirho),
}

/// The fields of a record pattern, construction or update.
#[derive(Clone, Debug)]
pub struct HsRecFieldsChirho<P: PassChirho, Arg> {
    pub fields_chirho: Vec<LChirho<HsFieldBindChirho<LChirho<FieldOccChirho<P>>, Arg>>>,
    /// Where `..` stands, and how many fields stand before it.
    pub dotdot_chirho: Option<LChirho<usize>>,
}

/// `field = value`, or the field alone.
#[derive(Clone, Debug)]
pub struct HsFieldBindChirho<Lhs, Rhs> {
    pub lhs_chirho: Lhs,
    pub rhs_chirho: Rhs,
    pub pun_chirho: bool,
}
