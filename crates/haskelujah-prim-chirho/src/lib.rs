// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC 9.14.1 primitive declarations. The input is the versioned GHC source,
//! expanded once at build time. A declaration here confers no execution
//! capability. See the Next primitive interfaces workflow.
#![forbid(unsafe_code)]

mod exports_chirho;
mod types_chirho;
pub use exports_chirho::{ExportChirho, exports_chirho, term_chirho};
pub use types_chirho::*;

/// The two module identities in the pinned ghc-internal package.
pub const PRIM_UNIT_CHIRHO: &str = "ghc-internal";
pub const PRIM_MODULE_CHIRHO: &str = "GHC.Internal.Prim";
pub const WRAPPERS_MODULE_CHIRHO: &str = "GHC.Internal.PrimopWrappers";

/// Real wrapper definitions, in GHC generator order. Includes the module header.
pub const WRAPPER_SOURCE_CHIRHO: &str =
    include_str!(concat!(env!("OUT_DIR"), "/PrimopWrappers.hs"));

/// The effects distinguished by GHC.Builtin.PrimOps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EffectChirho {
    NoEffectChirho,
    CanFailChirho,
    ThrowsExceptionChirho,
    ReadWriteEffectChirho,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DirectionChirho {
    LeftChirho,
    RightChirho,
    NonAssociativeChirho,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixityChirho {
    pub direction_chirho: DirectionChirho,
    pub precedence_chirho: u8,
}

/// Properties after merging the generator's defaults and the operation's
/// overrides. Expressions in the upstream generator language remain data.
#[derive(Debug, PartialEq, Eq)]
pub struct AttributesChirho {
    pub effect_chirho: EffectChirho,
    pub can_fail_warning_chirho: &'static str,
    pub out_of_line_chirho: bool,
    pub commutable_chirho: bool,
    pub code_size_chirho: &'static str,
    pub work_free_chirho: &'static str,
    pub cheap_chirho: &'static str,
    pub strictness_chirho: &'static str,
    pub deprecated_message_chirho: &'static str,
    pub div_like_chirho: bool,
    pub defined_bits_chirho: Option<u16>,
}

/// The tag is GHC's zero-based PrimOp tag. All vector specializations have
/// their own constructor application, name and instantiated signature.
#[derive(Debug)]
pub struct PrimOpChirho {
    pub tag_chirho: u16,
    pub constructor_chirho: &'static str,
    pub comparison_chirho: bool,
    pub signature_chirho: SignatureChirho,
    pub attributes_chirho: &'static AttributesChirho,
    pub vector_chirho: Option<VectorChirho>,
    pub has_wrapper_chirho: bool,
}

include!(concat!(env!("OUT_DIR"), "/declarations_chirho.rs"));

/// Exact, case-sensitive original occurrences, without operator parentheses.
pub fn operation_chirho(name_chirho: &str) -> Option<&'static PrimOpChirho> {
    let index_chirho = OP_INDEX_CHIRHO
        .binary_search_by_key(&name_chirho, |&i_chirho| {
            OPERATIONS_CHIRHO[i_chirho].signature_chirho.name_chirho
        })
        .ok()?;
    Some(&OPERATIONS_CHIRHO[OP_INDEX_CHIRHO[index_chirho]])
}

/// Compact references for the compiler's type arena. Neither key is a
/// persistent format. Persist original names and re-resolve on input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrimitiveTypeKeyChirho(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RepresentationKeyChirho(u16);

impl PrimitiveTypeKeyChirho {
    pub fn lookup_chirho(name_chirho: &str) -> Option<Self> {
        let index_chirho = PRIMITIVE_TYPES_CHIRHO
            .binary_search_by_key(&name_chirho, |ty_chirho| ty_chirho.name_chirho)
            .ok()?;
        u16::try_from(index_chirho).ok().map(Self)
    }
    pub fn declaration_chirho(self) -> &'static PrimitiveTypeChirho {
        &PRIMITIVE_TYPES_CHIRHO[usize::from(self.0)]
    }
    pub fn representation_chirho(self) -> RepresentationKeyChirho {
        RepresentationKeyChirho(REPRESENTATIVES_CHIRHO[usize::from(self.0)])
    }
}

impl RepresentationKeyChirho {
    pub fn value_chirho(self) -> RepresentationChirho {
        PRIMITIVE_TYPES_CHIRHO[usize::from(self.0)].representation_chirho
    }
}

pub fn primitive_type_chirho(name_chirho: &str) -> Option<&'static PrimitiveTypeChirho> {
    PrimitiveTypeKeyChirho::lookup_chirho(name_chirho)
        .map(PrimitiveTypeKeyChirho::declaration_chirho)
}

pub fn value_chirho(name_chirho: &str) -> Option<&'static SignatureChirho> {
    term_chirho(name_chirho)?.signature_chirho()
}

#[cfg(test)]
mod tests_chirho;
