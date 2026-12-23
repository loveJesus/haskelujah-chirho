// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The reader understands all of the interface file: it writes the same bytes again, and
//! finds as many of each thing as GHC has.
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use super::*;

const COUNTS_CHIRHO: &str = include_str!("../../interfaces-chirho/counts-chirho.tsv");
const SUMS_CHIRHO: &str = include_str!("../../interfaces-chirho/SHA256SUMS-chirho");

fn library_chirho() -> &'static LibraryInterfacesChirho {
    LibraryInterfacesChirho::embedded_chirho()
}

fn text_chirho(name_chirho: NameIdChirho) -> &'static str {
    let library_chirho = library_chirho();
    library_chirho.string_chirho(
        library_chirho
            .name_chirho(name_chirho)
            .occ_chirho
            .text_chirho,
    )
}

#[test]
fn the_reader_writes_the_same_file_chirho() {
    let library_chirho = library_chirho();
    let digest_chirho: String = Sha256::digest(&library_chirho.bytes_chirho)
        .iter()
        .map(|byte_chirho| format!("{byte_chirho:02x}"))
        .collect();
    assert!(
        SUMS_CHIRHO
            .lines()
            .any(|line_chirho| line_chirho.starts_with(&digest_chirho)),
        "the unpacked file is not the one SHA256SUMS-chirho was made for"
    );
    let written_chirho = library_chirho.write_chirho().expect("the file reads");
    assert_eq!(written_chirho.len(), library_chirho.bytes_chirho.len());
    let first_difference_chirho = written_chirho
        .iter()
        .zip(&library_chirho.bytes_chirho)
        .position(|(ours_chirho, theirs_chirho)| ours_chirho != theirs_chirho);
    assert_eq!(first_difference_chirho, None);
}

fn warnings_chirho(warnings_chirho: &IfaceWarningsChirho) -> usize {
    match warnings_chirho {
        IfaceWarningsChirho::IfWarnAllChirho(_) => 1,
        IfaceWarningsChirho::IfWarnSomeChirho(declarations_chirho, exports_chirho) => {
            declarations_chirho.len() + exports_chirho.len()
        }
    }
}

/// The counts file's columns for one module, `ids_left_out` aside: that one is only GHC's.
fn count_chirho(iface_chirho: &ModIfaceChirho) -> BTreeMap<&'static str, usize> {
    let mut counts_chirho = BTreeMap::from([
        ("modules", 1),
        ("exports", iface_chirho.mi_exports_chirho.len()),
        ("fixities", iface_chirho.mi_fixities_chirho.len()),
        ("warnings", warnings_chirho(&iface_chirho.mi_warns_chirho)),
        ("built_in", iface_chirho.wired_in_chirho.len()),
        ("instances", iface_chirho.mi_insts_chirho.len()),
        ("family_instances", iface_chirho.mi_fam_insts_chirho.len()),
        ("complete", iface_chirho.mi_complete_matches_chirho.len()),
        ("defaults", iface_chirho.mi_defaults_chirho.len()),
    ]);
    let mut add_chirho = |column_chirho, count_chirho| {
        *counts_chirho.entry(column_chirho).or_insert(0) += count_chirho;
    };
    for index_chirho in &iface_chirho.mi_decls_chirho {
        match library_chirho()
            .decl_chirho(index_chirho)
            .expect("the declaration reads")
        {
            IfaceDeclChirho::IfaceIdChirho { .. } => add_chirho("ids", 1),
            IfaceDeclChirho::IfaceDataChirho { if_cons_chirho, .. } => {
                let constructors_chirho = if_cons_chirho.visible_chirho();
                add_chirho("data", 1);
                add_chirho("constructors", constructors_chirho.len());
                for constructor_chirho in constructors_chirho {
                    add_chirho("fields", constructor_chirho.if_con_fields_chirho.len());
                }
            }
            IfaceDeclChirho::IfaceSynonymChirho { .. } => add_chirho("synonyms", 1),
            IfaceDeclChirho::IfaceFamilyChirho { .. } => add_chirho("families", 1),
            IfaceDeclChirho::IfaceClassChirho { if_body_chirho, .. } => {
                add_chirho("classes", 1);
                if let IfaceClassBodyChirho::IfConcreteClassChirho {
                    if_ats_chirho,
                    if_sigs_chirho,
                    ..
                } = if_body_chirho
                {
                    add_chirho("methods", if_sigs_chirho.len());
                    add_chirho("associated", if_ats_chirho.len());
                }
            }
            IfaceDeclChirho::IfaceAxiomChirho { .. } => add_chirho("axioms", 1),
            IfaceDeclChirho::IfacePatSynChirho { .. } => add_chirho("patterns", 1),
        }
    }
    counts_chirho
}

#[test]
fn it_finds_what_ghc_has_chirho() {
    let library_chirho = library_chirho();
    let mut found_chirho: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    for module_chirho in library_chirho.interface_modules_chirho() {
        let iface_chirho = library_chirho
            .interface_chirho(module_chirho)
            .expect("the module reads")
            .expect("the directory lists it");
        let package_chirho = library_chirho.module_chirho(module_chirho).package_chirho;
        let package_chirho = library_chirho.string_chirho(
            library_chirho.packages_chirho()[package_chirho.index_chirho()].name_chirho,
        );
        for row_chirho in [package_chirho, "total"] {
            let row_chirho = found_chirho.entry(row_chirho).or_default();
            for (column_chirho, count_chirho) in count_chirho(&iface_chirho) {
                *row_chirho.entry(column_chirho).or_default() += count_chirho;
            }
        }
    }

    let mut lines_chirho = COUNTS_CHIRHO
        .lines()
        .filter(|line_chirho| !line_chirho.starts_with('#'));
    let columns_chirho: Vec<_> = lines_chirho
        .next()
        .expect("a heading")
        .split('\t')
        .skip(1)
        .collect();
    let mut rows_chirho = 0;
    for line_chirho in lines_chirho {
        let mut cells_chirho = line_chirho.split('\t');
        let package_chirho = cells_chirho.next().expect("a package");
        for (column_chirho, cell_chirho) in columns_chirho.iter().zip(cells_chirho) {
            if *column_chirho == "ids_left_out" {
                continue;
            }
            let expected_chirho: usize = cell_chirho.parse().expect("a count");
            let actual_chirho = found_chirho[package_chirho]
                .get(column_chirho)
                .copied()
                .unwrap_or(0);
            assert_eq!(
                actual_chirho, expected_chirho,
                "{column_chirho} of {package_chirho}"
            );
        }
        rows_chirho += 1;
    }
    assert_eq!(rows_chirho, found_chirho.len());
}

#[test]
fn a_declaration_is_read_by_what_it_binds_chirho() {
    let library_chirho = library_chirho();
    assert_eq!(library_chirho.compiler_version_chirho(), "9.14.1");
    let functor_chirho = library_chirho
        .interface_modules_chirho()
        .filter_map(|module_chirho| library_chirho.interface_chirho(module_chirho).unwrap())
        .flat_map(|iface_chirho| iface_chirho.mi_decls_chirho)
        .find(|index_chirho| text_chirho(index_chirho.binders_chirho[0]) == "Functor")
        .expect("Functor is declared");
    let bound_chirho: Vec<_> = functor_chirho
        .binders_chirho
        .iter()
        .copied()
        .map(text_chirho)
        .collect();
    assert_eq!(bound_chirho, ["Functor", "fmap", "<$"]);
    let IfaceDeclChirho::IfaceClassChirho {
        if_binders_chirho,
        if_body_chirho: IfaceClassBodyChirho::IfConcreteClassChirho { if_sigs_chirho, .. },
        ..
    } = library_chirho.decl_chirho(&functor_chirho).unwrap()
    else {
        panic!("Functor is a class");
    };
    assert_eq!(if_binders_chirho.len(), 1);
    let defaults_chirho: Vec<_> = if_sigs_chirho
        .iter()
        .map(|method_chirho| method_chirho.default_chirho.is_some())
        .collect();
    assert_eq!(defaults_chirho, [false, true]);
}
