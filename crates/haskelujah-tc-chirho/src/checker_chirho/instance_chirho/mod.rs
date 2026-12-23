// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! How a class or family constraint is answered from instances: the classes the compiler
//! solves itself, functional dependencies and data family instances.
//! `compiler/GHC/Tc/Instance/` of GHC 9.14.1.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod class_chirho;
mod family_chirho;
mod fun_deps_chirho;

pub use class_chirho::*;
pub use fun_deps_chirho::*;
