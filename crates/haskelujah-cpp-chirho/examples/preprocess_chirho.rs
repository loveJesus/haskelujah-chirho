// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Preprocesses one file from the command line, with the options of `clang -E` that GHC
//! passes. It exists so that this crate's output can be put beside clang's and GHC's for
//! real sources (`reference-chirho/compare_ghc_chirho.py` does that for GHC's libraries):
//!
//! ```text
//! preprocess_chirho [-I<dir>]... [-D<name>[=<value>]]... [-U<name>]... [-include <file>]...
//!                   [-o <output>] <input>
//! ```
//!
//! Relative paths are taken from the current directory, as clang takes them. The output
//! goes to standard output unless `-o` names a file. Any other option is an error.
//! workflow: next-pipeline-chirho/preprocessor-chirho

use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

use haskelujah_cpp::{
    CLANG_PREDEFINES_CHIRHO, ConfigChirho, DiskReaderChirho, SearchPathChirho, preprocess_chirho,
};

#[derive(Default)]
struct CommandChirho {
    include_directories_chirho: Vec<String>,
    defines_chirho: Vec<(String, String)>,
    forced_includes_chirho: Vec<String>,
    output_chirho: Option<String>,
    input_chirho: Option<String>,
}

fn parse_chirho(mut words_chirho: impl Iterator<Item = String>) -> Result<CommandChirho, String> {
    let mut command_chirho = CommandChirho {
        defines_chirho: CLANG_PREDEFINES_CHIRHO
            .iter()
            .map(|(name_chirho, value_chirho)| {
                ((*name_chirho).to_owned(), (*value_chirho).to_owned())
            })
            .collect(),
        ..CommandChirho::default()
    };
    while let Some(word_chirho) = words_chirho.next() {
        if word_chirho == "-include" {
            let file_chirho = words_chirho.next().ok_or("-include needs a file name")?;
            command_chirho.forced_includes_chirho.push(file_chirho);
        } else if word_chirho == "-o" {
            let file_chirho = words_chirho.next().ok_or("-o needs a file name")?;
            command_chirho.output_chirho = Some(file_chirho);
        } else if let Some(directory_chirho) = word_chirho.strip_prefix("-I") {
            command_chirho
                .include_directories_chirho
                .push(directory_chirho.to_owned());
        } else if let Some(define_chirho) = word_chirho.strip_prefix("-D") {
            let (name_chirho, value_chirho) = define_chirho
                .split_once('=')
                .unwrap_or((define_chirho, "1"));
            command_chirho
                .defines_chirho
                .push((name_chirho.to_owned(), value_chirho.to_owned()));
        } else if let Some(name_chirho) = word_chirho.strip_prefix("-U") {
            // What matters once the main file begins is whether the name is defined.
            command_chirho
                .defines_chirho
                .retain(|(defined_chirho, _)| defined_chirho != name_chirho);
        } else if word_chirho.starts_with('-') {
            return Err(format!("the option {word_chirho} is not understood"));
        } else if command_chirho.input_chirho.replace(word_chirho).is_some() {
            return Err("more than one input file".to_owned());
        }
    }
    Ok(command_chirho)
}

fn run_chirho() -> Result<(), String> {
    let command_chirho = parse_chirho(env::args().skip(1))?;
    let input_chirho = command_chirho.input_chirho.ok_or("no input file")?;
    let text_chirho = fs::read_to_string(&input_chirho)
        .map_err(|error_chirho| format!("{input_chirho}: {error_chirho}"))?;
    let include_directories_chirho: Vec<&str> = command_chirho
        .include_directories_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let defines_chirho: Vec<(&str, &str)> = command_chirho
        .defines_chirho
        .iter()
        .map(|(name_chirho, value_chirho)| (name_chirho.as_str(), value_chirho.as_str()))
        .collect();
    let forced_includes_chirho: Vec<&str> = command_chirho
        .forced_includes_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let reader_chirho = DiskReaderChirho {
        root_chirho: PathBuf::from("."),
    };
    let search_chirho = SearchPathChirho {
        include_directories_chirho: &include_directories_chirho,
        reader_chirho: &reader_chirho,
    };
    let config_chirho = ConfigChirho {
        defines_chirho: &defines_chirho,
        forced_includes_chirho: &forced_includes_chirho,
        resolver_chirho: &search_chirho,
    };
    let output_chirho = preprocess_chirho(&input_chirho, &text_chirho, &config_chirho)
        .map_err(|error_chirho| error_chirho.to_string())?;
    match command_chirho.output_chirho {
        Some(path_chirho) => fs::write(&path_chirho, output_chirho)
            .map_err(|error_chirho| format!("{path_chirho}: {error_chirho}")),
        None => {
            print!("{output_chirho}");
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run_chirho() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message_chirho) => {
            eprintln!("preprocess_chirho: {message_chirho}");
            ExitCode::FAILURE
        }
    }
}
