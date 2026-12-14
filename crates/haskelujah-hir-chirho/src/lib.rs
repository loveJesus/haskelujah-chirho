// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

#![forbid(unsafe_code)]

//! Compiler-independent identities and terms. No legacy type or evidence lookup.

mod groups_chirho;
mod interface_chirho;
mod lower_chirho;
mod names_chirho;
mod terms_chirho;

pub use groups_chirho::binding_groups_chirho;
pub use interface_chirho::*;
pub use lower_chirho::{
    NameCatalogueChirho, RenamedDeclarationsChirho, lower_module_chirho,
    lower_module_with_integer_literals_chirho, lower_module_with_interfaces_chirho,
    lower_module_with_policy_chirho, rename_declarations_chirho,
};
pub use names_chirho::{
    NameIdChirho, NameInfoChirho, NamespaceChirho, OriginalNameChirho, UnitIdentityChirho,
    WiredNameChirho,
};
pub use terms_chirho::{
    BindingChirho, ClassDeclChirho, ClassMethodChirho, ConstructorChirho, DataDeclChirho,
    DeclaredBodyChirho, DeclaredBodyKeyChirho, ExprChirho, ExprIdChirho, ExprKindChirho,
    HirErrorChirho, HirErrorKindChirho, InstanceDeclChirho, InstanceMethodChirho, LimitsChirho,
    MatchArmChirho, ModuleChirho, PatternChirho, PatternKindChirho, PrimitiveBindingChirho,
    PrimitiveContractChirho, SurfacePredicateChirho, SurfaceSignatureChirho, SurfaceTypeChirho,
    SynonymDeclChirho,
};
