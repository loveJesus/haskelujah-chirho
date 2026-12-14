// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! GHC.Builtin.Utils.ghcPrimExports. Only the compiler's exposed TyCons,
//! wired values and PrimOps belong to this interface. No wrapper source or
//! execution handlers enter through this path.
//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho

use crate::{
    OPERATIONS_CHIRHO, PRIMITIVE_TYPES_CHIRHO, PrimOpChirho, PrimitiveTypeChirho, SignatureChirho,
    WIRED_VALUES_CHIRHO, operation_chirho,
};

/// A borrowed declaration in the synthetic primitive module.
#[derive(Clone, Copy, Debug)]
pub enum ExportChirho {
    WiredChirho(&'static SignatureChirho),
    OperationChirho(&'static PrimOpChirho),
    TypeChirho(&'static PrimitiveTypeChirho),
}

impl ExportChirho {
    pub fn name_chirho(self) -> &'static str {
        match self {
            Self::WiredChirho(signature_chirho) => signature_chirho.name_chirho,
            Self::OperationChirho(operation_chirho) => {
                operation_chirho.signature_chirho.name_chirho
            }
            Self::TypeChirho(constructor_chirho) => constructor_chirho.name_chirho,
        }
    }

    pub fn signature_chirho(self) -> Option<&'static SignatureChirho> {
        match self {
            Self::WiredChirho(signature_chirho) => Some(signature_chirho),
            Self::OperationChirho(operation_chirho) => Some(&operation_chirho.signature_chirho),
            Self::TypeChirho(_) => None,
        }
    }
}

/// Exports in groups, with operations in GHC tag order. Iteration allocates nothing.
pub fn exports_chirho() -> impl Iterator<Item = ExportChirho> {
    WIRED_VALUES_CHIRHO
        .iter()
        .map(ExportChirho::WiredChirho)
        .chain(OPERATIONS_CHIRHO.iter().map(ExportChirho::OperationChirho))
        .chain(PRIMITIVE_TYPES_CHIRHO.iter().map(ExportChirho::TypeChirho))
}

/// Term lookup retains the distinction between a wired identifier and an
/// operation with a GHC tag. Neither implies backend availability.
pub fn term_chirho(name_chirho: &str) -> Option<ExportChirho> {
    if let Some(operation_chirho) = operation_chirho(name_chirho) {
        return Some(ExportChirho::OperationChirho(operation_chirho));
    }
    let index_chirho = WIRED_VALUES_CHIRHO
        .binary_search_by_key(&name_chirho, |sig_chirho| sig_chirho.name_chirho)
        .ok()?;
    Some(ExportChirho::WiredChirho(
        &WIRED_VALUES_CHIRHO[index_chirho],
    ))
}
