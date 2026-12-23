// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The solver beside GHC's: both run the cases of `reference-chirho/solver-chirho` and say what
//! became of them, in the same words.
//! workflow: next-pipeline-chirho/front-end-chirho/constraint-solver-chirho

mod data_chirho;
mod declare_chirho;
mod elaborate_chirho;
mod read_chirho;
mod run_chirho;
mod show_chirho;

use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// A file of `reference-chirho/solver-chirho`.
macro_rules! reference_chirho {
    ($path_chirho:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reference-chirho/solver-chirho/",
            $path_chirho
        ))
    };
}

/// What all cases need: imports and flags.
const COMMON_CHIRHO: &str = reference_chirho!("common-chirho.txt");
const DECLARATIONS_CHIRHO: &str = reference_chirho!("DeclsChirho.hs");
/// The cases, and GHC's answers to them.
const TOPICS_CHIRHO: [(&str, &str); 4] = [
    (
        reference_chirho!("cases-chirho/classes-chirho.txt"),
        reference_chirho!("answers-chirho/classes-chirho.txt"),
    ),
    (
        reference_chirho!("cases-chirho/equalities-chirho.txt"),
        reference_chirho!("answers-chirho/equalities-chirho.txt"),
    ),
    (
        reference_chirho!("cases-chirho/representations-chirho.txt"),
        reference_chirho!("answers-chirho/representations-chirho.txt"),
    ),
    (
        reference_chirho!("cases-chirho/types-chirho.txt"),
        reference_chirho!("answers-chirho/types-chirho.txt"),
    ),
];

/// The cases of a file by title.
fn sections_chirho(source_chirho: &str) -> Vec<(&str, Vec<&str>)> {
    let mut sections_chirho = Vec::new();
    for line_chirho in source_chirho.lines() {
        if let Some(title_chirho) = line_chirho.strip_prefix("# ") {
            sections_chirho.push((title_chirho, Vec::new()));
        } else if let Some((_, lines_chirho)) = sections_chirho.last_mut()
            && !line_chirho.is_empty()
        {
            lines_chirho.push(line_chirho);
        }
    }
    sections_chirho
}

#[test]
fn the_solver_answers_as_ghc_does_chirho() {
    let common_chirho = read_chirho::FileChirho::read_chirho(COMMON_CHIRHO);
    let world_chirho =
        declare_chirho::WorldChirho::new_chirho(&common_chirho.imports_chirho, DECLARATIONS_CHIRHO);
    let mut pairs_chirho = Vec::new();
    for (cases_chirho, answers_chirho) in TOPICS_CHIRHO {
        let cases_chirho = read_chirho::FileChirho::read_chirho(cases_chirho).cases_chirho;
        let answers_chirho = sections_chirho(answers_chirho);
        assert_eq!(
            cases_chirho.len(),
            answers_chirho.len(),
            "the answers are for other cases"
        );
        pairs_chirho.extend(cases_chirho.into_iter().zip(answers_chirho));
    }
    assert!(!pairs_chirho.is_empty(), "there are no cases");
    let wanted_chirho = std::env::var("SOLVER_CASE_CHIRHO").ok();
    let mut report_chirho = String::new();
    let mut wrong_chirho = 0;
    for (case_chirho, (title_chirho, answer_chirho)) in &pairs_chirho {
        assert_eq!(case_chirho.title_chirho, *title_chirho);
        if wanted_chirho
            .as_deref()
            .is_some_and(|part_chirho| !title_chirho.contains(part_chirho))
        {
            continue;
        }
        // One case that panics is to be told like the others.
        let ours_chirho = catch_unwind(AssertUnwindSafe(|| {
            run_chirho::run_chirho(&world_chirho, &common_chirho.always_chirho, case_chirho)
        }))
        .unwrap_or_else(|panic_chirho| {
            let text_chirho = panic_chirho
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic_chirho.downcast_ref::<&str>().copied());
            vec![format!("panic: {}", text_chirho.unwrap_or("?"))]
        });
        if ours_chirho != *answer_chirho {
            wrong_chirho += 1;
            writeln!(report_chirho, "\n# {title_chirho}").unwrap();
            for line_chirho in answer_chirho {
                writeln!(report_chirho, "  GHC   {line_chirho}").unwrap();
            }
            for line_chirho in &ours_chirho {
                writeln!(report_chirho, "  ours  {line_chirho}").unwrap();
            }
        }
    }
    assert!(
        wrong_chirho == 0,
        "{wrong_chirho} cases differ{report_chirho}"
    );
}
