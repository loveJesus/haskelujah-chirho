// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The names the renamer knows by itself are names of GHC's library.
//! workflow: next-pipeline-chirho/front-end-chirho/rename-chirho

use super::syntax_chirho::KnownNameChirho;
use crate::checker_chirho::environment_chirho::lookup_global_chirho;

#[test]
fn known_names_are_declared_chirho() {
    let missing_chirho: Vec<String> = KnownNameChirho::ALL_CHIRHO
        .iter()
        // GHC has the name and no function yet: `OverloadedRecordUpdate` asks for
        // `RebindableSyntax`, and so for a function of the source's own.
        .filter(|known_chirho| **known_chirho != KnownNameChirho::SetFieldChirho)
        .map(|known_chirho| known_chirho.name_chirho())
        .filter(|name_chirho| lookup_global_chirho(*name_chirho).is_none())
        .map(|name_chirho| format!("{name_chirho:?}"))
        .collect();
    assert!(missing_chirho.is_empty(), "{missing_chirho:#?}");
}
