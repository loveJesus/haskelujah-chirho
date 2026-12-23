// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Everything there is to know about names: the libraries' declarations, read from their
//! interfaces when somebody asks, the instances of classes and families, and choosing among
//! them.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

mod fam_inst_env_chirho;
mod global_chirho;
mod iface_to_core_chirho;
mod iface_types_chirho;
mod inst_env_chirho;
mod library_chirho;
mod literal_families_chirho;
mod rough_map_chirho;
#[cfg(test)]
mod tests_chirho;
mod unify_chirho;

pub use fam_inst_env_chirho::*;
pub use global_chirho::*;
pub use iface_to_core_chirho::tc_warning_txt_chirho;
pub use inst_env_chirho::*;
pub use library_chirho::*;
pub use literal_families_chirho::*;
pub use rough_map_chirho::*;
pub use unify_chirho::*;
