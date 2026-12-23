// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

#![forbid(unsafe_code)]

//! An independent, elaborating checker. It never calls legacy typing.

/// Compiler-created, monomorphic application of Main.main; never a source-scope name.
pub const MAIN_ENTRY_CHIRHO: &str = "%next:checked-main-chirho";

mod check_chirho;
pub mod checker_chirho;
mod interface_chirho;
pub mod rename_chirho;
pub use interface_chirho::project_interface_chirho;
mod error_chirho;
pub mod primitive_chirho;
mod schemes_chirho;
#[cfg(test)]
mod schemes_tests_chirho;
mod solver_chirho;
#[cfg(test)]
mod tests_chirho;
mod types_chirho;

pub use check_chirho::{
    AbstractionChirho, CheckedBodiesChirho, CheckedModuleChirho, WrapStepChirho,
    check_module_chirho, check_primitive_bodies_chirho,
};
pub use error_chirho::{TcErrorChirho, TcErrorKindChirho};
pub use schemes_chirho::SchemeChirho;
pub use solver_chirho::{
    ClassInfoChirho, EqualityChirho, EvTermChirho, EvVarChirho, GivenDictChirho,
    InstanceInfoChirho, InstanceMethodInfoChirho, MethodInfoChirho, ScopeIdChirho, ScopeKindChirho,
    SolverChirho, WantedDictChirho, WantedOriginChirho,
};
pub use types_chirho::{
    MetaIdChirho, RigidIdChirho, TyChirho, TyConChirho, TyNodeChirho, TypeArenaChirho,
};
