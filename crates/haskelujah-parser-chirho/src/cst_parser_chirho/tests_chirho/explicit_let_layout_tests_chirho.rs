// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! `let { .. } in e` inside an implicit block. The braces close the let's own block, so the `in`
//! after them closes nothing: the class body, `where` block, `do` block or alternative around the
//! expression stays open. Haskell 2010 section 10.3 closes an implicit block at a token only where
//! that token would otherwise be a parse error, and `in` after `let { .. }` is not one. Before
//! this, such an `in` closed every enclosing implicit block down to the module's, the parser
//! recovered with an error node, and the next pipeline reported valid source as invalid.

use haskelujah_span_chirho::FileIdChirho;

use super::ParserChirho;
use crate::layout_chirho::apply_layout_chirho;
use crate::lexer_chirho::{LexerChirho, RawTokenKindChirho};
use crate::pragma_chirho::classify_contextual_keywords_chirho;

/// Modules GHC 9.14.1 accepts, each with a braced `let` inside an implicit block, and how many
/// implicit blocks close directly before each of its `in`s.
const BRACED_LETS_CHIRHO: [(&str, &[usize]); 8] = [
    (
        "class C f where\n  m :: a -> f a -> Integer\n  m x _ = let { y = x } in 0\n  n :: f a -> Integer\n",
        &[0],
    ),
    (
        "class C f where\n  m :: a -> f a -> Integer\n  n :: f a -> Integer\ninstance C [] where\n  m x _ = let { y = x; z = y } in 0\n  n _ = 1\n",
        &[0],
    ),
    ("f x = r\n  where\n    r = let { y = x } in y\n    s = r\n", &[0]),
    ("f x = do\n  y <- let { z = x } in z\n  y\n", &[0]),
    (
        "f x = case x of\n  Just y -> let { z = y } in z\n  Nothing -> 0\n",
        &[0],
    ),
    // The outer layout let closes at its own `in`.
    ("f x = let a = let { b = x } in b in a\n", &[0, 1]),
    // A braced let earlier changes nothing for a layout let after it: its `in` closes it, and
    // the alternatives block inside it.
    ("f x = let { a = x } in let b = a in b\n", &[0, 1]),
    (
        "f x = let { a = x } in let d = case a of y -> y in d\n",
        &[0, 2],
    ),
];

/// A brace that is not a let's leaves the rule alone: each `in` here still closes the layout
/// `let`. GHC 9.14.1 accepts all three.
const OTHER_BRACES_CHIRHO: [&str; 3] = [
    "data R = R { fld :: Integer }\nf r = let a = r { fld = 1 } in a\ng = f\n",
    "f x = let a = do { x } in a\n",
    "f x = let a = case x of { y -> y } in a\n",
];

fn laid_out_kinds_chirho(source_chirho: &str) -> Vec<RawTokenKindChirho> {
    let file_chirho = FileIdChirho::SYNTHETIC_CHIRHO;
    let mut raw_chirho = LexerChirho::new_chirho(source_chirho, file_chirho).lex_all_chirho();
    classify_contextual_keywords_chirho(source_chirho, &mut raw_chirho);
    apply_layout_chirho(source_chirho, raw_chirho, file_chirho)
        .iter()
        .map(|token_chirho| token_chirho.kind_chirho)
        .filter(|kind_chirho| !kind_chirho.is_trivia_chirho())
        .collect()
}

/// How many implicit blocks close directly before each `in`.
fn closed_before_each_in_chirho(source_chirho: &str) -> Vec<usize> {
    let kinds_chirho = laid_out_kinds_chirho(source_chirho);
    kinds_chirho
        .iter()
        .enumerate()
        .filter(|(_, kind_chirho)| **kind_chirho == RawTokenKindChirho::InChirho)
        .map(|(index_chirho, _)| {
            kinds_chirho[..index_chirho]
                .iter()
                .rev()
                .take_while(|before_chirho| {
                    **before_chirho == RawTokenKindChirho::VirtualRightBraceChirho
                })
                .count()
        })
        .collect()
}

fn parses_cleanly_chirho(source_chirho: &str) -> bool {
    let tree_chirho = format!(
        "{:?}",
        ParserChirho::new_chirho(source_chirho, FileIdChirho::SYNTHETIC_CHIRHO).parse_chirho()
    );
    !tree_chirho.contains("ErrorNodeChirho")
}

#[test]
fn in_after_a_braced_let_leaves_the_enclosing_block_open_chirho() {
    for (source_chirho, closed_chirho) in BRACED_LETS_CHIRHO {
        assert_eq!(
            closed_before_each_in_chirho(source_chirho),
            closed_chirho,
            "{source_chirho:?}"
        );
        assert!(parses_cleanly_chirho(source_chirho), "{source_chirho:?}");
    }
}

#[test]
fn in_after_another_brace_still_closes_its_layout_let_chirho() {
    for source_chirho in OTHER_BRACES_CHIRHO {
        assert_eq!(
            closed_before_each_in_chirho(source_chirho),
            [1],
            "{source_chirho:?}"
        );
        assert!(parses_cleanly_chirho(source_chirho), "{source_chirho:?}");
    }
}
