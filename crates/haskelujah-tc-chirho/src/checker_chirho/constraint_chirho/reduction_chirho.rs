// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! A type that another one was rewritten to: `compiler/GHC/Core/Reduction.hs` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

use super::coercion_chirho::CoercionChirho;
use crate::checker_chirho::types_chirho::TypeChirho;

/// `Reduction`: the type, and why it equals the one before.
#[derive(Clone, Debug)]
pub struct ReductionChirho {
    pub rd_co_chirho: CoercionChirho,
    pub rd_type_chirho: TypeChirho,
}

impl ReductionChirho {
    pub fn new_chirho(rd_co_chirho: CoercionChirho, rd_type_chirho: TypeChirho) -> Self {
        Self {
            rd_co_chirho,
            rd_type_chirho,
        }
    }

    /// `mkReflRedn`.
    pub fn refl_chirho(rd_type_chirho: TypeChirho) -> Self {
        Self::new_chirho(CoercionChirho::ReflChirho, rd_type_chirho)
    }

    /// `mkTransRedn`: this reduction, reached after the coercion.
    #[must_use]
    pub fn after_chirho(self, first_chirho: &CoercionChirho) -> Self {
        Self::new_chirho(
            first_chirho.and_chirho(&self.rd_co_chirho),
            self.rd_type_chirho,
        )
    }
}
