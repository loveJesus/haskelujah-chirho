// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The vendored tree is the one `vendor_chirho.py` took from GHC's tarball, and what is
//! embedded in the binary is that tree's bytes.
//! workflow: next-pipeline-chirho/sources-chirho/boot-libraries-chirho

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::{crate_path_chirho, read_chirho, sha256_chirho};
use crate::{EmbeddedReaderChirho, embedded_file_chirho, embedded_files_chirho};
use haskelujah_cpp_chirho::FileReaderChirho;

/// The list of hashes: path under `vendor-chirho/` to SHA-256.
fn listed_chirho() -> BTreeMap<String, String> {
    read_chirho("vendor-chirho/SHA256SUMS-chirho")
        .lines()
        .map(|line_chirho| {
            let (hash_chirho, path_chirho) = line_chirho
                .split_once("  ")
                .unwrap_or_else(|| panic!("the line {line_chirho:?} is not a hash and a path"));
            (path_chirho.to_owned(), hash_chirho.to_owned())
        })
        .collect()
}

/// Every file below a directory, as its path from `root_chirho` with forward slashes.
fn files_below_chirho(directory_chirho: &Path, root_chirho: &Path, into_chirho: &mut Vec<String>) {
    let entries_chirho = fs::read_dir(directory_chirho)
        .unwrap_or_else(|error_chirho| panic!("{}: {error_chirho}", directory_chirho.display()));
    for entry_chirho in entries_chirho {
        let path_chirho = entry_chirho.expect("a directory entry").path();
        if path_chirho.is_dir() {
            files_below_chirho(&path_chirho, root_chirho, into_chirho);
        } else {
            let relative_chirho = path_chirho
                .strip_prefix(root_chirho)
                .expect("a path below the root");
            let parts_chirho: Vec<String> = relative_chirho
                .components()
                .map(|part_chirho| part_chirho.as_os_str().to_string_lossy().into_owned())
                .collect();
            into_chirho.push(parts_chirho.join("/"));
        }
    }
}

/// The files of GHC's in `vendor-chirho/` are exactly the listed ones, byte for byte. A
/// checkout that changed a line ending or lost a file a nested ignore rule covers fails
/// here.
#[test]
fn vendored_files_are_the_listed_ones_chirho() {
    let listed_chirho = listed_chirho();
    let vendor_chirho = crate_path_chirho("vendor-chirho");
    let mut present_chirho = Vec::new();
    for entry_chirho in fs::read_dir(&vendor_chirho).expect("the vendored directory") {
        let path_chirho = entry_chirho.expect("a directory entry").path();
        if path_chirho.is_dir() {
            files_below_chirho(&path_chirho, &vendor_chirho, &mut present_chirho);
        }
    }
    present_chirho.sort();
    let wanted_chirho: Vec<&String> = listed_chirho.keys().collect();
    assert_eq!(present_chirho.iter().collect::<Vec<_>>(), wanted_chirho);
    let changed_chirho: Vec<&String> = present_chirho
        .iter()
        .filter(|path_chirho| {
            let bytes_chirho = fs::read(vendor_chirho.join(path_chirho)).expect("a vendored file");
            sha256_chirho(&bytes_chirho) != listed_chirho[*path_chirho]
        })
        .collect();
    assert!(
        changed_chirho.is_empty(),
        "changed since they were vendored: {changed_chirho:?}"
    );
}

/// What the binary carries is the vendored bytes, and the table can be searched.
#[test]
fn embedded_files_are_vendored_ones_chirho() {
    let listed_chirho = listed_chirho();
    let mut before_chirho = "";
    let mut count_chirho = 0;
    for (path_chirho, text_chirho) in embedded_files_chirho() {
        assert!(before_chirho < path_chirho, "{path_chirho} is out of order");
        before_chirho = path_chirho;
        count_chirho += 1;
        assert_eq!(
            listed_chirho.get(path_chirho),
            Some(&sha256_chirho(text_chirho.as_bytes())),
            "{path_chirho}"
        );
        assert_eq!(
            embedded_file_chirho(path_chirho),
            Some(text_chirho),
            "{path_chirho}"
        );
    }
    assert!(count_chirho > 0, "nothing is embedded");
    assert_eq!(
        embedded_file_chirho("ghc-9.14.1/libraries/base/src/NoSuchModule.hs"),
        None
    );
}

/// The reader names one file one way however a run spells its path, and never leaves
/// the embedded tree or passes through a directory that is not there.
#[test]
fn reader_follows_paths_as_a_file_system_chirho() {
    let reader_chirho = EmbeddedReaderChirho {
        root_chirho: "ghc-9.14.1/libraries/ghc-internal",
    };
    let identity_chirho = |path_chirho: &str| {
        reader_chirho
            .read_chirho(path_chirho)
            .map(|found_chirho| found_chirho.identity_chirho)
    };
    let header_chirho = Some("/ghc-9.14.1/libraries/ghc-internal/include/HsBase.h".to_owned());
    assert_eq!(identity_chirho("include/HsBase.h"), header_chirho);
    assert_eq!(
        identity_chirho("./include/../include//HsBase.h"),
        header_chirho
    );
    assert_eq!(
        identity_chirho("src/GHC/../../include/HsBase.h"),
        header_chirho
    );
    assert_eq!(
        identity_chirho("/ghc-9.14.1/libraries/ghc-internal/include/HsBase.h"),
        header_chirho
    );
    assert_eq!(
        identity_chirho("../../rts/include/rts/Signals.h"),
        Some("/ghc-9.14.1/rts/include/rts/Signals.h".to_owned())
    );
    for missing_chirho in [
        "include/NoSuchHeader.h",
        "no-such-directory/../include/HsBase.h",
        "include/HsBase.h/../HsBase.h",
        "../../../../etc/passwd",
        "/../ghc-9.14.1/rts/include/MachDeps.h",
        "include",
        "",
    ] {
        assert_eq!(identity_chirho(missing_chirho), None, "{missing_chirho:?}");
    }
}
