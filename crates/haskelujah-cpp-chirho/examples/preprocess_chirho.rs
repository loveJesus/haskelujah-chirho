// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Preprocesses one Haskell source from the command line the way GHC 9.14.1 does on 64-bit
//! ARM macOS, with every file read from disk. It exists so that this crate's output can be
//! put beside `ghc -E` for real sources; the boot library crate's
//! `reference-chirho/compare_ghc_chirho.py` does that for GHC's own libraries.
//!
//! ```text
//! preprocess_chirho --ghc-version-header <file> [--package <name>-<version>]...
//!                   [--package-macros-name <name>] [--write-package-macros <file>]
//!                   [--ignore-asserts] [-I<dir>]... [-optP<word>]... [-o <output>] <input>
//! ```
//!
//! The words stand for what GHC takes from its own flags and package database:
//! `--ghc-version-header` is the `ghcversion.h` of its `rts` package, each `--package` is
//! an exposed package, `-I` is an include directory GHC passes, and `-optP` hands a word
//! to the preprocessor as GHC's flag of that name does. `--package-macros-name` is the
//! name the generated file of package macros gets in line markers, and
//! `--write-package-macros` saves that file's text. `--ignore-asserts` stands for GHC's
//! `-fignore-asserts`, which `-O` turns on. Relative paths are taken from the current
//! directory. The output goes to standard output unless `-o` names a file.
//! workflow: next-pipeline-chirho/sources-chirho/preprocessor-chirho

use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

use haskelujah_cpp::{
    DiskReaderChirho, GhcCppChirho, GhcPlatformChirho, LimitsChirho, PackageVersionChirho,
    ghc_preprocess_chirho, package_version_macros_chirho,
};

struct CommandChirho {
    ghc_version_header_chirho: Option<String>,
    /// Name and version numbers of each exposed package.
    packages_chirho: Vec<(String, Vec<u32>)>,
    package_macros_name_chirho: String,
    write_package_macros_chirho: Option<String>,
    ignore_asserts_chirho: bool,
    include_directories_chirho: Vec<String>,
    user_options_chirho: Vec<String>,
    output_chirho: Option<String>,
    input_chirho: Option<String>,
}

/// `name-1.2.3` as a name and its version numbers.
fn package_chirho(word_chirho: &str) -> Result<(String, Vec<u32>), String> {
    let problem_chirho = || format!("{word_chirho} is not a package name, a dash and a version");
    let (name_chirho, version_chirho) = word_chirho.rsplit_once('-').ok_or_else(problem_chirho)?;
    let numbers_chirho = version_chirho
        .split('.')
        .map(str::parse)
        .collect::<Result<Vec<u32>, _>>()
        .map_err(|_| problem_chirho())?;
    if name_chirho.is_empty() {
        return Err(problem_chirho());
    }
    Ok((name_chirho.to_owned(), numbers_chirho))
}

fn parse_chirho(mut words_chirho: impl Iterator<Item = String>) -> Result<CommandChirho, String> {
    let mut command_chirho = CommandChirho {
        ghc_version_header_chirho: None,
        packages_chirho: Vec::new(),
        package_macros_name_chirho: "<package version macros>".to_owned(),
        write_package_macros_chirho: None,
        ignore_asserts_chirho: false,
        include_directories_chirho: Vec::new(),
        user_options_chirho: Vec::new(),
        output_chirho: None,
        input_chirho: None,
    };
    while let Some(word_chirho) = words_chirho.next() {
        let mut value_chirho = || {
            words_chirho
                .next()
                .ok_or_else(|| format!("{word_chirho} needs a value"))
        };
        match word_chirho.as_str() {
            "--ghc-version-header" => {
                command_chirho.ghc_version_header_chirho = Some(value_chirho()?);
            }
            "--package" => {
                command_chirho
                    .packages_chirho
                    .push(package_chirho(&value_chirho()?)?);
            }
            "--package-macros-name" => {
                command_chirho.package_macros_name_chirho = value_chirho()?;
            }
            "--write-package-macros" => {
                command_chirho.write_package_macros_chirho = Some(value_chirho()?);
            }
            "--ignore-asserts" => command_chirho.ignore_asserts_chirho = true,
            "-o" => command_chirho.output_chirho = Some(value_chirho()?),
            _ => {
                if let Some(option_chirho) = word_chirho.strip_prefix("-optP") {
                    command_chirho
                        .user_options_chirho
                        .push(option_chirho.to_owned());
                } else if let Some(directory_chirho) = word_chirho.strip_prefix("-I") {
                    command_chirho
                        .include_directories_chirho
                        .push(directory_chirho.to_owned());
                } else if word_chirho.starts_with('-') {
                    return Err(format!("the option {word_chirho} is not understood"));
                } else if command_chirho.input_chirho.replace(word_chirho).is_some() {
                    return Err("more than one input file".to_owned());
                }
            }
        }
    }
    Ok(command_chirho)
}

fn run_chirho() -> Result<(), String> {
    let command_chirho = parse_chirho(env::args().skip(1))?;
    let input_chirho = command_chirho.input_chirho.ok_or("no input file")?;
    let ghc_version_header_chirho = command_chirho
        .ghc_version_header_chirho
        .ok_or("--ghc-version-header is required")?;
    let text_chirho = fs::read_to_string(&input_chirho)
        .map_err(|error_chirho| format!("{input_chirho}: {error_chirho}"))?;
    let packages_chirho: Vec<PackageVersionChirho<'_>> = command_chirho
        .packages_chirho
        .iter()
        .map(|(name_chirho, version_chirho)| PackageVersionChirho {
            name_chirho,
            version_chirho,
        })
        .collect();
    if let Some(path_chirho) = &command_chirho.write_package_macros_chirho {
        fs::write(path_chirho, package_version_macros_chirho(&packages_chirho))
            .map_err(|error_chirho| format!("{path_chirho}: {error_chirho}"))?;
    }
    let include_directories_chirho: Vec<&str> = command_chirho
        .include_directories_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let user_options_chirho: Vec<&str> = command_chirho
        .user_options_chirho
        .iter()
        .map(String::as_str)
        .collect();
    let reader_chirho = DiskReaderChirho {
        root_chirho: PathBuf::from("."),
    };
    let ghc_chirho = GhcCppChirho {
        target_chirho: GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
        build_chirho: GhcPlatformChirho::AARCH64_DARWIN_CHIRHO,
        user_options_chirho: &user_options_chirho,
        include_directories_chirho: &include_directories_chirho,
        ghc_version_header_chirho: &ghc_version_header_chirho,
        packages_chirho: &packages_chirho,
        package_macros_name_chirho: &command_chirho.package_macros_name_chirho,
        ignore_asserts_chirho: command_chirho.ignore_asserts_chirho,
        reader_chirho: &reader_chirho,
        limits_chirho: LimitsChirho::DEFAULT_CHIRHO,
    };
    let output_chirho = ghc_preprocess_chirho(&input_chirho, &text_chirho, &ghc_chirho)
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
