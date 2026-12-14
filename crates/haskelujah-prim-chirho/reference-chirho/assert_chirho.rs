// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

// Shared by the primitive table and the Next checker tests. Inputs are
// only compared. Neither the generator nor the loader reads these answers.
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::path::PathBuf;

pub(super) fn check_bytes_chirho(name_chirho: &str, actual_chirho: &[u8]) {
    let hashes_chirho = include_str!("sha256-chirho.txt");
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

pub(super) fn check_chirho(name_chirho: &str, actual_chirho: &str) {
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
