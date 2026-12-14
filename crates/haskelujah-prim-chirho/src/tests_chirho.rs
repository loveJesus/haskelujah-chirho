// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Primitive interfaces workflow. The optional reference directory compares
//! fresh GHC answers as well as the committed answers' hashes.
use crate::*;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::path::PathBuf;

mod render_chirho;

fn check_bytes_chirho(name_chirho: &str, actual_chirho: &[u8]) {
    let hashes_chirho = include_str!("../reference-chirho/sha256-chirho.txt");
    let expected_chirho = hashes_chirho
        .lines()
        .filter_map(|line_chirho| line_chirho.split_once("  "))
        .find_map(|(hash_chirho, path_chirho)| (path_chirho == name_chirho).then_some(hash_chirho))
        .expect("missing primitive reference");
    let mut hex_chirho = String::new();
    for byte_chirho in Sha256::digest(actual_chirho) {
        write!(hex_chirho, "{byte_chirho:02x}").unwrap();
    }
    assert_eq!(hex_chirho, expected_chirho, "{name_chirho}");
}

fn check_chirho(name_chirho: &str, actual_chirho: &str) {
    if let Some(dir_chirho) = std::env::var_os("HASKELUJAH_PRIM_REFERENCE_CHIRHO") {
        let path_chirho = PathBuf::from(dir_chirho).join(name_chirho);
        let answer_chirho = std::fs::read_to_string(&path_chirho).unwrap();
        for (at_chirho, (line_chirho, expected_chirho)) in
            actual_chirho.lines().zip(answer_chirho.lines()).enumerate()
        {
            assert_eq!(
                line_chirho,
                expected_chirho,
                "{name_chirho} row {}",
                at_chirho + 1
            );
        }
        assert!(
            actual_chirho == answer_chirho,
            "different length or line endings in {name_chirho}"
        );
    }
    check_bytes_chirho(name_chirho, actual_chirho.as_bytes());
}

#[test]
fn pinned_input_and_licence_chirho() {
    check_bytes_chirho(
        "primops.txt.pp",
        include_bytes!("../vendor-chirho/ghc-9.14.1/primops.txt.pp"),
    );
    check_bytes_chirho(
        "LICENSE",
        include_bytes!("../vendor-chirho/ghc-9.14.1/LICENSE"),
    );
}

#[test]
fn all_exported_owners_namespaces_and_occurrences_equal_ghc_chirho() {
    let mut names_chirho = exports_chirho()
        .map(|item_chirho| {
            let namespace_chirho = match item_chirho {
                ExportChirho::TypeChirho(_) => "type",
                ExportChirho::OperationChirho(_) | ExportChirho::WiredChirho(_) => "value",
            };
            format!(
                "{PRIM_UNIT_CHIRHO}\t{PRIM_MODULE_CHIRHO}\t{namespace_chirho}\t{}\n",
                item_chirho.name_chirho()
            )
        })
        .collect::<Vec<_>>();
    names_chirho.sort_unstable();
    check_chirho("exports-chirho.tsv", &names_chirho.concat());
}

#[test]
fn types_roles_and_effects_equal_ghc_chirho() {
    check_chirho("api-chirho.tsv", &render_chirho::api_chirho());
}

#[test]
fn attributes_equal_genprimopcode_chirho() {
    check_chirho("attributes-chirho.tsv", &render_chirho::attributes_chirho());
}

#[test]
fn wrapper_module_equals_genprimopcode_chirho() {
    check_chirho("make-haskell-wrappers.txt", WRAPPER_SOURCE_CHIRHO);
    let declarations_chirho: Vec<_> = WRAPPER_SOURCE_CHIRHO
        .lines()
        .filter_map(|line_chirho| {
            line_chirho
                .strip_prefix("{-# NOINLINE ")?
                .strip_suffix(" #-}")
        })
        .map(|name_chirho| name_chirho.trim_matches(['(', ')']))
        .collect();
    assert!(
        declarations_chirho.into_iter().eq(OPERATIONS_CHIRHO
            .iter()
            .filter(|entry_chirho| entry_chirho.has_wrapper_chirho)
            .map(|entry_chirho| entry_chirho.signature_chirho.name_chirho))
    );
}

#[test]
fn lookup_preserves_namespaces_and_tag_identity_chirho() {
    for (at_chirho, op_chirho) in OPERATIONS_CHIRHO.iter().enumerate() {
        let name_chirho = op_chirho.signature_chirho.name_chirho;
        assert_eq!(at_chirho, usize::from(op_chirho.tag_chirho));
        assert!(std::ptr::eq(
            operation_chirho(name_chirho).unwrap(),
            op_chirho
        ));
        assert!(std::ptr::eq(
            value_chirho(name_chirho).unwrap(),
            &op_chirho.signature_chirho
        ));
        assert!(primitive_type_chirho(name_chirho).is_none());
        if let Some(vector_chirho) = op_chirho.vector_chirho {
            let tc_chirho = primitive_type_chirho(&format!(
                "{}X{}#",
                vector_chirho.element_chirho, vector_chirho.lanes_chirho
            ))
            .unwrap();
            assert_eq!(
                tc_chirho.representation_chirho,
                RepresentationChirho::VectorChirho(vector_chirho)
            );
            assert!(primitive_type_chirho(vector_chirho.scalar_chirho).is_some());
            assert!(matches!(
                u16::from(vector_chirho.lanes_chirho) * u16::from(vector_chirho.width_chirho),
                128 | 256 | 512
            ));
            assert!(!op_chirho.has_wrapper_chirho);
        }
    }
    for ty_chirho in PRIMITIVE_TYPES_CHIRHO {
        assert!(std::ptr::eq(
            primitive_type_chirho(ty_chirho.name_chirho).unwrap(),
            ty_chirho
        ));
        assert!(value_chirho(ty_chirho.name_chirho).is_none());
    }
    for sig_chirho in WIRED_VALUES_CHIRHO {
        assert!(std::ptr::eq(
            value_chirho(sig_chirho.name_chirho).unwrap(),
            sig_chirho
        ));
        assert!(operation_chirho(sig_chirho.name_chirho).is_none());
    }
    for miss_chirho in [
        "",
        "(+#)",
        "GHC.Internal.Prim.+#",
        "State",
        "GTCHAR#",
        "indexWord8ArrayAsWord8#",
        "FloatX1#",
    ] {
        assert!(
            value_chirho(miss_chirho).is_none() && primitive_type_chirho(miss_chirho).is_none()
        );
    }
    assert!(!operation_chirho("tagToEnum#").unwrap().has_wrapper_chirho);
    assert_eq!(value_chirho("catch#").unwrap().arity_chirho(), 3);
    assert_eq!(value_chirho("coerce").unwrap().arity_chirho(), 1);
    assert_eq!(value_chirho("void#").unwrap().arity_chirho(), 0);
}
