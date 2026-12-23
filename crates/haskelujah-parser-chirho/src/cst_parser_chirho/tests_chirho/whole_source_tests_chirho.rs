// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The tree the parser builds holds every byte of its source, whatever the source is, and
//! what the parser gives up on costs the declarations behind it nothing. Before this a
//! closing brace that answered nothing ended the module's body, and everything behind it
//! was dropped from the tree: eight of GHC's own library sources were lost that way.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use haskelujah_ast_chirho::decl_chirho::DeclChirho;
use haskelujah_ast_chirho::pat_chirho::PatChirho;
use haskelujah_span_chirho::FileIdChirho;
use haskelujah_syntax_chirho::cst_chirho::SyntaxKindChirho;
use haskelujah_syntax_chirho::green_chirho::{GreenElementChirho, GreenNodeChirho};

use super::ParserChirho;
use crate::lower_chirho::lower_module_chirho;

fn text_of_chirho(node_chirho: &GreenNodeChirho, text_chirho: &mut String) {
    for child_chirho in node_chirho.children_chirho() {
        match child_chirho {
            GreenElementChirho::NodeChirho(child_chirho) => {
                text_of_chirho(child_chirho, text_chirho)
            }
            GreenElementChirho::TokenChirho(token_chirho) => {
                text_chirho.push_str(token_chirho.text_chirho());
            }
        }
    }
}

fn has_error_chirho(node_chirho: &GreenNodeChirho) -> bool {
    node_chirho.kind_chirho() == SyntaxKindChirho::ErrorNodeChirho
        || node_chirho.children_chirho().iter().any(|child_chirho| {
            matches!(child_chirho, GreenElementChirho::NodeChirho(child_chirho) if has_error_chirho(child_chirho))
        })
}

/// The names the module binds at its top level.
fn bound_chirho(source_chirho: &str) -> Vec<String> {
    let file_chirho = FileIdChirho::SYNTHETIC_CHIRHO;
    let green_chirho = ParserChirho::new_chirho(source_chirho, file_chirho).parse_chirho();
    lower_module_chirho(&green_chirho, file_chirho)
        .decls_chirho
        .iter()
        .filter_map(|declaration_chirho| match declaration_chirho {
            DeclChirho::FunBindChirho { name_chirho, .. }
            | DeclChirho::PatBindChirho {
                pat_chirho: PatChirho::VarChirho(name_chirho),
                ..
            } => Some(name_chirho.text_chirho().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_tree_holds_every_byte_of_any_source_chirho() {
    for source_chirho in [
        "",
        "}",
        "}\n}\n",
        "module SampleChirho where }",
        "module SampleChirho where\nfirstChirho = 1 }\nlastChirho = 2\n",
        "module SampleChirho where {\nfirstChirho = 1 }\nlastChirho = 2\n",
        "module SampleChirho where {\nfirstChirho = 1 } } lastChirho = 2 }\n",
        "module SampleChirho where\nfirstChirho :: forall {k} (a :: k). a\nlastChirho = 2\n",
        "firstChirho = case 1 of { 1 -> 2 } }\nlastChirho = 2\n",
        "module SampleChirho where\n# 3 \"sample.hs\"\nfirstChirho = 1 }\n# 9 \"sample.hs\"\nlastChirho = 2\n",
    ] {
        let green_chirho =
            ParserChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho();
        let mut text_chirho = String::new();
        text_of_chirho(&green_chirho, &mut text_chirho);
        assert_eq!(text_chirho, source_chirho);
    }
}

/// A closing brace that answers nothing is an error where it stands and nowhere else.
#[test]
fn declarations_are_read_behind_a_stray_closing_brace_chirho() {
    for source_chirho in [
        "module SampleChirho where\nfirstChirho = 1 }\nlastChirho = 2\n",
        "module SampleChirho where\nfirstChirho = 1\n}\nlastChirho = 2\n",
        "firstChirho = 1 }\nlastChirho = 2\n",
    ] {
        assert_eq!(
            bound_chirho(source_chirho),
            ["firstChirho", "lastChirho"],
            "{source_chirho}"
        );
        let green_chirho =
            ParserChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho();
        assert!(has_error_chirho(&green_chirho), "{source_chirho}");
    }
}

/// A body in written braces ends at the brace that closes it. What stands behind it is kept
/// as an error and is no declaration of the module.
#[test]
fn text_behind_a_closed_body_is_an_error_chirho() {
    let source_chirho = "module SampleChirho where {\nfirstChirho = 1 }\nlastChirho = 2\n";
    assert_eq!(bound_chirho(source_chirho), ["firstChirho"]);
    let green_chirho =
        ParserChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho();
    assert!(has_error_chirho(&green_chirho));
    let closed_chirho = "module SampleChirho where {\nfirstChirho = 1 }\n";
    let green_chirho =
        ParserChirho::new_chirho(closed_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho();
    assert!(!has_error_chirho(&green_chirho));
}

/// A line marker is no token of the program: declarations are the same with it and
/// without it, wherever it stands.
#[test]
fn a_line_marker_changes_no_declaration_chirho() {
    let plain_chirho = "module SampleChirho where\nfirstChirho = lastChirho\n  where\n    lastChirho = 1\nlastChirho = case 2 of\n  2 -> 3\n";
    let marked_chirho = "# 1 \"sample.hs\"\nmodule SampleChirho where\n# 5 \"sample.hs\"\nfirstChirho = lastChirho\n# 6 \"sample.hs\"\n  where\n# 7 \"sample.hs\"\n    lastChirho = 1\nlastChirho = case 2 of\n# 9 \"sample.hs\"\n  2 -> {-# LINE 10 \"sample.hs\" #-} 3\n";
    assert_eq!(bound_chirho(plain_chirho), ["firstChirho", "lastChirho"]);
    assert_eq!(bound_chirho(marked_chirho), bound_chirho(plain_chirho));
    let green_chirho =
        ParserChirho::new_chirho(marked_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho();
    assert!(!has_error_chirho(&green_chirho));
}
