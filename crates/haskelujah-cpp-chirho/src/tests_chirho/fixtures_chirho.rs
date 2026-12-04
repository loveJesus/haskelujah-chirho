// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Every `NAME.in` under `fixtures-chirho/` at the crate root is preprocessed and compared
//! byte for byte with `NAME.expected`, which `fixtures-chirho/regenerate_chirho.py` wrote
//! from clang's output for the same file and the same command line.
//!
//! Set `HASKELUJAH_CPP_ACTUAL_DIR_CHIRHO` to a directory to get this crate's output for
//! each differing fixture written there, for a side by side look with the expected file.
//! workflow: next-pipeline-chirho/preprocessor-chirho

use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    CLANG_PREDEFINES_CHIRHO, ConfigChirho, DiskReaderChirho, SearchPathChirho, preprocess_chirho,
};

/// The command line of one fixture: clang's own definitions, the fixed `-I.`, and the
/// words of its `NAME.args` file when there is one.
struct ArgumentsChirho {
    defines_chirho: Vec<(String, String)>,
    forced_includes_chirho: Vec<String>,
    include_directories_chirho: Vec<String>,
}

fn arguments_chirho(path_chirho: &Path) -> ArgumentsChirho {
    let mut arguments_chirho = ArgumentsChirho {
        defines_chirho: CLANG_PREDEFINES_CHIRHO
            .iter()
            .map(|(name_chirho, value_chirho)| {
                ((*name_chirho).to_owned(), (*value_chirho).to_owned())
            })
            .collect(),
        forced_includes_chirho: Vec::new(),
        include_directories_chirho: vec![".".to_owned()],
    };
    if !path_chirho.exists() {
        return arguments_chirho;
    }
    let text_chirho = fs::read_to_string(path_chirho).expect("a fixture's .args file is readable");
    let mut words_chirho = text_chirho
        .lines()
        .filter(|word_chirho| !word_chirho.is_empty());
    while let Some(word_chirho) = words_chirho.next() {
        if let Some(define_chirho) = word_chirho.strip_prefix("-D") {
            let (name_chirho, value_chirho) = define_chirho
                .split_once('=')
                .unwrap_or((define_chirho, "1"));
            arguments_chirho
                .defines_chirho
                .push((name_chirho.to_owned(), value_chirho.to_owned()));
        } else if let Some(directory_chirho) = word_chirho.strip_prefix("-I") {
            arguments_chirho
                .include_directories_chirho
                .push(directory_chirho.to_owned());
        } else if word_chirho == "-include" {
            let file_chirho = words_chirho
                .next()
                .expect("-include is followed by a file name");
            arguments_chirho
                .forced_includes_chirho
                .push(file_chirho.to_owned());
        } else {
            panic!(
                "{}: the word {word_chirho:?} is not understood",
                path_chirho.display()
            );
        }
    }
    arguments_chirho
}

/// Runs one fixture and returns what follows the first line marker of the output.
fn run_chirho(input_chirho: &Path) -> Result<String, String> {
    let main_name_chirho = input_chirho
        .file_name()
        .and_then(|name_chirho| name_chirho.to_str())
        .expect("a fixture has a UTF-8 file name");
    let text_chirho = fs::read_to_string(input_chirho).expect("a fixture input is readable UTF-8");
    let arguments_chirho = arguments_chirho(&input_chirho.with_extension("args"));
    // clang ran inside the fixture's directory when the expected output was written.
    let reader_chirho = DiskReaderChirho {
        root_chirho: input_chirho
            .parent()
            .expect("a fixture has a directory")
            .to_owned(),
    };
    let include_directories_chirho: Vec<&str> = arguments_chirho
        .include_directories_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let search_chirho = SearchPathChirho {
        include_directories_chirho: &include_directories_chirho,
        reader_chirho: &reader_chirho,
    };
    let defines_chirho: Vec<(&str, &str)> = arguments_chirho
        .defines_chirho
        .iter()
        .map(|(name_chirho, value_chirho)| (name_chirho.as_str(), value_chirho.as_str()))
        .collect();
    let forced_includes_chirho: Vec<&str> = arguments_chirho
        .forced_includes_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let config_chirho = ConfigChirho {
        defines_chirho: &defines_chirho,
        forced_includes_chirho: &forced_includes_chirho,
        resolver_chirho: &search_chirho,
    };
    let output_chirho = preprocess_chirho(main_name_chirho, &text_chirho, &config_chirho)
        .map_err(|error_chirho| format!("failed with {error_chirho}"))?;
    let marker_chirho = format!("# 1 \"{main_name_chirho}\"\n");
    output_chirho
        .strip_prefix(&marker_chirho)
        .map(str::to_owned)
        .ok_or_else(|| "the output does not start with the line marker of the main file".to_owned())
}

/// The first line where two texts differ, shown with both versions.
fn first_difference_chirho(actual_chirho: &str, expected_chirho: &str) -> String {
    let mut actual_lines_chirho = actual_chirho.split('\n');
    let mut expected_lines_chirho = expected_chirho.split('\n');
    let mut line_chirho = 1;
    loop {
        let (actual_line_chirho, expected_line_chirho) =
            (actual_lines_chirho.next(), expected_lines_chirho.next());
        if actual_line_chirho != expected_line_chirho || actual_line_chirho.is_none() {
            return format!(
                "line {line_chirho} of the output\n  clang: {expected_line_chirho:?}\n  ours:  {actual_line_chirho:?}"
            );
        }
        line_chirho += 1;
    }
}

fn fixture_inputs_chirho(root_chirho: &Path) -> Vec<PathBuf> {
    let mut inputs_chirho = Vec::new();
    for entry_chirho in fs::read_dir(root_chirho).expect("the fixtures directory exists") {
        let directory_chirho = entry_chirho.expect("a directory entry").path();
        if !directory_chirho.is_dir() {
            continue;
        }
        for file_chirho in fs::read_dir(&directory_chirho).expect("a fixture directory is readable")
        {
            let path_chirho = file_chirho.expect("a directory entry").path();
            if path_chirho
                .extension()
                .is_some_and(|extension_chirho| extension_chirho == "in")
            {
                inputs_chirho.push(path_chirho);
            }
        }
    }
    inputs_chirho.sort();
    inputs_chirho
}

#[test]
fn fixtures_match_clang_chirho() {
    let root_chirho = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures-chirho");
    let inputs_chirho = fixture_inputs_chirho(&root_chirho);
    assert!(
        !inputs_chirho.is_empty(),
        "no fixtures under {}",
        root_chirho.display()
    );
    let actual_directory_chirho =
        std::env::var_os("HASKELUJAH_CPP_ACTUAL_DIR_CHIRHO").map(PathBuf::from);
    let mut failures_chirho = Vec::new();
    for input_chirho in &inputs_chirho {
        let label_chirho = input_chirho
            .strip_prefix(&root_chirho)
            .expect("a fixture is under the fixtures directory")
            .display()
            .to_string();
        let expected_chirho = fs::read_to_string(input_chirho.with_extension("expected"))
            .expect("a fixture has an expected output; run fixtures-chirho/regenerate_chirho.py");
        match run_chirho(input_chirho) {
            Err(problem_chirho) => {
                failures_chirho.push(format!("{label_chirho}: {problem_chirho}"))
            }
            Ok(actual_chirho) if actual_chirho == expected_chirho => {}
            Ok(actual_chirho) => {
                if let Some(directory_chirho) = &actual_directory_chirho {
                    let name_chirho = label_chirho.replace('/', "__").replace(".in", ".actual");
                    fs::write(directory_chirho.join(name_chirho), &actual_chirho)
                        .expect("the directory for actual outputs is writable");
                }
                failures_chirho.push(format!(
                    "{label_chirho}: {}",
                    first_difference_chirho(&actual_chirho, &expected_chirho)
                ));
            }
        }
    }
    assert!(
        failures_chirho.is_empty(),
        "{} of {} fixtures differ from clang:\n{}",
        failures_chirho.len(),
        inputs_chirho.len(),
        failures_chirho.join("\n")
    );
}
