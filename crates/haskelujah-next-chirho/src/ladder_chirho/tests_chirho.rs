// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The rows made of small sources, and the ladder over the three embedded libraries.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use std::collections::BTreeSet;
use std::sync::LazyLock;

use haskelujah_bootlib_chirho::{BootLibraryChirho, BootPackageChirho, SourceKindChirho};
use haskelujah_syntax_chirho::cst_chirho::SyntaxKindChirho;
use haskelujah_syntax_chirho::green_chirho::GreenBuilderChirho;
use haskelujah_syntax_chirho::token_chirho::TokenKindChirho;

use super::syntax_chirho::KeptChirho;
use super::*;
use crate::next_chirho::parse_chirho::{ParseFaultChirho, parse_with_permitted_pragmas_chirho};

const TARGET_CHIRHO: BootProfileChirho = BootProfileChirho::AARCH64_APPLE_DARWIN_CHIRHO;

/// The ladder over the three libraries, climbed once for the tests that read it.
static LADDER_CHIRHO: LazyLock<LadderChirho> =
    LazyLock::new(|| climb_chirho(&TARGET_CHIRHO).expect("the ladder"));

/// Where the measurement is kept: beside the workflow it belongs to.
const KEPT_CHIRHO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec-chirho/workflows-chirho/next-pipeline-chirho/library-ladder-chirho"
);

fn report_chirho(text_chirho: &str) -> crate::next_chirho::parse_chirho::ParseReportChirho {
    read_source_chirho(
        text_chirho,
        FileIdChirho::SYNTHETIC_CHIRHO,
        ReadOptionsChirho {
            permitted_pragmas_chirho: &BTreeSet::new(),
            compiler_source_chirho: true,
            header_language_chirho: Some(&[]),
            tolerant_chirho: true,
        },
    )
}

/// The rows of a source as the reader leaves them, before name resolution.
fn sample_chirho<'a>(package_chirho: &'static str, text_chirho: &'a str) -> SourceTextChirho<'a> {
    SourceTextChirho {
        package_chirho,
        module_chirho: "SampleChirho",
        text_chirho,
    }
}

fn rows_chirho(text_chirho: &str) -> Vec<RowChirho> {
    syntax_chirho::rows_chirho(
        sample_chirho("sample", text_chirho),
        &report_chirho(text_chirho),
    )
    .into_iter()
    .map(|placed_chirho| placed_chirho.row_chirho)
    .collect()
}

/// Two declarations, each `name = name`, as a tree made by hand: which tokens stand in
/// which node at the top level is the caller's to say, a node for each group and no node
/// for a group marked so. The rows come with the declarations the syntax tree is said to
/// keep, given by the byte each starts at.
fn rows_of_tree_chirho(
    groups_chirho: &[(bool, &[&str])],
    kept_chirho: &[usize],
    faults_chirho: &[ParseFaultChirho],
) -> Vec<(String, LevelChirho, Vec<String>)> {
    let mut builder_chirho = GreenBuilderChirho::new_chirho();
    let mut text_chirho = String::new();
    builder_chirho.start_node_chirho(SyntaxKindChirho::SourceFileChirho);
    for (in_node_chirho, words_chirho) in groups_chirho {
        if *in_node_chirho {
            builder_chirho.start_node_chirho(SyntaxKindChirho::FunBindChirho);
        }
        for word_chirho in *words_chirho {
            let kind_chirho = match *word_chirho {
                "=" => TokenKindChirho::EqualsChirho,
                " " | "\n" => TokenKindChirho::WhitespaceTriviaChirho,
                _ => TokenKindChirho::VarIdChirho,
            };
            builder_chirho.token_chirho(kind_chirho, word_chirho);
            text_chirho.push_str(word_chirho);
        }
        if *in_node_chirho {
            builder_chirho.finish_node_chirho();
        }
    }
    builder_chirho.finish_node_chirho();
    let green_chirho = builder_chirho.finish_chirho();
    assert_eq!(green_chirho.text_len_chirho(), text_chirho.len());
    syntax_chirho::built_rows_chirho(
        sample_chirho("sample", &text_chirho),
        &green_chirho,
        &KeptChirho {
            starts_chirho: kept_chirho.to_vec(),
            binders_chirho: Vec::new(),
        },
        faults_chirho,
    )
    .into_iter()
    .map(|placed_chirho| {
        let row_chirho = placed_chirho.row_chirho;
        (
            row_chirho.declaration_chirho,
            row_chirho.level_chirho,
            row_chirho.refusals_chirho,
        )
    })
    .collect()
}

const FIRST_CHIRHO: &[&str] = &["aChirho", " ", "=", " ", "bChirho", "\n"];
const SECOND_CHIRHO: &[&str] = &["cChirho", " ", "=", " ", "dChirho", "\n"];
/// The byte the second of the two declarations starts at.
const SECOND_START_CHIRHO: usize = 18;

/// A declaration is read when the parser built a node for all of it and for nothing else,
/// and the syntax tree kept it. The three ways the parser or the tree can fall short of
/// that without a recovery each leave the declaration unread, with the reason.
#[test]
fn a_declaration_the_parser_or_the_tree_shortchanged_is_unread_chirho() {
    let parsed_chirho =
        |rows_chirho: &[(String, LevelChirho, Vec<String>)]| -> Vec<(String, bool)> {
            rows_chirho
                .iter()
                .map(|(name_chirho, level_chirho, _)| {
                    (
                        name_chirho.clone(),
                        *level_chirho == LevelChirho::ParsedChirho,
                    )
                })
                .collect()
        };
    let both_chirho = [("aChirho".to_owned(), true), ("cChirho".to_owned(), true)];

    // The control: a node for each, and the tree keeps each.
    let rows_chirho = rows_of_tree_chirho(
        &[(true, FIRST_CHIRHO), (true, SECOND_CHIRHO)],
        &[0, SECOND_START_CHIRHO],
        &[],
    );
    assert_eq!(parsed_chirho(&rows_chirho), both_chirho);

    // One node holds both: neither is the declaration the parser built.
    let joined_chirho: Vec<&str> = [FIRST_CHIRHO, SECOND_CHIRHO].concat();
    let rows_chirho =
        rows_of_tree_chirho(&[(true, &joined_chirho)], &[0, SECOND_START_CHIRHO], &[]);
    assert_eq!(
        parsed_chirho(&rows_chirho),
        [("aChirho".to_owned(), false), ("cChirho".to_owned(), false)]
    );
    assert!(
        rows_chirho
            .iter()
            .all(|row_chirho| row_chirho.2.len() == 1 && row_chirho.2[0].contains("as one"))
    );

    // A token of the second stands in no node.
    let rows_chirho = rows_of_tree_chirho(
        &[
            (true, FIRST_CHIRHO),
            (false, &SECOND_CHIRHO[..1]),
            (true, &SECOND_CHIRHO[1..]),
        ],
        &[0, SECOND_START_CHIRHO],
        &[],
    );
    assert_eq!(
        parsed_chirho(&rows_chirho),
        [("aChirho".to_owned(), true), ("cChirho".to_owned(), false)]
    );
    assert!(rows_chirho[1].2[0].contains("outside"), "{rows_chirho:?}");

    // The syntax tree keeps the first only.
    let rows_chirho =
        rows_of_tree_chirho(&[(true, FIRST_CHIRHO), (true, SECOND_CHIRHO)], &[0], &[]);
    assert_eq!(
        parsed_chirho(&rows_chirho),
        [("aChirho".to_owned(), true), ("cChirho".to_owned(), false)]
    );
    assert!(
        rows_chirho[1].2[0].contains("keeps nothing"),
        "{rows_chirho:?}"
    );

    // A refusal with no place in the text is every declaration's.
    let rows_chirho = rows_of_tree_chirho(
        &[(true, FIRST_CHIRHO), (true, SECOND_CHIRHO)],
        &[0, SECOND_START_CHIRHO],
        &[ParseFaultChirho {
            kind_chirho: crate::next_chirho::NextErrorKindChirho::UnsupportedChirho,
            message_chirho: "about the whole source".into(),
            span_chirho: None,
            detail_chirho: None,
        }],
    );
    assert_eq!(
        parsed_chirho(&rows_chirho),
        [("aChirho".to_owned(), false), ("cChirho".to_owned(), false)]
    );
}

fn named_chirho<'a>(rows_chirho: &'a [RowChirho], declaration_chirho: &str) -> &'a RowChirho {
    let found_chirho: Vec<&RowChirho> = rows_chirho
        .iter()
        .filter(|row_chirho| row_chirho.declaration_chirho == declaration_chirho)
        .collect();
    assert_eq!(
        found_chirho.len(),
        1,
        "{declaration_chirho} in {rows_chirho:#?}"
    );
    found_chirho[0]
}

#[test]
fn a_signature_and_its_clauses_are_one_row_chirho() {
    let rows_chirho = rows_chirho(
        "module SampleChirho (firstChirho) where\n\
         import Other (thing)\n\
         firstChirho, otherChirho :: Bool -> Bool\n\
         firstChirho True = False\n\
         -- a comment between the clauses\n\
         firstChirho False = True\n\
         otherChirho flag = flag\n\
         data PairChirho = PairChirho Bool Bool\n\
         infixr 5 +++\n\
         instance Show PairChirho where\n  show _ = \"pair\"\n\
         lastChirho = firstChirho True\n",
    );
    let kinds_chirho: Vec<(RowKindChirho, &str)> = rows_chirho
        .iter()
        .map(|row_chirho| {
            (
                row_chirho.kind_chirho,
                row_chirho.declaration_chirho.as_str(),
            )
        })
        .collect();
    assert_eq!(
        kinds_chirho,
        [
            (RowKindChirho::HeaderChirho, "module SampleChirho"),
            (RowKindChirho::ImportChirho, "import Other"),
            (RowKindChirho::ValueChirho, "firstChirho"),
            (RowKindChirho::ValueChirho, "otherChirho"),
            (RowKindChirho::TypeChirho, "data PairChirho"),
            (RowKindChirho::FixityChirho, "infixr 5 +++"),
            (RowKindChirho::InstanceChirho, "instance Show PairChirho"),
            (RowKindChirho::ValueChirho, "lastChirho"),
        ]
    );
    for row_chirho in &rows_chirho {
        assert_eq!(
            row_chirho.level_chirho,
            LevelChirho::ParsedChirho,
            "{row_chirho:?}"
        );
        assert!(row_chirho.refusals_chirho.is_empty(), "{row_chirho:?}");
    }
    assert_eq!(named_chirho(&rows_chirho, "firstChirho").line_chirho, 3);
    assert_eq!(named_chirho(&rows_chirho, "lastChirho").line_chirho, 12);
}

/// A row is placed where the line markers before it say its text came from: the file and
/// line a person would open. A marker is no part of any declaration, also where it stands
/// in the middle of one.
// workflow: next-pipeline-chirho/sources-chirho/line-markers-chirho
#[test]
fn a_row_is_placed_by_the_line_markers_before_it_chirho() {
    let text_chirho = [
        "# 1 \"lib/SampleChirho.hs\"",
        "module SampleChirho where",
        "# 40 \"lib/SampleChirho.hs\"",
        "firstChirho :: Bool",
        "firstChirho = True &&",
        "# 7 \"include/thing.h\"",
        "  False",
        "otherChirho = False",
        "",
    ]
    .join("\n");
    let rows_chirho = rows_chirho(&text_chirho);
    let placed_chirho: Vec<(&str, Option<&str>, u64)> = rows_chirho
        .iter()
        .map(|row_chirho| {
            (
                row_chirho.declaration_chirho.as_str(),
                row_chirho.file_chirho.as_deref(),
                row_chirho.line_chirho,
            )
        })
        .collect();
    assert_eq!(
        placed_chirho,
        [
            ("module SampleChirho", Some("lib/SampleChirho.hs"), 1),
            ("firstChirho", Some("lib/SampleChirho.hs"), 40),
            ("otherChirho", Some("include/thing.h"), 8),
        ]
    );
    for row_chirho in &rows_chirho {
        assert_eq!(
            row_chirho.level_chirho,
            LevelChirho::ParsedChirho,
            "{row_chirho:?}"
        );
        assert!(row_chirho.refusals_chirho.is_empty(), "{row_chirho:?}");
    }
    // With no marker a row has the line of the text itself and names no file.
    let plain_chirho = self::rows_chirho("module SampleChirho where\n\nfirstChirho = True\n");
    let first_chirho = named_chirho(&plain_chirho, "firstChirho");
    assert_eq!(
        (
            first_chirho.file_chirho.as_deref(),
            first_chirho.line_chirho
        ),
        (None, 3)
    );
}

/// What the parser gives up on costs the declarations behind it nothing: they are rows of
/// their own, read as they stand. Eight sources of GHC's libraries were one unread row
/// each while a closing brace inside such a declaration ended the module for the parser.
#[test]
fn rows_are_read_behind_what_the_parser_gives_up_on_chirho() {
    let rows_chirho = rows_chirho(
        "module SampleChirho where\n\
         firstChirho :: forall {k} (a :: k). Proxy a\n\
         firstChirho = Proxy\n\
         lastChirho = True\n",
    );
    assert_eq!(
        named_chirho(&rows_chirho, "firstChirho").level_chirho,
        LevelChirho::UnreadChirho
    );
    let last_chirho = named_chirho(&rows_chirho, "lastChirho");
    assert_eq!(
        last_chirho.level_chirho,
        LevelChirho::ParsedChirho,
        "{rows_chirho:#?}"
    );
    assert!(last_chirho.refusals_chirho.is_empty(), "{last_chirho:?}");
}

/// What the reader refuses is the row's it stands in. What it refuses between declarations
/// is a row of its own, and the declarations around it are read.
#[test]
fn a_refusal_is_the_row_it_stands_in_chirho() {
    let rows_chirho = rows_chirho(
        "module SampleChirho where\n\
         import \"base\" Other (thing)\n\
         keptChirho :: Bool\n\
         keptChirho = True\n\
         {-# RULES \"sample\" keptChirho = True #-}\n\
         data BoxChirho = BoxChirho {-# UNPACK #-} !Bool\n\
         brokenChirho :: Bool\n\
         brokenChirho = let in in True\n\
         lastChirho = keptChirho\n",
    );
    let unread_chirho = |declaration_chirho: &str, within_chirho: &str| {
        let row_chirho = named_chirho(&rows_chirho, declaration_chirho);
        assert_eq!(
            row_chirho.level_chirho,
            LevelChirho::UnreadChirho,
            "{row_chirho:?}"
        );
        assert!(
            row_chirho
                .refusals_chirho
                .iter()
                .any(|refusal_chirho| refusal_chirho.contains(within_chirho)),
            "{row_chirho:?}"
        );
        row_chirho.kind_chirho
    };
    assert_eq!(
        unread_chirho("import \"base\" Other", "package"),
        RowKindChirho::ImportChirho
    );
    assert_eq!(
        unread_chirho("data BoxChirho", "UNPACK"),
        RowKindChirho::TypeChirho
    );
    assert_eq!(
        unread_chirho("brokenChirho", "recovered"),
        RowKindChirho::ValueChirho
    );
    assert_eq!(
        unread_chirho("{-# RULES \"sample\" keptChirho = True #-}", "RULES"),
        RowKindChirho::PragmaChirho
    );
    for declaration_chirho in ["module SampleChirho", "keptChirho", "lastChirho"] {
        let row_chirho = named_chirho(&rows_chirho, declaration_chirho);
        assert_eq!(
            row_chirho.level_chirho,
            LevelChirho::ParsedChirho,
            "{row_chirho:?}"
        );
        assert!(row_chirho.refusals_chirho.is_empty(), "{row_chirho:?}");
    }
    assert_eq!(rows_chirho.len(), 7, "{rows_chirho:#?}");
}

/// The parser leaves a declaration it gave up on in pieces, some of them whole-looking.
/// A piece is not a declaration: the row is the declaration, and it is unread.
#[test]
fn the_pieces_of_a_broken_declaration_are_one_unread_row_chirho() {
    let rows_chirho = rows_chirho(
        "module SampleChirho where\n\
         firstChirho = True\n\
         brokenChirho = let in in firstChirho\n\
         lastChirho = firstChirho\n",
    );
    let names_chirho: Vec<(&str, LevelChirho)> = rows_chirho
        .iter()
        .map(|row_chirho| {
            (
                row_chirho.declaration_chirho.as_str(),
                row_chirho.level_chirho,
            )
        })
        .collect();
    assert_eq!(
        names_chirho,
        [
            ("module SampleChirho", LevelChirho::ParsedChirho),
            ("firstChirho", LevelChirho::ParsedChirho),
            ("brokenChirho", LevelChirho::UnreadChirho),
            ("lastChirho", LevelChirho::ParsedChirho),
        ]
    );
}

/// A declaration runs to the next token at the column of the body. A header runs to its
/// `where` wherever its lines begin, braces hold their lines together, and a pragma that
/// does not start a line at the margin is part of the declaration before it.
#[test]
fn declarations_are_told_apart_by_layout_chirho() {
    let rows_chirho = rows_chirho(
        "module SampleChirho (\n    firstChirho,\n) where\n\
         data RecordChirho = RecordChirho {\nfieldChirho :: Bool\n}\n\
         firstChirho :: Bool\n\
         firstChirho = helperChirho\n  where\n    helperChirho = True\n    {-# RULES \"sample\" helperChirho = True #-}\n\
         lastChirho = firstChirho\n",
    );
    let names_chirho: Vec<(RowKindChirho, &str, LevelChirho)> = rows_chirho
        .iter()
        .map(|row_chirho| {
            (
                row_chirho.kind_chirho,
                row_chirho.declaration_chirho.as_str(),
                row_chirho.level_chirho,
            )
        })
        .collect();
    assert_eq!(
        names_chirho,
        [
            (
                RowKindChirho::HeaderChirho,
                "module SampleChirho",
                LevelChirho::ParsedChirho
            ),
            (
                RowKindChirho::TypeChirho,
                "data RecordChirho",
                LevelChirho::ParsedChirho
            ),
            (
                RowKindChirho::ValueChirho,
                "firstChirho",
                LevelChirho::UnreadChirho
            ),
            (
                RowKindChirho::ValueChirho,
                "lastChirho",
                LevelChirho::ParsedChirho
            ),
        ]
    );
    assert!(
        rows_chirho[2].refusals_chirho[0].contains("RULES"),
        "{:?}",
        rows_chirho[2]
    );

    // A body that does not begin at the first column has its own margin.
    let indented_chirho = self::rows_chirho(
        "module SampleChirho where\n  firstChirho = True\n  lastChirho =\n    firstChirho\n",
    );
    let names_chirho: Vec<&str> = indented_chirho
        .iter()
        .map(|row_chirho| row_chirho.declaration_chirho.as_str())
        .collect();
    assert_eq!(
        names_chirho,
        ["module SampleChirho", "firstChirho", "lastChirho"]
    );

    // A source of comments and nothing else has nothing to refuse.
    let empty_chirho = self::rows_chirho("-- nothing here\n");
    assert_eq!(empty_chirho.len(), 1);
    assert_eq!(empty_chirho[0].kind_chirho, RowKindChirho::SourceChirho);
    assert_eq!(empty_chirho[0].level_chirho, LevelChirho::ParsedChirho);
}

/// A refusal that ends the reading leaves one row for the source and no row read.
#[test]
fn a_reading_that_ends_leaves_one_unread_row_chirho() {
    let rows_chirho =
        rows_chirho("module SampleChirho where\nfineChirho = True\nopenChirho = (True\n");
    assert_eq!(rows_chirho.len(), 1, "{rows_chirho:#?}");
    assert_eq!(rows_chirho[0].kind_chirho, RowKindChirho::SourceChirho);
    assert_eq!(rows_chirho[0].level_chirho, LevelChirho::UnreadChirho);
    assert_eq!(rows_chirho[0].refusals_chirho.len(), 1);
}

/// Name resolution takes a module whole: beside an unread row, the read rows wait for what
/// that row is refused, and none of them is renamed.
#[test]
fn read_rows_wait_for_the_unread_rows_of_their_source_chirho() {
    let text_chirho = "module SampleChirho where\n\
                       keptChirho = True\n\
                       {-# RULES \"sample\" keptChirho = True #-}\n";
    let report_chirho = report_chirho(text_chirho);
    let mut placed_chirho =
        syntax_chirho::rows_chirho(sample_chirho("ghc-internal", text_chirho), &report_chirho);
    rename_chirho::rename_chirho(
        "ghc-internal",
        report_chirho.read_chirho,
        &mut placed_chirho,
    );
    let rows_chirho: Vec<RowChirho> = placed_chirho
        .into_iter()
        .map(|placed_chirho| placed_chirho.row_chirho)
        .collect();
    let kept_chirho = named_chirho(&rows_chirho, "keptChirho");
    assert_eq!(kept_chirho.level_chirho, LevelChirho::ParsedChirho);
    assert!(kept_chirho.refusals_chirho.is_empty());
    assert_eq!(kept_chirho.waits_on_chirho.len(), 1);
    let refused_chirho = rows_chirho
        .iter()
        .find(|row_chirho| row_chirho.kind_chirho == RowKindChirho::PragmaChirho)
        .expect("the pragma's row");
    assert_eq!(refused_chirho.refusals_chirho, kept_chirho.waits_on_chirho);
    assert!(refused_chirho.waits_on_chirho.is_empty());
}

/// A primitive is `typed` only when the checker built its type. With room for all of them
/// every one is; with room for almost nothing none is, and each says what the checker said.
#[test]
fn a_primitive_is_typed_only_by_a_passed_check_chirho() {
    let checked_chirho =
        primitives_chirho::rows_chirho("ghc-internal", primitives_chirho::ARENA_CEILING_CHIRHO);
    assert!(
        checked_chirho
            .iter()
            .all(|row_chirho| row_chirho.level_chirho == LevelChirho::TypedChirho),
        "the checker has room for every primitive"
    );
    let starved_chirho = primitives_chirho::rows_chirho("ghc-internal", 4);
    assert_eq!(starved_chirho.len(), checked_chirho.len());
    for row_chirho in &starved_chirho {
        assert_eq!(
            row_chirho.level_chirho,
            LevelChirho::RenamedChirho,
            "{row_chirho:?}"
        );
        assert!(
            row_chirho.refusals_chirho[0].contains("not checked"),
            "{row_chirho:?}"
        );
    }
}

/// A row of a source hsc2hs wrote in typing mode stops at `typed` and says why.
#[test]
fn a_typing_mode_source_is_credited_no_further_than_typed_chirho() {
    let text_chirho = "module SampleChirho where\naChirho = True\nbChirho = True\ncChirho = True\n";
    let mut placed_chirho = syntax_chirho::rows_chirho(
        sample_chirho("sample", text_chirho),
        &report_chirho(text_chirho),
    );
    let reached_chirho = [
        LevelChirho::ParsedChirho,
        LevelChirho::RenamedChirho,
        LevelChirho::TypedChirho,
        LevelChirho::CodedChirho,
    ];
    assert_eq!(placed_chirho.len(), reached_chirho.len());
    for (placed_chirho, level_chirho) in placed_chirho.iter_mut().zip(reached_chirho) {
        placed_chirho.row_chirho.level_chirho = level_chirho;
    }
    rename_chirho::cap_typing_mode_chirho(&mut placed_chirho);
    let after_chirho: Vec<(LevelChirho, usize)> = placed_chirho
        .iter()
        .map(|placed_chirho| {
            (
                placed_chirho.row_chirho.level_chirho,
                placed_chirho.row_chirho.refusals_chirho.len(),
            )
        })
        .collect();
    assert_eq!(
        after_chirho,
        [
            (LevelChirho::ParsedChirho, 0),
            (LevelChirho::RenamedChirho, 0),
            (LevelChirho::TypedChirho, 1),
            (LevelChirho::TypedChirho, 1),
        ]
    );
}

/// The strict entry gives the first refusal of the reading that collects them all.
#[test]
fn the_strict_reading_stops_at_the_first_refusal_chirho() {
    for text_chirho in [
        "module SampleChirho where\nkeptChirho = True\n{-# RULES \"sample\" keptChirho = True #-}\nopenChirho = (True\n",
        "module SampleChirho where\nimport \"base\" Other\nbrokenChirho = case of\n",
        "module SampleChirho where\nbrokenChirho = case of\n{-# LANGUAGE CPP #-}\n",
        "{-# LANGUAGE , #-}\nmodule SampleChirho where\n",
        "module SampleChirho where\ntextChirho = \"\\xD800\"\n",
    ] {
        let collected_chirho = read_source_chirho(
            text_chirho,
            FileIdChirho::SYNTHETIC_CHIRHO,
            ReadOptionsChirho {
                permitted_pragmas_chirho: &BTreeSet::new(),
                compiler_source_chirho: false,
                header_language_chirho: None,
                tolerant_chirho: true,
            },
        );
        let first_chirho = collected_chirho.faults_chirho.first().expect(text_chirho);
        let strict_chirho = parse_with_permitted_pragmas_chirho(
            text_chirho,
            FileIdChirho::SYNTHETIC_CHIRHO,
            &BTreeSet::new(),
            false,
        )
        .err()
        .expect(text_chirho);
        assert_eq!(
            (strict_chirho.kind_chirho, strict_chirho.message_chirho),
            (
                first_chirho.kind_chirho,
                first_chirho.message_chirho.clone()
            ),
            "{text_chirho}"
        );
    }
}

/// Every source of the three packages is in the ladder, no row is held back without a
/// reason, and what is not Haskell yet is not counted as read.
#[test]
fn the_ladder_accounts_for_every_source_chirho() {
    let ladder_chirho = &*LADDER_CHIRHO;
    let rows_chirho = &ladder_chirho.rows_chirho;
    for row_chirho in rows_chirho {
        assert!(
            row_chirho.level_chirho == LevelChirho::CodedChirho
                || !row_chirho.refusals_chirho.is_empty()
                || !row_chirho.waits_on_chirho.is_empty(),
            "held back without a reason: {row_chirho:?}"
        );
        assert!(
            row_chirho.level_chirho != LevelChirho::UnreadChirho
                || !row_chirho.refusals_chirho.is_empty(),
            "unread without a refusal of its own: {row_chirho:?}"
        );
    }
    let in_ladder_chirho: BTreeSet<(&str, &str)> = rows_chirho
        .iter()
        .map(|row_chirho| (row_chirho.package_chirho, row_chirho.module_chirho.as_str()))
        .collect();
    let mut sources_chirho = 0;
    for package_chirho in BootPackageChirho::ALL_CHIRHO {
        let library_chirho = BootLibraryChirho::plan_chirho(
            package_chirho,
            &TARGET_CHIRHO,
            TARGET_CHIRHO.platform_chirho,
        )
        .expect("a plan");
        for module_chirho in library_chirho.modules_chirho() {
            sources_chirho += 1;
            assert!(
                in_ladder_chirho.contains(&(package_chirho.name_chirho(), module_chirho)),
                "{module_chirho} has no row"
            );
            let of_module_chirho: Vec<&RowChirho> = rows_chirho
                .iter()
                .filter(|row_chirho| {
                    row_chirho.package_chirho == package_chirho.name_chirho()
                        && row_chirho.module_chirho == module_chirho
                })
                .collect();
            let hsc_chirho = library_chirho
                .module_source_chirho(module_chirho)
                .is_some_and(|source_chirho| {
                    source_chirho.kind_chirho == SourceKindChirho::HscChirho
                });
            if hsc_chirho {
                // What hsc2hs wrote in typing mode has placeholders for its constants.
                assert!(
                    of_module_chirho
                        .iter()
                        .all(|row_chirho| row_chirho.level_chirho <= LevelChirho::TypedChirho),
                    "{module_chirho}"
                );
            }
            if library_chirho.boot_source_chirho(module_chirho).is_some() {
                sources_chirho += 1;
                let boot_chirho = format!("{module_chirho}[boot]");
                assert!(
                    in_ladder_chirho
                        .contains(&(package_chirho.name_chirho(), boot_chirho.as_str())),
                    "{boot_chirho} has no row"
                );
            }
        }
    }
    assert_eq!(in_ladder_chirho.len(), sources_chirho);

    // Each primitive is a row of its module, and none is credited with code.
    let primitives_chirho: Vec<&RowChirho> = rows_chirho
        .iter()
        .filter(|row_chirho| row_chirho.kind_chirho == RowKindChirho::PrimitiveChirho)
        .collect();
    assert_eq!(
        primitives_chirho.len(),
        crate::next_chirho::generated_chirho::exports_chirho().count()
    );
    assert!(primitives_chirho.iter().all(|row_chirho| {
        row_chirho.level_chirho <= LevelChirho::TypedChirho
            && row_chirho.module_chirho == crate::next_chirho::generated_chirho::PRIM_MODULE_CHIRHO
    }));

    // The three texts agree with the rows.
    assert_eq!(
        ladder_chirho.table_chirho().lines().count(),
        rows_chirho.len() + 1
    );
    assert_eq!(
        ladder_chirho.modules_chirho().lines().count(),
        sources_chirho + 1
    );
    let blockers_chirho = ladder_chirho.blockers_chirho();
    assert_eq!(
        blockers_chirho
            .iter()
            .map(|blocker_chirho| blocker_chirho.own_chirho)
            .sum::<usize>(),
        rows_chirho
            .iter()
            .map(|row_chirho| row_chirho.refusals_chirho.len())
            .sum::<usize>()
    );
    assert!(
        blockers_chirho.windows(2).all(|pair_chirho| {
            pair_chirho[0].own_chirho + pair_chirho[0].waiting_chirho
                >= pair_chirho[1].own_chirho + pair_chirho[1].waiting_chirho
        }),
        "the refusal that holds the most rows comes first"
    );
    assert!(
        ladder_chirho
            .summary_chirho()
            .contains(TARGET_CHIRHO.name_chirho)
    );
}

/// The totals and the counts of every module that are kept beside the workflow are what
/// the ladder measures now, so that a change that moves a declaration shows as a
/// difference in those two files.
#[test]
fn the_kept_measurement_is_current_chirho() {
    for (file_chirho, measured_chirho) in [
        (SUMMARY_FILE_CHIRHO, LADDER_CHIRHO.summary_chirho()),
        (MODULES_FILE_CHIRHO, LADDER_CHIRHO.modules_chirho()),
    ] {
        let path_chirho = format!("{KEPT_CHIRHO}/{file_chirho}");
        let kept_chirho = std::fs::read_to_string(&path_chirho).expect(&path_chirho);
        assert!(
            kept_chirho == measured_chirho,
            "{file_chirho} is not what the ladder measures now. Refresh it with \
             `haskelujah library-ladder-chirho {KEPT_CHIRHO}` and commit the difference."
        );
    }
}
