// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! workflow: next-pipeline-chirho/sources-chirho/primitive-interfaces-chirho
//! The GHC.Internal.Prim interface at the type-checking boundary. These
//! signatures authorize type checking only. There are no Core workers here.

use crate::{
    SchemeChirho, TcErrorChirho, TcErrorKindChirho, TyChirho, TyConChirho, TyNodeChirho,
    TypeArenaChirho,
};
use haskelujah_hir_chirho::{NamespaceChirho, OriginalNameChirho, UnitIdentityChirho};
use haskelujah_prim_chirho::{
    BinderChirho, ExportChirho, KindChirho, PRIM_MODULE_CHIRHO, PrimitiveTypeKeyChirho,
    RepresentationChirho, RepresentationKeyChirho, SignatureChirho, TypeChirho, VisibilityChirho,
};

mod application_chirho;
mod kinds_chirho;
mod signatures_chirho;
mod written_chirho;
pub use written_chirho::HeaderCheckerChirho;
#[cfg(test)]
mod tests_chirho;

/// The named heads come only from the pinned GHC.Internal.Prim generator.
/// The other heads are compiler identities from GHC.Internal.Types and
/// the wired unboxed tuples. No occurrence in a user module acquires them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveHeadChirho {
    NamedChirho(PrimitiveTypeKeyChirho),
    RuntimeRepChirho,
    LevityChirho,
    MultiplicityChirho,
    LiftedChirho,
    UnliftedChirho,
    BoxedRepChirho,
    /// Only machine scalars and SIMD vectors. Boxed and tuple reps use
    /// explicit heads so a levity variable remains visible to substitution.
    MachineRepChirho(RepresentationKeyChirho),
    /// Normal form of TupleRep applied to a promoted list of this length.
    TupleRepChirho(u8),
    /// First the hidden representations, then the component types.
    UnboxedTupleChirho(u8),
    /// The actual constraint on coerce. This head cannot supply evidence.
    CoercibleChirho,
}

/// Parameter types and scheme binders refer to the caller's arena. The
/// generator supplies visibility and roles in the same binder order.
#[derive(Debug)]
pub enum CheckedPrimitiveChirho {
    TypeChirho {
        constructor_chirho: PrimitiveTypeKeyChirho,
        parameters_chirho: Vec<TyChirho>,
        result_kind_chirho: TyChirho,
    },
    ValueChirho {
        signature_chirho: &'static SignatureChirho,
        scheme_chirho: SchemeChirho,
    },
}

fn unsupported_chirho(detail_chirho: &'static str) -> TcErrorChirho {
    TcErrorChirho::new_chirho(TcErrorKindChirho::UnsupportedChirho, detail_chirho)
}
fn invalid_kind_chirho() -> TcErrorChirho {
    TcErrorChirho::new_chirho(
        TcErrorKindChirho::KindMismatchChirho,
        "invalid primitive type application",
    )
}

fn key_chirho(name_chirho: &str) -> Result<PrimitiveTypeKeyChirho, TcErrorChirho> {
    PrimitiveTypeKeyChirho::lookup_chirho(name_chirho)
        .ok_or_else(|| unsupported_chirho("unresolved primitive type"))
}

/// A checked original identity is required even to recognize a primitive.
/// In particular, a home module of the same name is not the defining unit.
pub fn resolve_chirho(original_chirho: &OriginalNameChirho) -> Option<ExportChirho> {
    if original_chirho.unit_chirho != UnitIdentityChirho::CompilerChirho
        || original_chirho.module_chirho != PRIM_MODULE_CHIRHO
    {
        return None;
    }
    let name_chirho = &original_chirho.occurrence_chirho;
    match original_chirho.namespace_chirho {
        NamespaceChirho::TypeChirho => {
            haskelujah_prim_chirho::primitive_type_chirho(name_chirho).map(ExportChirho::TypeChirho)
        }
        NamespaceChirho::ValueChirho => haskelujah_prim_chirho::term_chirho(name_chirho),
    }
}

/// Check one generated declaration. A wrong owner, an incomplete signature or
/// an unknown representation is an unsupported interface, never a source error.
pub fn check_chirho(
    arena_chirho: &mut TypeArenaChirho,
    original_chirho: &OriginalNameChirho,
) -> Result<CheckedPrimitiveChirho, TcErrorChirho> {
    let export_chirho = resolve_chirho(original_chirho)
        .ok_or_else(|| unsupported_chirho("not an original GHC.Internal.Prim export"))?;
    arena_chirho.reserve_auxiliary_chirho()?;
    let checked_chirho = match export_chirho {
        ExportChirho::TypeChirho(ty_chirho) => {
            arena_chirho.primitive_header_chirho(key_chirho(ty_chirho.name_chirho)?)
        }
        ExportChirho::WiredChirho(signature_chirho) => {
            arena_chirho.primitive_signature_chirho(signature_chirho)
        }
        ExportChirho::OperationChirho(op_chirho) => {
            arena_chirho.primitive_signature_chirho(&op_chirho.signature_chirho)
        }
    };
    checked_chirho.map_err(|err_chirho| {
        if err_chirho.kind_chirho == TcErrorKindChirho::KindMismatchChirho {
            unsupported_chirho("primitive interface has an inconsistent kind")
        } else {
            err_chirho
        }
    })
}
