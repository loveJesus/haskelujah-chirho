// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Types and kinds: `compiler/GHC/Core/TyCo` and `compiler/GHC/Core/Type.hs` of GHC 9.14.1,
//! without casts and coercions: this checker keeps no equality evidence, and refuses a
//! program whose types need an explicit one.
//!
//! A type is a `Copy` handle to a shared node: types built alike are the same node, so
//! [`TypeChirho::same_chirho`] answers most questions of equality at once. Types with
//! different bound variables, or a synonym and what it stands for, are different nodes
//! although equal; [`eq_type_chirho`] is GHC's `eqType`.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

mod build_chirho;
mod compare_chirho;
mod fvs_chirho;
mod kind_chirho;
mod rep_chirho;
mod sets_chirho;
mod skolem_info_chirho;
mod split_chirho;
mod subst_chirho;
mod tidy_chirho;
mod var_chirho;
mod view_chirho;

pub use build_chirho::*;
pub use compare_chirho::*;
pub use fvs_chirho::*;
pub use kind_chirho::*;
pub use rep_chirho::*;
pub use sets_chirho::*;
pub use skolem_info_chirho::*;
pub use split_chirho::*;
pub use subst_chirho::*;
pub use tidy_chirho::*;
pub use var_chirho::*;
pub use view_chirho::*;
