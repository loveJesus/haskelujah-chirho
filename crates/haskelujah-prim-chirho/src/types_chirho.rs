// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Shared type trees from the primitive interfaces workflow. Every node is
//! immutable. There is no type parser or allocation on the lookup path.

use crate::FixityChirho;

/// A saturated primitive type's representation. In particular a zero-bit
/// state token and an unlifted pointer are not interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RepresentationChirho {
    LiftedChirho,
    UnliftedBoxChirho,
    ZeroBitsChirho,
    AddressChirho,
    IntChirho,
    Int8Chirho,
    Int16Chirho,
    Int32Chirho,
    Int64Chirho,
    WordChirho,
    Word8Chirho,
    Word16Chirho,
    Word32Chirho,
    Word64Chirho,
    FloatChirho,
    DoubleChirho,
    VectorChirho(VectorChirho),
}

impl RepresentationChirho {
    /// Only these representations are atomic machine payloads. Pointers to
    /// Haskell closures carry a levity and a state token has no payload.
    pub fn is_machine_chirho(self) -> bool {
        use RepresentationChirho::*;
        match self {
            LiftedChirho | UnliftedBoxChirho | ZeroBitsChirho => false,
            AddressChirho | IntChirho | Int8Chirho | Int16Chirho | Int32Chirho | Int64Chirho
            | WordChirho | Word8Chirho | Word16Chirho | Word32Chirho | Word64Chirho
            | FloatChirho | DoubleChirho | VectorChirho(_) => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VectorChirho {
    /// Element name from VecElem (for example Int8, with scalar type Int8#).
    pub element_chirho: &'static str,
    pub scalar_chirho: &'static str,
    pub lanes_chirho: u8,
    pub width_chirho: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoleChirho {
    NominalChirho,
    RepresentationalChirho,
    PhantomChirho,
}

/// Kinds of parameters in GHC's primitive declarations. References in a
/// dependent kind name an earlier binder in the same declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum KindChirho {
    TypeChirho,
    RuntimeRepChirho,
    LevityChirho,
    MultiplicityChirho,
    /// TYPE r
    TypeAtChirho(&'static str),
    /// TYPE (BoxedRep l)
    BoxedAtChirho(&'static str),
    VariableChirho(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum VisibilityChirho {
    InferredChirho,
    SpecifiedChirho,
    RequiredChirho,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinderChirho {
    pub name_chirho: &'static str,
    pub kind_chirho: KindChirho,
    pub visibility_chirho: VisibilityChirho,
}

/// Parameter roles include invisible arguments, in binder order.
#[derive(Debug)]
pub struct PrimitiveTypeChirho {
    pub name_chirho: &'static str,
    pub parameters_chirho: &'static [(BinderChirho, RoleChirho)],
    pub representation_chirho: RepresentationChirho,
}

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypeChirho {
    VariableChirho(&'static str),
    /// The occurrence is kept even for non-primitive dependencies (e.g.
    /// Coercible). The consumer must still resolve it at its defining unit.
    ApplicationChirho(&'static str, &'static [&'static TypeChirho]),
    UnboxedTupleChirho(&'static [&'static TypeChirho]),
    FunctionChirho {
        /// None denotes the unrestricted arrow. A named multiplicity refers
        /// to a quantified binder in the signature of a section operator.
        multiplicity_chirho: Option<&'static str>,
        domain_chirho: &'static TypeChirho,
        range_chirho: &'static TypeChirho,
    },
    QualifiedChirho(&'static TypeChirho, &'static TypeChirho),
}

/// The type tree, including any context, is distinct from its binders. An
/// inferred binder does not consume an explicit type argument.
#[derive(Debug)]
pub struct SignatureChirho {
    pub name_chirho: &'static str,
    pub binders_chirho: &'static [BinderChirho],
    pub ty_chirho: &'static TypeChirho,
    pub fixity_chirho: Option<FixityChirho>,
}

impl SignatureChirho {
    /// Value arguments only. A constraint is not a source value argument.
    pub fn arity_chirho(&self) -> usize {
        let mut arity_chirho = 0;
        let mut ty_chirho = self.ty_chirho;
        loop {
            match ty_chirho {
                TypeChirho::FunctionChirho { range_chirho, .. } => {
                    arity_chirho += 1;
                    ty_chirho = range_chirho;
                }
                TypeChirho::QualifiedChirho(_, rest_chirho) => ty_chirho = rest_chirho,
                _ => return arity_chirho,
            }
        }
    }
}
