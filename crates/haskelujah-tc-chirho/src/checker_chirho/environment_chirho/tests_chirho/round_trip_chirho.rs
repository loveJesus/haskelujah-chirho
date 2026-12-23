// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Every declaration GHC wrote about its libraries becomes a thing of the checker's and
//! comes back the same.
//! workflow: next-pipeline-chirho/front-end-chirho/checker-things-chirho

use haskelujah_bootlib_chirho::interfaces_chirho::*;

use super::core_to_iface_chirho::ToIfaceChirho;
use crate::checker_chirho::environment_chirho::*;
use crate::checker_chirho::things_chirho::builtin_chirho::lifted_type_kind_chirho;
use crate::checker_chirho::things_chirho::{TyConKeyChirho, TyThingChirho};

/// What an interface says that the checker has no use for, and how often.
#[derive(Default, Debug, PartialEq, Eq)]
struct LeftOutChirho {
    /// Fields with GHC's proof that they have the type of what they are unpacked to.
    unpack_coercions_chirho: usize,
    /// Parentheses in a `MINIMAL` pragma.
    parentheses_chirho: usize,
    /// How a `CTYPE` pragma's texts were written.
    c_type_sources_chirho: usize,
    /// Declarations with `TYPE LiftedRep` where `mkTyConApp` makes `Type`, in GHC too.
    long_kinds_chirho: usize,
}

impl LeftOutChirho {
    fn decl_chirho(&mut self, decl_chirho: &mut IfaceDeclChirho) {
        match decl_chirho {
            IfaceDeclChirho::IfaceDataChirho {
                if_c_type_chirho,
                if_cons_chirho,
                ..
            } => {
                if let Some(c_type_chirho) = if_c_type_chirho {
                    self.c_type_sources_chirho += 1;
                    c_type_chirho.source_chirho = SourceTextChirho::NoSourceTextChirho;
                    c_type_chirho.type_source_chirho = SourceTextChirho::NoSourceTextChirho;
                    if let Some(header_chirho) = &mut c_type_chirho.header_chirho {
                        header_chirho.source_chirho = SourceTextChirho::NoSourceTextChirho;
                    }
                }
                let constructors_chirho = match if_cons_chirho {
                    IfaceConDeclsChirho::IfAbstractTyConChirho => &mut [][..],
                    IfaceConDeclsChirho::IfDataTyConChirho(_, constructors_chirho) => {
                        &mut constructors_chirho[..]
                    }
                    IfaceConDeclsChirho::IfNewTyConChirho(constructor_chirho) => {
                        std::slice::from_mut(&mut **constructor_chirho)
                    }
                };
                for constructor_chirho in constructors_chirho {
                    for bang_chirho in &mut constructor_chirho.if_con_stricts_chirho {
                        if matches!(bang_chirho, IfaceBangChirho::IfUnpackCoChirho(_)) {
                            self.unpack_coercions_chirho += 1;
                            *bang_chirho = IfaceBangChirho::IfUnpackChirho;
                        }
                    }
                }
            }
            IfaceDeclChirho::IfaceClassChirho {
                if_body_chirho:
                    IfaceClassBodyChirho::IfConcreteClassChirho {
                        if_min_def_chirho, ..
                    },
                ..
            } => self.formula_chirho(if_min_def_chirho),
            _ => {}
        }
    }

    fn formula_chirho(&mut self, formula_chirho: &mut IfaceBooleanFormulaChirho) {
        match formula_chirho {
            IfaceBooleanFormulaChirho::IfVarChirho(_) => {}
            IfaceBooleanFormulaChirho::IfAndChirho(parts_chirho)
            | IfaceBooleanFormulaChirho::IfOrChirho(parts_chirho) => {
                for part_chirho in parts_chirho {
                    self.formula_chirho(part_chirho);
                }
            }
            IfaceBooleanFormulaChirho::IfParensChirho(inner_chirho) => {
                self.parentheses_chirho += 1;
                self.formula_chirho(inner_chirho);
                *formula_chirho = (**inner_chirho).clone();
            }
        }
    }
}

/// Where two declarations begin to differ, with names in place of their numbers.
fn difference_chirho(theirs_chirho: &IfaceDeclChirho, ours_chirho: &IfaceDeclChirho) -> String {
    let [theirs_chirho, ours_chirho] =
        [theirs_chirho, ours_chirho].map(|decl_chirho| spelled_chirho(&format!("{decl_chirho:?}")));
    let start_chirho = theirs_chirho
        .chars()
        .zip(ours_chirho.chars())
        .position(|(left_chirho, right_chirho)| left_chirho != right_chirho)
        .unwrap_or(0);
    let part_chirho = |text_chirho: &str| {
        text_chirho
            .chars()
            .skip(start_chirho.saturating_sub(300))
            .take(700)
            .collect::<String>()
    };
    format!(
        "GHC:  {}\nours: {}",
        part_chirho(&theirs_chirho),
        part_chirho(&ours_chirho)
    )
}

fn spelled_chirho(text_chirho: &str) -> String {
    let file_chirho = LibraryInterfacesChirho::embedded_chirho();
    let mut spelled_chirho = String::new();
    let mut rest_chirho = text_chirho;
    while let Some((before_chirho, after_chirho)) = rest_chirho.split_once("IdChirho(") {
        let (number_chirho, after_chirho) = after_chirho.split_once(')').unwrap_or_default();
        let string_chirho = match number_chirho.parse() {
            Ok(id_chirho) if before_chirho.ends_with("Name") => {
                file_chirho
                    .name_chirho(NameIdChirho(id_chirho))
                    .occ_chirho
                    .text_chirho
            }
            Ok(id_chirho) if before_chirho.ends_with("String") => StringIdChirho(id_chirho),
            _ => {
                spelled_chirho.push_str(before_chirho);
                spelled_chirho.push_str(number_chirho);
                rest_chirho = after_chirho;
                continue;
            }
        };
        spelled_chirho.push_str(
            before_chirho
                .trim_end_matches("Name")
                .trim_end_matches("String"),
        );
        spelled_chirho.push_str(if string_chirho == StringIdChirho(u32::MAX) {
            "(not in the file)"
        } else {
            file_chirho.string_chirho(string_chirho)
        });
        rest_chirho = after_chirho;
    }
    (spelled_chirho + rest_chirho).replace("Chirho", "")
}

/// `TYPE LiftedRep` and `Type`, as text, by the declaration of the one as the other.
fn long_and_short_kind_chirho(to_iface_chirho: &ToIfaceChirho) -> [String; 2] {
    let short_chirho = lifted_type_kind_chirho();
    let name_chirho = TyConKeyChirho::LiftedTypeKindKeyChirho.name_chirho();
    let thing_chirho = lookup_global_chirho(name_chirho).expect("the library has Type");
    let IfaceDeclChirho::IfaceSynonymChirho {
        if_syn_rhs_chirho, ..
    } = to_iface_chirho.decl_chirho(thing_chirho)
    else {
        panic!("Type is no synonym");
    };
    [if_syn_rhs_chirho, to_iface_chirho.type_chirho(short_chirho)]
        .map(|type_chirho| format!("{type_chirho:?}"))
}

/// The things a declaration binds are the ones its own names lead to.
fn check_parts_chirho(index_chirho: &DeclIndexChirho, thing_chirho: TyThingChirho) {
    for binder_chirho in &index_chirho.binders_chirho {
        let name_chirho = library_name_chirho(*binder_chirho);
        let part_chirho = lookup_global_chirho(name_chirho)
            .unwrap_or_else(|| panic!("{name_chirho:?} is not found in {thing_chirho:?}"));
        assert_eq!(part_chirho.name_chirho(), name_chirho);
    }
}

#[test]
fn every_declaration_comes_back_chirho() {
    let to_iface_chirho = ToIfaceChirho::new_chirho();
    let file_chirho = LibraryInterfacesChirho::embedded_chirho();
    let mut left_out_chirho = LeftOutChirho::default();
    let [long_chirho, short_chirho] = long_and_short_kind_chirho(&to_iface_chirho);
    let mut total_chirho = 0;
    let mut different_chirho = Vec::new();
    for module_chirho in file_chirho.interface_modules_chirho() {
        let iface_chirho = load_interface_id_chirho(module_chirho);
        for index_chirho in iface_chirho
            .mi_decls_chirho
            .iter()
            .chain(&iface_chirho.wired_in_chirho)
        {
            total_chirho += 1;
            let mut decl_chirho = file_chirho.decl_chirho(index_chirho).unwrap();
            left_out_chirho.decl_chirho(&mut decl_chirho);
            let name_chirho = library_name_chirho(index_chirho.binders_chirho[0]);
            let thing_chirho = lookup_global_chirho(name_chirho).expect("the name is declared");
            let back_chirho = to_iface_chirho.decl_chirho(thing_chirho);
            if back_chirho == decl_chirho {
                // As it should be.
            } else if format!("{decl_chirho:?}").replace(&long_chirho, &short_chirho)
                == format!("{back_chirho:?}")
            {
                left_out_chirho.long_kinds_chirho += 1;
            } else {
                different_chirho.push(format!(
                    "{:?} {name_chirho:?}\n{}",
                    name_chirho.module_chirho(),
                    difference_chirho(&decl_chirho, &back_chirho)
                ));
            }
            check_parts_chirho(index_chirho, thing_chirho);
        }
    }
    assert!(
        different_chirho.is_empty(),
        "{} of {total_chirho} differ:\n{}",
        different_chirho.len(),
        different_chirho[..different_chirho.len().min(12)].join("\n\n")
    );
    assert_eq!(total_chirho, 20_712);
    assert_eq!(
        left_out_chirho,
        LeftOutChirho {
            unpack_coercions_chirho: 50,
            parentheses_chirho: 15,
            c_type_sources_chirho: 87,
            long_kinds_chirho: 14,
        }
    );
}
